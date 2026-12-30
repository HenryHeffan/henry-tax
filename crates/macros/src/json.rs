//! JSON, read strictly. A key given twice is an error, and so is a number that isn't whole,
//! because it would have been read as floating point.

use std::fmt;

use serde::de::{Deserialize, Deserializer, Error, MapAccess, SeqAccess, Visitor};

pub enum Value {
    Whole(i64),
    Text(String),
    List(Vec<Self>),
    Table(Table),
}

pub type Table = Vec<(String, Value)>;

/// Reads a file that holds one object.
pub fn table(text: &str) -> Result<Table, String> {
    match serde_json::from_str(text) {
        Ok(Value::Table(table)) => Ok(table),
        Ok(_) => Err("must hold one object, as in {\"name\": ...}".into()),
        Err(error) => Err(error.to_string()),
    }
}

pub fn find<'a>(table: &'a Table, name: &str) -> Option<&'a Value> {
    let (_, value) = table.iter().find(|(key, _)| key == name)?;
    Some(value)
}

impl<'de> Deserialize<'de> for Value {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        deserializer.deserialize_any(ReadValue)
    }
}

struct ReadValue;

impl<'de> Visitor<'de> for ReadValue {
    type Value = Value;

    fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("a whole number, or anything else in quotes")
    }

    fn visit_i64<E: Error>(self, whole: i64) -> Result<Value, E> {
        Ok(Value::Whole(whole))
    }

    fn visit_u64<E: Error>(self, whole: u64) -> Result<Value, E> {
        i64::try_from(whole)
            .map(Value::Whole)
            .map_err(|_| E::custom("this number is too large"))
    }

    fn visit_str<E: Error>(self, text: &str) -> Result<Value, E> {
        Ok(Value::Text(text.to_owned()))
    }

    fn visit_seq<A: SeqAccess<'de>>(self, mut items: A) -> Result<Value, A::Error> {
        let mut list = Vec::new();
        while let Some(item) = items.next_element()? {
            list.push(item);
        }
        Ok(Value::List(list))
    }

    fn visit_map<A: MapAccess<'de>>(self, mut entries: A) -> Result<Value, A::Error> {
        let mut table = Table::new();
        while let Some((key, value)) = entries.next_entry::<String, Value>()? {
            if find(&table, &key).is_some() {
                return Err(A::Error::custom(format!("`{key}` is here twice")));
            }
            table.push((key, value));
        }
        Ok(Value::Table(table))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mistakes() {
        for (text, expected) in [
            (r#"{"a": 1, "a": 2}"#, "`a` is here twice"),
            (r#"{"a": {"b": 1, "b": 1}}"#, "`b` is here twice"),
            (
                r#"{"a": 0.5}"#,
                "floating point `0.5`, expected a whole number",
            ),
            (r#"{"a": 1e3}"#, "floating point `1000.0`"),
            (r#"{"a": 9999999999999999999}"#, "too large"),
            (r#"{"a": null}"#, "null"),
            (r#"{"a": 1,}"#, "trailing comma"),
            ("[]", "must hold one object"),
            ("", "EOF"),
        ] {
            let error = table(text).err().unwrap();
            assert!(error.contains(expected), "{text}: {error}");
        }
    }
}
