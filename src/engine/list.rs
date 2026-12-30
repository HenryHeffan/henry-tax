//! Reading a list of documents, or the rows on them, inside a rule.

use std::collections::BTreeMap;
use std::iter::Sum;
use std::marker::PhantomData;

use super::blocked::{Blocked, Eval};
use super::fact::{Fact, FactKey, ScopeName, Subject};
use super::rule::{Input, Read, Source, and, our_mistake, read_value, typed};
use super::value::Value;

/// Some fields of every item in list `L` that belongs to what the rule is about.
///
/// There is no way to ask for the first item or a position, so order can't matter.
pub struct List<L, Fields> {
    rows: Vec<Row>,
    /// Set while there could be more items than these.
    unfinished: Option<Blocked>,
    reads: PhantomData<(L, Fields)>,
}

#[derive(Clone)]
struct Row {
    item: Subject,
    fields: Vec<(FactKey, Eval<Value>)>,
    /// Set when we can't tell whether `only` keeps this row.
    unsure: Option<Blocked>,
}

impl Row {
    fn get<F: Fact>(&self) -> Eval<F::Value> {
        let field = self.fields.iter().find(|(key, _)| *key == F::KEY);
        // `Has` guarantees that the field is there.
        let (_, value) = field.ok_or_else(|| our_mistake::<F>(&self.item))?;
        let value = value.clone()?;
        typed::<F>(value, &self.item)
    }
}

impl<L: ScopeName, Fields: FieldList> Input for List<L, Fields> {
    const READS: &'static [Read] = <Fields::Each<L> as EachRead>::READS;

    fn read(source: &dyn Source, subject: &Subject) -> Self {
        let found = source.below(subject, L::SCOPE);
        let rows = found
            .items
            .into_iter()
            .map(|item| Row {
                fields: Fields::read(source, &item),
                item,
                unsure: None,
            })
            .collect();
        Self {
            rows,
            unfinished: found.unfinished,
            reads: PhantomData,
        }
    }
}

impl<L, Fields> List<L, Fields> {
    /// Keeps the items whose field passes a test.
    #[must_use]
    pub fn only<F: Fact, At>(mut self, _: F, test: impl Fn(F::Value) -> bool) -> Self
    where
        Fields: Has<F, At>,
    {
        self.rows.retain_mut(|row| match row.get::<F>() {
            Ok(value) => test(value),
            Err(blocked) => {
                row.unsure = Some(and(row.unsure.take(), blocked));
                true
            }
        });
        self
    }

    /// The total of a field.
    pub fn sum<F: Fact, At>(self, _: F) -> Eval<F::Value>
    where
        Fields: Has<F, At>,
        F::Value: Sum,
    {
        Ok(self.values::<F>()?.into_iter().sum())
    }

    /// How many items there are.
    pub fn count(self) -> Eval<usize> {
        let blocked = self
            .rows
            .iter()
            .filter_map(|row| row.unsure.clone())
            .fold(self.unfinished, |all, more| Some(and(all, more)));
        blocked.map_or(Ok(self.rows.len()), Err)
    }

    /// The largest value of a field, or `None` if there are no items.
    pub fn largest<F: Fact, At>(self, _: F) -> Eval<Option<F::Value>>
    where
        Fields: Has<F, At>,
        F::Value: Ord,
    {
        Ok(self.values::<F>()?.into_iter().max())
    }

    /// The smallest value of a field, or `None` if there are no items.
    pub fn smallest<F: Fact, At>(self, _: F) -> Eval<Option<F::Value>>
    where
        Fields: Has<F, At>,
        F::Value: Ord,
    {
        Ok(self.values::<F>()?.into_iter().min())
    }

    /// Whether any item's field passes a test. True as soon as one is known to, even if the list
    /// is unfinished.
    pub fn any<F: Fact, At>(self, _: F, test: impl Fn(F::Value) -> bool) -> Eval<bool>
    where
        Fields: Has<F, At>,
    {
        let passes = |row: &Row| row.unsure.is_none() && row.get::<F>().is_ok_and(&test);
        if self.rows.iter().any(passes) {
            return Ok(true);
        }
        self.values::<F>().map(|_| false)
    }

    /// Whether every item's field passes a test. False as soon as one is known not to.
    pub fn all<F: Fact, At>(self, field: F, test: impl Fn(F::Value) -> bool) -> Eval<bool>
    where
        Fields: Has<F, At>,
    {
        self.any(field, |value| !test(value)).map(|fails| !fails)
    }

