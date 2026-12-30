//! What a rule is, and how it gets its inputs.

use super::blocked::{Blocked, Effect, Eval, Gap};
use super::fact::{Fact, FactKey, FactRef, Scope, Subject};
use super::param::ParamInfo;
use super::value::{FactValue, Value};

/// The tax years something applies to. `last` is `None` until the law changes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Years {
    pub first: u16,
    pub last: Option<u16>,
}

impl Years {
    pub fn contain(self, year: u16) -> bool {
        self.first <= year && self.last.is_none_or(|last| year <= last)
    }
}

/// One rule, as `#[rule]` and `unsupported!` declare it.
#[derive(Clone, Copy, Debug)]
pub struct Rule {
    pub name: &'static str,
    pub fact: FactKey,
    pub scope: Scope,
    pub years: Years,
    pub basis: Basis,
    /// What each parameter of the rule reads.
    pub inputs: &'static [&'static [Read]],
    /// The yearly numbers that each parameter of the rule reads.
    pub params: &'static [&'static [ParamInfo]],
    pub run: fn(&dyn Source, &Subject) -> Eval<Value>,
}

/// What a rule rests on.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Basis {
    /// It calculates what this part of an official source says.
    Cite(&'static str),
    /// It stands in for law we don't handle.
    Unsupported {
        applies_if: FactKey,
        reason: &'static str,
        effect: Effect,
    },
}

/// One fact that a rule reads.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Read {
    pub fact: FactKey,
    pub scope: Scope,
    /// Set when the fact is read from every item in a list.
    pub each: Option<Scope>,
}

/// Fails the build if a rule reads something that isn't a single value for it, or a list that
/// isn't below it. Only runs while compiling.
pub const fn check_reads(rule: Scope, inputs: &[&[Read]]) {
    let mut i = 0;
    while i < inputs.len() {
        let mut j = 0;
        while j < inputs[i].len() {
            let read = inputs[i][j];
            match read.each {
                None => assert!(
                    rule.can_read(read.scope),
                    "`In` needs a fact with one value here. This fact belongs to something \
                     below or beside the rule's scope, so read it with `List`"
                ),
                Some(each) => {
                    assert!(
                        rule.can_list(each),
                        "`List` needs a list that is below the rule's scope"
                    );
                    assert!(
                        each.can_read(read.scope),
                        "a field in `List` must belong to that list, or to something above it"
                    );
                }
            }
            j += 1;
        }
        i += 1;
    }
}

/// Fails the build if a rule's scope isn't the scope of the fact it produces.
pub const fn check_scope(rule: Scope, fact: Scope) {
    assert!(
        rule.is(fact),
        "the rule's `scope` must be the scope of the fact it produces"
    );
}

/// Where rules get facts from. The evaluator implements this.
pub trait Source {
    fn year(&self) -> u16;

    /// The value of one fact, or what blocks it.
    fn value(&self, fact: &FactRef) -> Eval<Value>;

    /// The one thing of this scope at or above a subject, such as the W-2 that holds a state row,
    /// or the return that a person is on. `None` if there isn't one.
    fn above(&self, subject: &Subject, scope: Scope) -> Eval<Option<Subject>>;

    /// Everything of this scope below a subject, such as the W-2s of the people on a return.
    fn below(&self, subject: &Subject, scope: Scope) -> Found;
}

/// The items found in a list.
pub struct Found {
    pub items: Vec<Subject>,
    /// Set while there could be more items than these.
    pub unfinished: Option<Blocked>,
}

/// Something that can be a rule's parameter.
#[diagnostic::on_unimplemented(
    message = "a rule can't take `{Self}`",
    label = "not a rule input",
    note = "a rule reads `In<fact>`, `List<list, (field, field)>` or `Param<number>`"
)]
pub trait Input: Sized {
    const READS: &'static [Read];
    const PARAMS: &'static [ParamInfo] = &[];

    fn read(source: &dyn Source, subject: &Subject) -> Self;
}

/// One fact, for the thing the rule is about or something above it.
pub struct In<F: Fact>(Eval<F::Value>);

impl<F: Fact> In<F> {
    /// The value, or what blocks it.
    pub fn get(self) -> Eval<F::Value> {
        self.0
    }
}

