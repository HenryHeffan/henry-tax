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
        match count_parts(name) {
            Some(2..) => Some(Self(name)),
            _ => None,
        }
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

/// How many parts a dotted name has, or `None` if any part isn't valid.
const fn count_parts(name: &str) -> Option<usize> {
    let bytes = name.as_bytes();
    let mut parts = 1;
    let mut starting = true;
    let mut i = 0;
    // A plain loop, because iterators can't run while compiling.
    while i < bytes.len() {
        match bytes[i] {
            b'a'..=b'z' => starting = false,
            b'0'..=b'9' | b'_' if !starting => {}
            b'.' if !starting => {
                parts += 1;
                starting = true;
            }
            _ => return None,
        }
        i += 1;
    }
    if starting { None } else { Some(parts) }
}

/// A list's name. A dot means a list inside each item of another: `w2s.states` holds the state
/// rows on each W-2 in `w2s`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct ListKey(&'static str);

impl ListKey {
    /// `None` if the name isn't valid.
    pub const fn new(name: &'static str) -> Option<Self> {
        match count_parts(name) {
            Some(_) => Some(Self(name)),
            None => None,
        }
    }

    pub const fn as_str(self) -> &'static str {
        self.0
    }

    /// The list whose items hold this one, or `None` if the household holds it.
    pub fn parent(self) -> Option<Self> {
        self.0.rsplit_once('.').map(|(parent, _)| Self(parent))
    }

    /// How many ids it takes to pick out one item: 1 for `w2s`, 2 for `w2s.states`.
    pub fn depth(self) -> usize {
        self.0.split('.').count()
    }
}

/// What kind of thing has its own value of a fact.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Scope {
    Household,
    Return,
    Person,
    Dependent,
    /// One item in a list, such as a single W-2.
    Item(ListKey),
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

/// One item in a list. An item in a nested list is found through the items that hold it.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct ItemRef {
    list: ListKey,
    /// The outermost item first. Always as many as the list is deep.
    ids: Vec<EntityId>,
}

impl ItemRef {
    /// `None` unless there is one id for each level of the list.
    pub fn new(list: ListKey, ids: Vec<EntityId>) -> Option<Self> {
        (ids.len() == list.depth()).then_some(Self { list, ids })
    }

    pub fn list(&self) -> ListKey {
        self.list
    }

    pub fn ids(&self) -> &[EntityId] {
        &self.ids
    }

    /// The item that holds this one, or `None` if the household holds it.
    pub fn parent(&self) -> Option<Self> {
        let list = self.list.parent()?;
        let (_, ids) = self.ids.split_last()?;
        Self::new(list, ids.to_vec())
    }
}

/// The one thing that a value belongs to: a `Scope`, and which one.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Subject {
    Household,
    Return(EntityId),
    Person(EntityId),
    Dependent(EntityId),
    Item(ItemRef),
}

impl Subject {
    pub fn scope(&self) -> Scope {
        match self {
            Self::Household => Scope::Household,
            Self::Return(_) => Scope::Return,
            Self::Person(_) => Scope::Person,
            Self::Dependent(_) => Scope::Dependent,
            Self::Item(item) => Scope::Item(item.list()),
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

    fn list(name: &'static str) -> ListKey {
        ListKey::new(name).unwrap()
    }

    fn id(text: &str) -> EntityId {
        EntityId::new(text).unwrap()
    }

    #[test]
    fn list_names() {
        for name in ["", ".", "w2s.", ".states", "W2s", "2s"] {
            assert_eq!(ListKey::new(name), None, "{name:?}");
        }
        assert_eq!(list("w2s").as_str(), "w2s");
        assert_eq!((list("w2s").depth(), list("w2s.states").depth()), (1, 2));
        assert_eq!(list("w2s.states").parent(), Some(list("w2s")));
        assert_eq!(list("w2s").parent(), None);
    }

    #[test]
    fn a_nested_item_is_found_through_its_parents() {
        let row = ItemRef::new(list("w2s.states"), vec![id("w1"), id("s1")]).unwrap();
        assert_eq!(row.list(), list("w2s.states"));
        assert_eq!(row.ids(), [id("w1"), id("s1")]);
        let w2 = ItemRef::new(list("w2s"), vec![id("w1")]).unwrap();
        assert_eq!(row.parent(), Some(w2.clone()));
        assert_eq!(w2.parent(), None);

        // The same row id on another W-2 is a different row.
        let other = ItemRef::new(list("w2s.states"), vec![id("w2"), id("s1")]).unwrap();
        assert_ne!(row, other);

        for ids in [vec![], vec![id("w1")], vec![id("w1"), id("s1"), id("x")]] {
            assert_eq!(ItemRef::new(list("w2s.states"), ids), None);
        }
    }

    #[test]
    fn a_fact_only_refers_to_its_own_kind_of_subject() {
        struct Withheld;
        impl Fact for Withheld {
            type Value = crate::engine::Money;
            const KEY: FactKey = FactKey("facts.w2s.states.withheld");
            const SCOPE: Scope = Scope::Item(ListKey("w2s.states"));
        }
        let item = |name, ids| Subject::Item(ItemRef::new(list(name), ids).unwrap());
        let row = item("w2s.states", vec![id("w1"), id("s1")]);
        let fact = FactRef::new::<Withheld>(row.clone()).unwrap();
        assert_eq!(fact.key(), Withheld::KEY);
        assert_eq!(fact.subject(), &row);
        for other in [
            Subject::Household,
            Subject::Return(id("a")),
            Subject::Person(id("a")),
            Subject::Dependent(id("a")),
            item("w2s", vec![id("w1")]),
            item("w2s.localities", vec![id("w1"), id("s1")]),
        ] {
            assert_eq!(FactRef::new::<Withheld>(other), None);
        }
    }

    #[test]
    fn an_id_has_some_text() {
        assert_eq!(EntityId::new(""), None);
        assert_eq!(EntityId::new("p1").unwrap().as_str(), "p1");
    }
}