    /// Groups the items that share a value, such as the W-2s from one employer.
    pub fn by<F: Fact, At>(self, _: F) -> Groups<F::Value, Fields>
    where
        Fields: Has<F, At>,
        F::Value: Ord,
    {
        let mut groups: BTreeMap<F::Value, Vec<Row>> = BTreeMap::new();
        let mut blocked = self.unfinished;
        for row in self.rows {
            match row.get::<F>() {
                Ok(value) => groups.entry(value).or_default().push(row),
                Err(more) => blocked = Some(and(blocked, more)),
            }
        }
        Groups {
            groups,
            blocked,
            reads: PhantomData,
        }
    }

    fn values<F: Fact>(&self) -> Eval<Vec<F::Value>> {
        known::<F>(&self.rows, self.unfinished.clone())
    }
}

/// A field of every row, or everything that blocks any of them.
fn known<F: Fact>(rows: &[Row], mut blocked: Option<Blocked>) -> Eval<Vec<F::Value>> {
    let mut values = Vec::new();
    for row in rows {
        // Until we know that a row counts, don't ask for the rest of it.
        match row.unsure.clone().map_or_else(|| row.get::<F>(), Err) {
            Ok(value) => values.push(value),
            Err(more) => blocked = Some(and(blocked, more)),
        }
    }
    blocked.map_or(Ok(values), Err)
}

/// Items grouped by a value they share.
pub struct Groups<K, Fields> {
    groups: BTreeMap<K, Vec<Row>>,
    blocked: Option<Blocked>,
    reads: PhantomData<Fields>,
}

impl<K: Ord, Fields> Groups<K, Fields> {
    /// The total of a field in each group.
    pub fn sum<F: Fact, At>(self, _: F) -> Eval<BTreeMap<K, F::Value>>
    where
        Fields: Has<F, At>,
        F::Value: Sum,
    {
        let mut totals = BTreeMap::new();
        let mut blocked = self.blocked;
        for (key, rows) in self.groups {
            match known::<F>(&rows, None) {
                Ok(values) => {
                    totals.insert(key, values.into_iter().sum());
                }
                Err(more) => blocked = Some(and(blocked, more)),
            }
        }
        blocked.map_or(Ok(totals), Err)
    }
}

/// The fields a rule reads from each item: one fact, or up to six in brackets.
#[diagnostic::on_unimplemented(
    message = "`{Self}` isn't a field, or a bracketed list of up to six fields",
    note = "write `List<facts::W2s, (Wages, StatutoryEmployee)>`"
)]
pub trait FieldList {
    /// What reading these fields from each item of `L` declares.
    type Each<L: ScopeName>: EachRead;

    fn read(source: &dyn Source, item: &Subject) -> Vec<(FactKey, Eval<Value>)>;
}

pub trait EachRead {
    const READS: &'static [Read];
}

/// That `F` is one of the fields a list was declared with. `At` is worked out by the compiler.
#[diagnostic::on_unimplemented(
    message = "this rule doesn't declare that it reads `{F}`",
    label = "add it to the fields in the rule's `List`"
)]
pub trait Has<F, At> {}

pub struct At<const N: usize>;

macro_rules! field_lists {
    ($(($($field:ident $n:literal),+))+) => {$(
        impl<$($field: Fact),+> FieldList for ($($field,)+) {
            type Each<Items: ScopeName> = (PhantomData<Items>, Self);

            fn read(source: &dyn Source, item: &Subject) -> Vec<(FactKey, Eval<Value>)> {
                vec![$(($field::KEY, read_value::<$field>(source, item))),+]
            }
        }

        impl<Items: ScopeName, $($field: Fact),+> EachRead for (PhantomData<Items>, ($($field,)+)) {
            const READS: &'static [Read] = &[$(Read {
                fact: $field::KEY,
                scope: $field::SCOPE,
                each: Some(Items::SCOPE),
            }),+];
        }

        field_lists!(@has ($($field),+) $($field $n)+);
    )+};
    (@has $all:tt $($field:ident $n:literal)+) => {
        $(field_lists!(@one $all $field $n);)+
    };
    (@one ($($all:ident),+) $field:ident $n:literal) => {
        impl<$($all: Fact),+> Has<$field, At<$n>> for ($($all,)+) {}
    };
}

field_lists! {
    (A 0)
    (A 0, B 1)
    (A 0, B 1, C 2)
    (A 0, B 1, C 2, D 3)
    (A 0, B 1, C 2, D 3, E 4)
    (A 0, B 1, C 2, D 3, E 4, G 5)
}

impl<F: Fact> FieldList for F {
    type Each<L: ScopeName> = (PhantomData<L>, (F,));

    fn read(source: &dyn Source, item: &Subject) -> Vec<(FactKey, Eval<Value>)> {
        <(F,)>::read(source, item)
    }
}

impl<F: Fact> Has<F, At<0>> for F {}
