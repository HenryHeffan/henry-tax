//! The rules for one tax year, checked before anything runs.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt;

use super::fact::{EntityId, FactInfo, FactKey, FactRef, ItemRef, Scope, Subject};
use super::param::ParamInfo;
use super::rule::{Read, Rule, Years};
use super::value::Kind;

/// What one part of the library declares, such as a tax topic or a state.
#[derive(Clone, Copy, Debug)]
pub struct Module {
    pub facts: &'static [&'static [FactInfo]],
    pub lists: &'static [&'static [ListInfo]],
    pub rules: &'static [&'static [Rule]],
    pub params: &'static [&'static [ParamInfo]],
    pub outcomes: &'static [CodeOutcomes],
}

impl Module {
    /// Nothing, for a module that declares only some of these.
    pub const EMPTY: Self = Self {
        facts: &[],
        lists: &[],
        rules: &[],
        params: &[],
        outcomes: &[],
    };
}

/// What becomes of each code in a set. `outcomes!` makes these.
#[derive(Clone, Copy, Debug)]
pub struct CodeOutcomes {
    pub codes: Kind,
    pub outcomes: &'static [(&'static str, Outcome)],
}

#[derive(Clone, Copy, Debug)]
pub enum Outcome {
    /// This rule reads it, even if only to say it is unsupported.
    Rule(Rule),
    /// Why it changes nothing.
    NoEffect(&'static str),
}

/// How to tell that a list is finished, and whose its items are.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ListInfo {
    pub scope: Scope,
    /// True once everything is listed. It belongs to whatever holds the list.
    pub complete: FactKey,
    /// The fact that holds the owner's id. `None` if the items belong to the whole household, or
    /// are inside another item.
    pub belongs_to: Option<FactKey>,
    /// What one item is, in a sentence.
    pub about: &'static str,
    /// The box or line it is copied from, which can change from year to year.
    pub paper: &'static [(Years, &'static str)],
}

impl ListInfo {
    /// The box or line it is copied from in this year.
    pub fn label(&self, year: u16) -> Option<&'static str> {
        let (_, label) = self.paper.iter().find(|(years, _)| years.contain(year))?;
        Some(label)
    }
}

/// The facts and rules that apply in one tax year. Making one checks that they fit together.
#[derive(Clone, Debug)]
pub struct Ruleset {
    year: u16,
    facts: BTreeMap<FactKey, FactInfo>,
    lists: Vec<ListInfo>,
    rules: BTreeMap<FactKey, Rule>,
    /// Facts that a rule works out in some year.
    ever_produced: BTreeSet<FactKey>,
}

