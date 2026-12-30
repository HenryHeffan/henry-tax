//! What a fact is called, and who it belongs to.

use std::fmt;

use super::rule::Years;
use super::value::{FactValue, Kind};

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

    /// For names in the source code. Stops the build if the name isn't valid.
    pub const fn declared(name: &'static str) -> Self {
        assert!(
            matches!(count_parts(name), Some(2..)),
            "not a valid fact name"
        );
        Self(name)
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

/// Only for text at least as long as `start`.
const fn starts_with(text: &[u8], start: &[u8]) -> bool {
    let mut i = 0;
    while i < start.len() {
        if text[i] != start[i] {
            return false;
        }
        i += 1;
    }
    true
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

    /// For names in the source code. Stops the build if the name isn't valid.
    pub const fn declared(name: &'static str) -> Self {
        assert!(count_parts(name).is_some(), "not a valid list name");
        Self(name)
    }

    pub const fn as_str(self) -> &'static str {
        self.0
    }

    /// Whether this is a list inside each item of `outer`, at any depth.
    const fn is_inside(self, outer: Self) -> bool {
        let (inner, outer) = (self.0.as_bytes(), outer.0.as_bytes());
        inner.len() > outer.len() && inner[outer.len()] == b'.' && starts_with(inner, outer)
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

impl Scope {
    /// `==`, for use while compiling.
    pub const fn is(self, other: Self) -> bool {
        match (self, other) {
            (Self::Household, Self::Household)
            | (Self::Return, Self::Return)
            | (Self::Person, Self::Person)
            | (Self::Dependent, Self::Dependent) => true,
            (Self::Item(a), Self::Item(b)) => {
                a.0.len() == b.0.len() && starts_with(a.0.as_bytes(), b.0.as_bytes())
            }
            _ => false,
        }
    }

    /// Whether something of this scope has exactly one `other` at or above it. An item has the
    /// form it is on, the person it belongs to, their return, and the household.
    pub const fn can_read(self, other: Self) -> bool {
        match (self, other) {
            (_, Self::Household)
            | (Self::Person | Self::Dependent | Self::Item(_), Self::Return)
            | (Self::Item(_), Self::Person) => true,
            (Self::Item(a), Self::Item(b)) => self.is(other) || a.is_inside(b),
            _ => self.is(other),
        }
    }

    /// Whether something of this scope can have several of `other` below it.
    pub const fn can_list(self, other: Self) -> bool {
        match (self, other) {
            (Self::Household | Self::Return, Self::Person | Self::Dependent | Self::Item(_))
            | (Self::Person, Self::Item(_)) => true,
            (Self::Item(a), Self::Item(b)) => b.is_inside(a),
            _ => false,
        }
    }
}

/// A scope as a Rust type, so that a rule can name it. `list!` makes one for each list.
#[diagnostic::on_unimplemented(
    message = "`{Self}` isn't a scope",
    note = "use Household, Return, Person, Dependent, or a list such as `facts::W2s`"
)]
pub trait ScopeName {
    const SCOPE: Scope;
}

pub struct Household;
pub struct Return;
pub struct Person;
pub struct Dependent;

impl ScopeName for Household {
    const SCOPE: Scope = Scope::Household;
}

impl ScopeName for Return {
    const SCOPE: Scope = Scope::Return;
}

impl ScopeName for Person {
    const SCOPE: Scope = Scope::Person;
}

impl ScopeName for Dependent {
    const SCOPE: Scope = Scope::Dependent;
}

/// An identifier the caller chose for a return, person, dependent or item, such as `p1`.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct EntityId(String);