impl<F: Fact> Input for In<F> {
    const READS: &'static [Read] = &[Read {
        fact: F::KEY,
        scope: F::SCOPE,
        each: None,
    }];

    fn read(source: &dyn Source, subject: &Subject) -> Self {
        Self(read_value::<F>(source, subject).and_then(|value| typed::<F>(value, subject)))
    }
}

pub(super) fn read_value<F: Fact>(source: &dyn Source, subject: &Subject) -> Eval<Value> {
    let Some(owner) = source.above(subject, F::SCOPE)? else {
        return Err(Blocked::unsupported(Gap {
            fact: FactRef::unchecked(F::KEY, subject.clone()),
            reason: "this belongs to someone who isn't on a return",
            effect: Effect::Unclear,
        }));
    };
    match FactRef::new::<F>(owner) {
        Some(fact) => source.value(&fact),
        None => Err(our_mistake::<F>(subject)),
    }
}

pub(super) fn typed<F: Fact>(value: Value, subject: &Subject) -> Eval<F::Value> {
    F::Value::from_value(value).ok_or_else(|| our_mistake::<F>(subject))
}

/// For what should be impossible. It stops the return rather than guessing or panicking.
pub(super) fn our_mistake<F: Fact>(subject: &Subject) -> Blocked {
    Blocked::unsupported(Gap {
        fact: FactRef::unchecked(F::KEY, subject.clone()),
        reason: "henry-tax has a mistake in how it stores this fact",
        effect: Effect::Unclear,
    })
}

/// The body of every rule that `unsupported!` declares.
pub fn unsupported<F: Fact, If: Fact<Value = bool>>(
    source: &dyn Source,
    subject: &Subject,
    otherwise: F::Value,
    reason: &'static str,
    effect: Effect,
) -> Eval<Value> {
    if In::<If>::read(source, subject).get()? {
        return Err(Blocked::unsupported(Gap {
            fact: FactRef::unchecked(F::KEY, subject.clone()),
            reason,
            effect,
        }));
    }
    Ok(otherwise.into_value())
}

/// Both values, or every reason that either is blocked.
pub fn join<A, B>(a: Eval<A>, b: Eval<B>) -> Eval<(A, B)> {
    match (a, b) {
        (Ok(a), Ok(b)) => Ok((a, b)),
        (Err(a), Err(b)) => Err(a.and(b)),
        (Err(blocked), Ok(_)) | (Ok(_), Err(blocked)) => Err(blocked),
    }
}

/// Reads several inputs at once, so that everything missing is reported together.
macro_rules! read_all {
    (@join $last:ident) => { $last.get() };
    (@join $first:ident, $($rest:ident),+) => {
        $crate::engine::join($first.get(), $crate::engine::read_all!(@join $($rest),+))
    };
    (@names $last:ident) => { $last };
    (@names $first:ident, $($rest:ident),+) => {
        ($first, $crate::engine::read_all!(@names $($rest),+))
    };
    ($($input:ident),+ $(,)?) => {
        $crate::engine::read_all!(@join $($input),+)
            .map(|$crate::engine::read_all!(@names $($input),+)| ($($input),+))
    };
}
pub(crate) use read_all;

/// False as soon as one test is known to fail, even if others are blocked. True only when every
/// test is known to pass.
macro_rules! all_of {
    ($($test:expr),+ $(,)?) => { $crate::engine::all_known([$($test.get()),+]) };
}
pub(crate) use all_of;

pub fn all_known(tests: impl IntoIterator<Item = Eval<bool>>) -> Eval<bool> {
    let mut blocked: Option<Blocked> = None;
    for test in tests {
        match test {
            Ok(true) => {}
            Ok(false) => return Ok(false),
            Err(more) => blocked = Some(and(blocked, more)),
        }
    }
    blocked.map_or(Ok(true), Err)
}

/// True as soon as one test is known to pass, even if others are blocked. False only when every
/// test is known to fail.
pub fn any_known(tests: impl IntoIterator<Item = Eval<bool>>) -> Eval<bool> {
    let fails = tests.into_iter().map(|test| test.map(|passes| !passes));
    all_known(fails).map(|none| !none)
}

pub(super) fn and(blocked: Option<Blocked>, more: Blocked) -> Blocked {
    match blocked {
        Some(blocked) => blocked.and(more),
        None => more,
    }
}