/// Something wrong with how facts and rules fit together.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum RulesetProblem {
    FactDeclaredTwice(FactKey),
    TwoRules(FactKey, &'static str, &'static str),
    /// A rule reads or produces a fact that nobody declared.
    UndeclaredFact(&'static str, FactKey),
    /// A rule reads a fact that rules produce in other years, but not in this one.
    NotThisYear(&'static str, FactKey),
    /// A rule reads a number that has no value this year.
    NoNumber(&'static str, FactKey),
    /// A rule reads a list that nobody declared.
    UndeclaredList(&'static str, Scope),
    /// A rule for a return or person reads a list that doesn't say whose its items are.
    ListWithoutOwner(&'static str, Scope),
    /// Each fact here needs the next, and the last needs the first.
    Loop(Vec<FactKey>),
}

impl fmt::Display for RulesetProblem {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::FactDeclaredTwice(fact) => write!(f, "`{fact}` is declared twice"),
            Self::TwoRules(fact, a, b) => {
                write!(f, "`{a}` and `{b}` both produce `{fact}` this year")
            }
            Self::UndeclaredFact(rule, fact) => {
                write!(f, "`{rule}` uses `{fact}`, which isn't declared")
            }
            Self::NotThisYear(rule, fact) => {
                write!(
                    f,
                    "`{rule}` reads `{fact}`, which no rule produces this year"
                )
            }
            Self::NoNumber(rule, number) => {
                write!(
                    f,
                    "`{rule}` reads `{number}`, which has no number this year"
                )
            }
            Self::UndeclaredList(rule, list) => {
                write!(f, "`{rule}` reads the list {list:?}, which isn't declared")
            }
            Self::ListWithoutOwner(rule, list) => write!(
                f,
                "`{rule}` reads the list {list:?}, which doesn't say whose its items are"
            ),
            Self::Loop(facts) => {
                f.write_str("these facts need each other: ")?;
                for fact in facts {
                    write!(f, "`{fact}` needs ")?;
                }
                facts.first().map_or(Ok(()), |first| write!(f, "`{first}`"))
            }
        }
    }
}

impl Ruleset {
    /// The rules for a year. Each rule in `changes` replaces the usual one for its fact, for a
    /// state that follows an older federal law.
    pub fn new(
        year: u16,
        modules: &[Module],
        changes: &[Rule],
    ) -> Result<Self, Vec<RulesetProblem>> {
        let mut problems = Vec::new();

        let mut facts = BTreeMap::new();
        for fact in modules.iter().flat_map(|module| module.facts.concat()) {
            if facts.insert(fact.key, fact).is_some() {
                problems.push(RulesetProblem::FactDeclaredTwice(fact.key));
            }
        }

        let all_rules = || {
            modules
                .iter()
                .flat_map(|module| module.rules.iter().copied().flatten())
        };
        let mut rules: BTreeMap<FactKey, Rule> = BTreeMap::new();
        for rule in all_rules().filter(|rule| rule.years.contain(year)) {
            if let Some(other) = rules.insert(rule.fact, *rule) {
                problems.push(RulesetProblem::TwoRules(rule.fact, other.name, rule.name));
            }
        }
        rules.extend(changes.iter().map(|rule| (rule.fact, *rule)));

        let ruleset = Self {
            year,
            facts,
            lists: modules
                .iter()
                .flat_map(|module| module.lists.concat())
                .collect(),
            rules,
            ever_produced: all_rules().map(|rule| rule.fact).collect(),
        };
        for rule in ruleset.rules.values() {
            ruleset.check_rule(rule, &mut problems);
        }
        ruleset.find_loops(&mut problems);
        if problems.is_empty() {
            Ok(ruleset)
        } else {
            Err(problems)
        }
    }

    fn check_rule(&self, rule: &Rule, problems: &mut Vec<RulesetProblem>) {
        let reads = || rule.inputs.iter().copied().flatten();
        for fact in std::iter::once(rule.fact).chain(reads().map(|read| read.fact)) {
            if !self.facts.contains_key(&fact) {
                problems.push(RulesetProblem::UndeclaredFact(rule.name, fact));
            } else if self.ever_produced.contains(&fact) && !self.rules.contains_key(&fact) {
                problems.push(RulesetProblem::NotThisYear(rule.name, fact));
            }
        }
        for number in rule.params.iter().copied().flatten() {
            if number.source(self.year).is_none() {
                problems.push(RulesetProblem::NoNumber(rule.name, number.key));
            }
        }
        // The people on a return are always known, so they need no list.
        let mut lists: Vec<_> = reads().filter_map(|read| read.each).collect();
        lists.dedup();
        for list in lists.into_iter().filter(|list| *list != Scope::Person) {
            let Some(outermost) = self.outermost(list) else {
                problems.push(RulesetProblem::UndeclaredList(rule.name, list));
                continue;
            };
            let needs_owner = matches!(rule.scope, Scope::Return | Scope::Person)
                && matches!(list, Scope::Item(_));
            if needs_owner && outermost.belongs_to.is_none() {
                problems.push(RulesetProblem::ListWithoutOwner(rule.name, list));
            }
        }
    }

    fn find_loops(&self, problems: &mut Vec<RulesetProblem>) {
        let mut finished = BTreeSet::new();
        for start in self.rules.keys() {
            // The facts being followed, each with the ones it still has to visit.
            let mut path = vec![(*start, self.needs(*start))];
            while let Some((fact, needs)) = path.last_mut() {
                let Some(next) = needs.pop() else {
                    finished.insert(*fact);
                    path.pop();
                    continue;
                };
                if let Some(at) = path.iter().position(|(fact, _)| *fact == next) {
                    let facts = path[at..].iter().map(|(fact, _)| *fact).collect();
                    problems.push(RulesetProblem::Loop(facts));
                } else if !finished.contains(&next) {
                    path.push((next, self.needs(next)));
                }
            }
        }
    }

    /// Every fact that a fact's rule could read, with the ones that say whose an item is and
    /// whether a list is finished.
    fn needs(&self, fact: FactKey) -> Vec<FactKey> {
        let mut needs = Vec::new();
        for read in self.reads(fact) {
            needs.push(read.fact);
            let mut level = read.each.and_then(|each| self.list(each));
            while let Some(list) = level {
                needs.push(list.complete);
                level = match list.scope {
                    Scope::Item(key) => key.parent().and_then(|key| self.list(Scope::Item(key))),
                    _ => None,
                };
            }
            let scope = self.rules.get(&fact).map(|rule| rule.scope);
            for scope in read.each.into_iter().chain(scope) {
                needs.extend(self.outermost(scope).and_then(|list| list.belongs_to));
            }
        }
        needs
    }

    /// What a fact's rule declares it reads. Nothing if the fact isn't worked out by a rule.
    pub(super) fn reads(&self, fact: FactKey) -> impl Iterator<Item = &'static Read> {
        let inputs = self.rules.get(&fact).map_or(&[][..], |rule| rule.inputs);
        inputs.iter().copied().flatten()
    }

    pub fn year(&self) -> u16 {
        self.year
    }

    pub fn fact(&self, key: FactKey) -> Option<&FactInfo> {
        self.facts.get(&key)
    }

    /// Every declared fact, in order of name.
    pub fn facts(&self) -> impl Iterator<Item = &FactInfo> {
        self.facts.values()
    }

    pub fn lists(&self) -> &[ListInfo] {
        &self.lists
    }

    /// Whether a rule works this out in any year, so that nobody is asked for it.
    pub fn is_worked_out(&self, fact: FactKey) -> bool {
        self.ever_produced.contains(&fact)
    }

    /// Reads what `Subject` writes, such as `person/p1` or `w2s.states/w1/s1`. It may name
    /// something that isn't in the household.
    pub fn subject(&self, text: &str) -> Option<Subject> {
        if text == "household" {
            return Some(Subject::Household);
        }
        let (kind, ids) = text.split_once('/')?;
        let mut ids = ids
            .split('/')
            .map(EntityId::new)
            .collect::<Option<Vec<_>>>()?;
        let simple: fn(EntityId) -> Subject = match kind {
            "return" => Subject::Return,
            "person" => Subject::Person,
            "dependent" => Subject::Dependent,
            _ => {
                let list = self.lists.iter().find_map(|list| match list.scope {
                    Scope::Item(key) if key.as_str() == kind => Some(key),
                    _ => None,
                })?;
                return ItemRef::new(list, ids).map(Subject::Item);
            }
        };
        let id = ids.pop()?;
        ids.is_empty().then(|| simple(id))
    }

    pub fn rule(&self, fact: FactKey) -> Option<&Rule> {
        self.rules.get(&fact)
    }

    /// Why a fact can be neither worked out nor answered this year. `None` if it can.
    pub(super) fn why_not(&self, fact: &FactRef) -> Option<&'static str> {
        match self.facts.get(&fact.key()) {
            None => Some("there is no such fact"),
            Some(info) if info.scope != fact.subject().scope() => {
                Some("that fact isn't about this")
            }
            Some(_)
                if self.ever_produced.contains(&fact.key())
                    && !self.rules.contains_key(&fact.key()) =>
            {
                Some("no rule works this out for this year")
            }
            Some(_) => None,
        }
    }

    /// The list that holds items of this scope.
    pub(super) fn list(&self, scope: Scope) -> Option<&ListInfo> {
        self.lists.iter().find(|list| list.scope == scope)
    }

    /// The outermost list around items of this scope, which says whose they are.
    pub(super) fn outermost(&self, scope: Scope) -> Option<&ListInfo> {
        let mut info = self.list(scope)?;
        while let Scope::Item(list) = info.scope
            && let Some(parent) = list.parent()
        {
            info = self.list(Scope::Item(parent))?;
        }
        Some(info)
    }
}
