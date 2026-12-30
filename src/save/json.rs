//! JSON, read strictly. A key given twice is an error. So is a number that isn't whole, because
//! many programs would read it as floating point.
//!
//! The macros have a smaller reader of their own, because they can't use this crate.

use std::fmt;

use serde::de::{Deserialize, Deserializer, Error, MapAccess, SeqAccess, Visitor};
use serde::ser::{Serialize, SerializeMap, Serializer};

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Json {
    Null,
    Bool(bool),
    Whole(i64),
    Text(String),
    List(Vec<Self>),
    Table(Table),
}

/// Names and values, in the order they were written.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Table(pub Vec<(String, Json)>);

impl Table {
    pub fn get(&self, name: &str) -> Option<&Json> {
        let (_, value) = self.0.iter().find(|(key, _)| key == name)?;
        Some(value)
    }

    /// Removes an entry and returns it.
    pub fn take(&mut self, name: &str) -> Option<Json> {
        let at = self.0.iter().position(|(key, _)| key == name)?;
        Some(self.0.remove(at).1)
    }

    pub fn push(&mut self, name: impl Into<String>, value: impl Into<Json>) {
        self.0.push((name.into(), value.into()));
    }

    pub fn with(mut self, name: impl Into<String>, value: impl Into<Json>) -> Self {
        self.push(name, value);
        self
    }
}

impl Json {
    pub fn parse(text: &str) -> Result<Self, String> {
        serde_json::from_str(text).map_err(|error| error.to_string())
    }

    /// Indented, and ending with a new line.
    pub fn write(&self) -> String {
        // Writing to memory can only fail for a key that isn't text.
        let mut text = serde_json::to_string_pretty(self).unwrap_or_default();
        text.push('\n');
        text
    }
}

impl From<bool> for Json {
    fn from(value: bool) -> Self {
        Self::Bool(value)
    }
}

impl From<u32> for Json {
    fn from(value: u32) -> Self {
        Self::Whole(value.into())
    }
}

impl From<&str> for Json {
    fn from(value: &str) -> Self {
        Self::Text(value.to_owned())
    }
}

impl From<String> for Json {
    fn from(value: String) -> Self {
        Self::Text(value)
    }
}

impl From<Vec<Self>> for Json {
    fn from(value: Vec<Self>) -> Self {
        Self::List(value)
    }
}

impl From<Table> for Json {
    fn from(value: Table) -> Self {
        Self::Table(value)
    }
}

impl Serialize for Json {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::Null => serializer.serialize_unit(),
            Self::Bool(value) => serializer.serialize_bool(*value),
            Self::Whole(value) => serializer.serialize_i64(*value),
            Self::Text(value) => serializer.serialize_str(value),
            Self::List(list) => serializer.collect_seq(list),
            Self::Table(Table(entries)) => {
                let mut map = serializer.serialize_map(Some(entries.len()))?;
                for (key, value) in entries {
                    map.serialize_entry(key, value)?;
                }
                map.end()
            }
        }
    }
}

impl<'de> Deserialize<'de> for Json {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        deserializer.deserialize_any(ReadJson)
    }
}

struct ReadJson;

impl<'de> Visitor<'de> for ReadJson {
    type Value = Json;

    fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("a whole number, or an amount in quotes")
    }

    fn visit_unit<E: Error>(self) -> Result<Json, E> {
        Ok(Json::Null)
    }

    fn visit_bool<E: Error>(self, value: bool) -> Result<Json, E> {
        Ok(Json::Bool(value))
    }

    fn visit_i64<E: Error>(self, value: i64) -> Result<Json, E> {
        Ok(Json::Whole(value))
    }

    fn visit_u64<E: Error>(self, value: u64) -> Result<Json, E> {
        i64::try_from(value)
            .map(Json::Whole)
            .map_err(|_| E::custom("this number is too large"))
    }

    fn visit_str<E: Error>(self, value: &str) -> Result<Json, E> {
        Ok(Json::Text(value.to_owned()))
    }

    fn visit_seq<A: SeqAccess<'de>>(self, mut items: A) -> Result<Json, A::Error> {
        let mut list = Vec::new();
        while let Some(item) = items.next_element()? {
            list.push(item);
        }
        Ok(Json::List(list))
    }

    fn visit_map<A: MapAccess<'de>>(self, mut entries: A) -> Result<Json, A::Error> {
        let mut table = Table::default();
        while let Some((key, value)) = entries.next_entry::<String, Json>()? {
            if table.get(&key).is_some() {
                return Err(A::Error::custom(format!("`{key}` is here twice")));
            }
            table.push(key, value);
        }
        Ok(Json::Table(table))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn what_is_read_is_written_back() {
        let text = r#"{"z": [null, true, -3, "é\"\\"], "a": {}, "b": []}"#;
        let json = Json::parse(text).unwrap();
        let expected = Table::default()
            .with(
                "z",
                vec![
                    Json::Null,
                    Json::Bool(true),
                    Json::Whole(-3),
                    "é\"\\".into(),
                ],
            )
            .with("a", Table::default())
            .with("b", Vec::new());
        assert_eq!(json, Json::Table(expected));
        assert_eq!(Json::parse(&json.write()).unwrap(), json);
        assert!(json.write().ends_with("}\n"));
    }

    #[test]
    fn mistakes() {
        for (text, expected) in [
            (r#"{"a": 1, "a": 1}"#, "`a` is here twice"),
            (r#"[{"b": 1, "b": 2}]"#, "`b` is here twice"),
            (
                r#"{"a": 60000.00}"#,
                "floating point `60000.0`, expected a whole number",
            ),
            ("9999999999999999999", "too large"),
            (r#"{"a": 1} {}"#, "trailing characters"),
            ("", "EOF"),
        ] {
            let error = Json::parse(text).unwrap_err();
            assert!(error.contains(expected), "{text}: {error}");
        }
        // Too deep is an error, not a crash.
        assert!(Json::parse(&"[".repeat(100_000)).is_err());
    }
}
