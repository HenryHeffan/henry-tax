//! What a fact is called, and who it belongs to.

use std::fmt;

/// A fact's name, such as `us.taxable_income`.
///
/// It has two or more parts joined by dots. Each part starts with a lowercase letter and holds
/// only lowercase letters, digits and underscores. The first part is the fact's namespace.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct FactKey(&'static str);

impl FactKey {
    /// `None` if the name isn't valid.
    pub const fn new(name: &'static str) -> Option<Self> {
        let bytes = name.as_bytes();
        let mut dots = 0;
        let mut starting = true;
        let mut i = 0;
        // A plain loop, because iterators can't run while compiling.
        while i < bytes.len() {
            match bytes[i] {
                b'a'..=b'z' => starting = false,
                b'0'..=b'9' | b'_' if !starting => {}
                b'.' if !starting => {
                    dots += 1;
                    starting = true;
                }
                _ => return None,
            }
            i += 1;
        }
        if dots == 0 || starting {
            return None;
        }
        Some(Self(name))
    }

    pub const fn as_str(self) -> &'static str {
        self.0
    }

    /// The part before the first dot, such as `us`.
    pub fn namespace(self) -> &'static str {
        self.0.split_once('.').map_or(self.0, |(first, _)| first)
    }
}

impl fmt::Display for FactKey {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.0)
    }
}

/// What kind of thing has its own value of a fact.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Scope {
    Household,
    Return,
    Person,
    Dependent,
    /// One item in the named list, such as a single W-2 in `w2s`.
    Item(&'static str),
}

/// An identifier the caller chose for a return, person, dependent or item, such as `p1`.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct EntityId(String);

impl EntityId {
    /// `None` if the text is empty.
    pub fn new(id: impl Into<String>) -> Option<Self> {
        let id = id.into();
        (!id.is_empty()).then_some(Self(id))
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

/// The one thing that a value belongs to: a `Scope`, and which one.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Subject {
    Household,
    Return(EntityId),
    Person(EntityId),
    Dependent(EntityId),
    Item { list: &'static str, id: EntityId },
}

impl Subject {
    pub fn scope(&self) -> Scope {
        match self {
            Self::Household => Scope::Household,
            Self::Return(_) => Scope::Return,
            Self::Person(_) => Scope::Person,
            Self::Dependent(_) => Scope::Dependent,
            Self::Item { list, .. } => Scope::Item(list),
        }
    }
}

/// One fact about one subject, such as the birth date of `p1`.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct FactRef {
    key: FactKey,
    subject: Subject,
}

impl FactRef {
    /// Refers to fact `F`. `None` if the subject isn't the kind of thing `F` belongs to.
    pub fn new<F: Fact>(subject: Subject) -> Option<Self> {
        (subject.scope() == F::SCOPE).then_some(Self {
            key: F::KEY,
            subject,
        })
    }

    pub fn key(&self) -> FactKey {
        self.key
    }

    pub fn subject(&self) -> &Subject {
        &self.subject
    }
}

/// A fact as a Rust type, so that the compiler knows what its value is.
pub trait Fact {
    type Value;
    const KEY: FactKey;
    const SCOPE: Scope;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn valid_names() {
        for name in ["us.agi", "us.magi.roth_ira", "ma.tax_2", "a.b"] {
            assert_eq!(FactKey::new(name).map(FactKey::as_str), Some(name));
        }
        let key = FactKey::new("us.magi.roth_ira").unwrap();
        assert_eq!(key.namespace(), "us");
        assert_eq!(key.to_string(), "us.magi.roth_ira");
    }

    #[test]
    fn invalid_names() {
        for name in [
            "", "agi", ".", "us.", ".agi", "us..agi", "us.Agi", "us.2x", "us._x", "us.a b",
            "us.a-b", "us.é",
        ] {
            assert_eq!(FactKey::new(name), None, "{name:?}");
        }
    }

    #[test]
    fn names_are_checked_while_compiling() {
        const KEY: Option<FactKey> = FactKey::new("us.agi");
        const { assert!(KEY.is_some()) }
    }

    #[test]
    fn a_fact_only_refers_to_its_own_kind_of_subject() {
        struct Wages;
        impl Fact for Wages {
            type Value = crate::engine::Money;
            const KEY: FactKey = FactKey("facts.w2.wages");
            const SCOPE: Scope = Scope::Item("w2s");
        }
        let id = || EntityId::new("a").unwrap();
        let w2 = Subject::Item {
            list: "w2s",
            id: id(),
        };
        let fact = FactRef::new::<Wages>(w2.clone()).unwrap();
        assert_eq!(fact.key(), Wages::KEY);
        assert_eq!(fact.subject(), &w2);
        for other in [
            Subject::Household,
            Subject::Return(id()),
            Subject::Person(id()),
            Subject::Dependent(id()),
            Subject::Item {
                list: "interest",
                id: id(),
            },
        ] {
            assert_eq!(FactRef::new::<Wages>(other), None);
        }
    }

    #[test]
    fn an_id_has_some_text() {
        assert_eq!(EntityId::new(""), None);
        assert_eq!(EntityId::new("p1").unwrap().as_str(), "p1");
    }
}
