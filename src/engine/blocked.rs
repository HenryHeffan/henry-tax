//! Results that are either known, or blocked with the reasons why.

use std::collections::BTreeSet;

use super::fact::FactRef;

/// A known value, or everything that stands in its way.
pub type Eval<T> = Result<T, Blocked>;

/// Why a value isn't known. There is always at least one reason.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Blocked {
    missing: BTreeSet<FactRef>,
    unsupported: BTreeSet<Gap>,
}

impl Blocked {
    /// Blocked until the user answers this.
    pub fn missing(fact: FactRef) -> Self {
        Self {
            missing: BTreeSet::from([fact]),
            unsupported: BTreeSet::new(),
        }
    }

    /// Blocked because we can't do this.
    pub fn unsupported(gap: Gap) -> Self {
        Self {
            missing: BTreeSet::new(),
            unsupported: BTreeSet::from([gap]),
        }
    }

    /// Blocked by the reasons in both.
    #[must_use]
    pub fn and(mut self, other: Self) -> Self {
        self.missing.extend(other.missing);
        self.unsupported.extend(other.unsupported);
        self
    }

    /// The facts to ask the user for.
    pub fn missing_facts(&self) -> &BTreeSet<FactRef> {
        &self.missing
    }

    /// The things we can't do.
    pub fn gaps(&self) -> &BTreeSet<Gap> {
        &self.unsupported
    }
}

/// Something in the user's situation that we don't handle.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Gap {
    /// The fact we can't work out.
    pub fact: FactRef,
    /// Why, in words for the user.
    pub reason: &'static str,
    pub effect: Effect,
}

/// What leaving something out would do to the tax.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Effect {
    /// The user would miss a benefit. They may knowingly give it up.
    MayOverpay,
    /// Always stops the return.
    MayUnderpay,
    /// Always stops the return.
    Unclear,
}

#[cfg(test)]
mod tests {
    use proptest::prelude::*;

    use super::*;
    use crate::engine::fact::{EntityId, Fact, FactKey, Scope, Subject};

    struct BirthDate;
    impl Fact for BirthDate {
        type Value = ();
        const KEY: FactKey = match FactKey::new("facts.birth_date") {
            Some(key) => key,
            None => unreachable!(),
        };
        const SCOPE: Scope = Scope::Person;
    }

    fn fact(id: u8) -> FactRef {
        let id = EntityId::new(id.to_string()).unwrap();
        FactRef::new::<BirthDate>(Subject::Person(id)).unwrap()
    }

    fn any_reason() -> impl Strategy<Value = Blocked> {
        let effect = prop_oneof![
            Just(Effect::MayOverpay),
            Just(Effect::MayUnderpay),
            Just(Effect::Unclear)
        ];
        prop_oneof![
            (0_u8..6).prop_map(|id| Blocked::missing(fact(id))),
            (0_u8..6, effect).prop_map(|(id, effect)| Blocked::unsupported(Gap {
                fact: fact(id),
                reason: "not built",
                effect,
            })),
        ]
    }

    fn any_blocked() -> impl Strategy<Value = Blocked> {
        prop::collection::vec(any_reason(), 1..6)
            .prop_map(|reasons| reasons.into_iter().reduce(Blocked::and).unwrap())
    }

    proptest! {
        #[test]
        fn the_order_and_grouping_of_reasons_never_matters(
            a in any_blocked(), b in any_blocked(), c in any_blocked()
        ) {
            prop_assert_eq!(a.clone().and(b.clone()), b.clone().and(a.clone()));
            prop_assert_eq!(a.clone().and(b.clone()).and(c.clone()), a.and(b.and(c)));
        }

        #[test]
        fn the_same_reason_twice_counts_once(a in any_blocked()) {
            prop_assert_eq!(a.clone().and(a.clone()), a);
        }

        #[test]
        fn no_reason_is_lost_or_invented(a in any_blocked(), b in any_blocked()) {
            let both = a.clone().and(b.clone());
            let missing: BTreeSet<_> = a.missing_facts() | b.missing_facts();
            let gaps: BTreeSet<_> = a.gaps() | b.gaps();
            prop_assert_eq!(both.missing_facts(), &missing);
            prop_assert_eq!(both.gaps(), &gaps);
        }

        #[test]
        fn there_is_always_a_reason(a in any_blocked()) {
            prop_assert!(!a.missing_facts().is_empty() || !a.gaps().is_empty());
        }
    }
}