impl EntityId {
    /// `None` if the text is empty, or has a slash or something that can't be seen in it.
    pub fn new(id: impl Into<String>) -> Option<Self> {
        let id = id.into();
        let bad = |c: char| c == '/' || c.is_control() || c.is_whitespace();
        (!id.is_empty() && !id.contains(bad)).then_some(Self(id))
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

/// Writes `household`, `person/p1`, or `w2s.states/w1/s1` for a row on a W-2.
impl fmt::Display for Subject {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Household => f.write_str("household"),
            Self::Return(id) => write!(f, "return/{}", id.0),
            Self::Person(id) => write!(f, "person/{}", id.0),
            Self::Dependent(id) => write!(f, "dependent/{}", id.0),
            Self::Item(item) => {
                f.write_str(item.list.0)?;
                item.ids.iter().try_for_each(|id| write!(f, "/{}", id.0))
            }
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
    /// Refers to a fact by its description. `None` if the subject isn't the right kind of thing.
    pub fn about(info: &FactInfo, subject: Subject) -> Option<Self> {
        (subject.scope() == info.scope).then_some(Self {
            key: info.key,
            subject,
        })
    }

    /// Refers to fact `F`. `None` if the subject isn't the kind of thing `F` belongs to.
    pub fn new<F: Fact>(subject: Subject) -> Option<Self> {
        (subject.scope() == F::SCOPE).then_some(Self {
            key: F::KEY,
            subject,
        })
    }

    pub(super) fn unchecked(key: FactKey, subject: Subject) -> Self {
        Self { key, subject }
    }

    pub fn key(&self) -> FactKey {
        self.key
    }

    pub fn subject(&self) -> &Subject {
        &self.subject
    }
}

impl fmt::Display for FactRef {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{} of {}", self.key, self.subject)
    }
}

/// A fact as a Rust type, so that the compiler knows what its value is.
#[diagnostic::on_unimplemented(
    message = "`{Self}` isn't a fact",
    note = "declare it with `facts!`, `list!` or `choice!`"
)]
pub trait Fact {
    type Value: FactValue;
    const KEY: FactKey;
    const SCOPE: Scope;
    const INFO: FactInfo;
}

/// Everything about a fact that isn't its value.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FactInfo {
    pub key: FactKey,
    pub scope: Scope,
    pub kind: Kind,
    /// What it is, in a sentence or two.
    pub about: &'static str,
    /// The box or line it is copied from, which can change from year to year.
    pub paper: &'static [(Years, &'static str)],
    /// A plain question that gets it from a person.
    pub ask: Option<&'static str>,
    /// What helps to answer it.
    pub hint: Option<&'static str>,
    /// Whether the user picks it, rather than reporting or calculating it.
    pub choice: bool,
}

impl FactInfo {
    /// The box or line it is copied from in this year.
    pub fn label(&self, year: u16) -> Option<&'static str> {
        let (_, label) = self.paper.iter().find(|(years, _)| years.contain(year))?;
        Some(label)
    }

    /// The question that gets it from a person. `None` if it was declared without one.
    pub fn question(&self, year: u16) -> Option<String> {
        let ask = self.ask.map(str::to_owned);
        ask.or_else(|| {
            self.label(year)
                .map(|label| format!("What is in box {label}?"))
        })
    }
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
            const INFO: FactInfo = FactInfo {
                key: Self::KEY,
                scope: Self::SCOPE,
                kind: Kind::Money,
                about: "",
                paper: &[],
                ask: None,
                hint: None,
                choice: false,
            };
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
    fn what_each_scope_can_reach() {
        let (w2, row) = (Scope::Item(list("w2s")), Scope::Item(list("w2s.states")));
        let coded = Scope::Item(list("w2s.coded"));
        // Lists of their own, whose names are only similar.
        let (alike, longer) = (Scope::Item(list("w2x")), Scope::Item(list("w2sx.a")));
        let inside_alike = Scope::Item(list("w2x.states"));
        let (home, taxes) = (Scope::Household, Scope::Return);
        let (person, child) = (Scope::Person, Scope::Dependent);
        let lists = [w2, row, coded, alike, longer, inside_alike];
        let everyone = [person, child];
        let all = [&[home, taxes], &everyone[..], &lists].concat();
        let below_return = [&everyone[..], &lists].concat();
        // For each scope: which others it reads as one value, and which it reads as a list.
        for (scope, reads, lists) in [
            (home, vec![home], below_return.clone()),
            (taxes, vec![home, taxes], below_return),
            (person, vec![home, taxes, person], lists.to_vec()),
            (child, vec![home, taxes, child], vec![]),
            (w2, vec![home, taxes, person, w2], vec![row, coded]),
            (row, vec![home, taxes, person, w2, row], vec![]),
        ] {
            for &target in &all {
                assert_eq!(
                    scope.can_read(target),
                    reads.contains(&target),
                    "{scope:?} {target:?}"
                );
                assert_eq!(
                    scope.can_list(target),
                    lists.contains(&target),
                    "{scope:?} {target:?}"
                );
                assert_eq!(scope.is(target), scope == target, "{scope:?} {target:?}");
            }
        }
    }

    #[test]
    fn an_id_has_some_text() {
        assert_eq!(EntityId::new(""), None);
        assert_eq!(EntityId::new("p1").unwrap().as_str(), "p1");
    }
}
