//! Works out facts, remembers how, and says what is still needed.

use std::cell::RefCell;
use std::collections::{BTreeMap, BTreeSet};

use super::answers::{AnswerProblem, Answers};
use super::blocked::{Blocked, Effect, Eval, Gap};
use super::fact::{EntityId, Fact, FactKey, FactRef, ItemRef, Scope, Subject};
use super::rule::{Found, Read, Rule, Source, and, typed};
use super::ruleset::Ruleset;
use super::value::Value;

/// One household's results for one year. Each fact is worked out once, when first asked for.
pub struct Evaluation<'a> {
    ruleset: &'a Ruleset,
    answers: &'a Answers,
    steps: RefCell<BTreeMap<FactRef, Step>>,
    /// The facts being worked out, each with what it has read so far.
    working: RefCell<Vec<Vec<FactRef>>>,
}

/// How one fact got its value.
#[derive(Clone, Debug)]
pub struct Step {
    pub fact: FactRef,
    pub result: Eval<Value>,
    pub by: By,
    /// Every fact that was read, in order, including who owns an item and whether a list is
    /// finished.
    pub reads: Vec<FactRef>,
}

/// Where a fact's value came from.
#[derive(Clone, Copy, Debug)]
pub enum By {
    Rule(Rule),
    Answer,
    /// Nobody has answered it.
    Nothing,
}

impl<'a> Evaluation<'a> {
    /// Fails if any answer can't be right, so that a mistake is never ignored.
    pub fn new(ruleset: &'a Ruleset, answers: &'a Answers) -> Result<Self, Vec<AnswerProblem>> {
        let problems = answers.check(ruleset);
        if !problems.is_empty() {
            return Err(problems);
        }
        Ok(Self {
            ruleset,
            answers,
            steps: RefCell::default(),
            working: RefCell::default(),
        })
    }

    /// One fact. `None` if the subject isn't the kind of thing `F` is about.
    pub fn get<F: Fact>(&self, subject: Subject) -> Option<Eval<F::Value>> {
        let fact = FactRef::new::<F>(subject)?;
        let result = self.value(&fact);
        Some(result.and_then(|value| typed::<F>(value, fact.subject())))
    }

    /// One fact, by name.
    pub fn result(&self, fact: &FactRef) -> Eval<Value> {
        self.value(fact)
    }

    /// Everything that rules work out, for everyone and everything it could be about.
    pub fn results(&self) -> BTreeMap<FactRef, Eval<Value>> {
        let facts = (self.ruleset.facts()).filter(|fact| self.ruleset.rule(fact.key).is_some());
        facts
            .flat_map(|fact| {
                let subjects = self.answers.subjects(fact.scope).into_iter();
                subjects.map(|subject| FactRef::unchecked(fact.key, subject))
            })
            .map(|fact| {
                let result = self.value(&fact);
                (fact, result)
            })
            .collect()
    }

    /// Missing facts that block these goals.
    pub fn needed_now(&self, goals: &[FactRef]) -> BTreeSet<FactRef> {
        let blocked = goals.iter().filter_map(|goal| self.value(goal).err());
        blocked
            .flat_map(|blocked| blocked.missing_facts().clone())
            .collect()
    }

    /// Unanswered facts that could still matter to these goals. Always includes `needed_now`.
    ///
    /// This follows what rules declare, so it can include a fact that turns out not to matter.
    pub fn possibly_needed(&self, goals: &[FactRef]) -> BTreeSet<FactRef> {
        // More answers never change a known result, so nothing behind one can matter.
        self.unanswered(goals, |fact| self.value(fact).is_err())
    }

    /// Unanswered facts that these goals could have needed, but that no longer affect them.
    pub fn not_needed(&self, goals: &[FactRef]) -> BTreeSet<FactRef> {
        let ever = self.unanswered(goals, |_| true);
        &ever - &self.possibly_needed(goals)
    }

    /// How a fact got its value: its own step first, then everything behind it, each once.
    pub fn explain(&self, fact: &FactRef) -> Vec<Step> {
        // Works it out, if nothing has yet.
        let _ = self.value(fact);
        let mut seen = BTreeSet::new();
        let mut next = vec![fact.clone()];
        let mut explained = Vec::new();
        while let Some(fact) = next.pop() {
            if !seen.insert(fact.clone()) {
                continue;
            }
            if let Some(step) = self.steps.borrow().get(&fact) {
                next.extend(step.reads.iter().rev().cloned());
                explained.push(step.clone());
            }
        }
        explained
    }

    fn unanswered(
        &self,
        goals: &[FactRef],
        follow: impl Fn(&FactRef) -> bool,
    ) -> BTreeSet<FactRef> {
        let mut seen = BTreeSet::new();
        let mut next = goals.to_vec();
        let mut unanswered = BTreeSet::new();
        while let Some(fact) = next.pop() {
            if !seen.insert(fact.clone()) || self.answers.get(&fact).is_some() || !follow(&fact) {
                continue;
            }
            if self.ruleset.why_not(&fact).is_some() {
                continue;
            }
            if self.ruleset.rule(fact.key()).is_none() {
                unanswered.insert(fact);
                continue;
            }
            for read in self.ruleset.reads(fact.key()) {
                next.extend(self.could_read(fact.subject(), read));
            }
        }
        unanswered
    }

    /// The facts that one declared input stands for, and those that decide which they are.
    fn could_read(&self, subject: &Subject, read: &Read) -> Vec<FactRef> {
        let mut facts = Vec::new();
        let subjects = match read.each {
            None => vec![subject.clone()],
            Some(each) => {
                let found = self.list_below(subject, each, true);
                let unfinished = found.unfinished.iter();
                facts.extend(unfinished.flat_map(|blocked| blocked.missing_facts().clone()));
                found.items
            }
        };
        for subject in subjects {
            match self.above(&subject, read.scope) {
                Ok(Some(owner)) => facts.push(FactRef::unchecked(read.fact, owner)),
                Ok(None) => {}
                Err(blocked) => facts.extend(blocked.missing_facts().clone()),
            }
        }
        facts
    }

    fn work_out(&self, fact: &FactRef) -> Step {
        let step = |result, by, reads| Step {
            fact: fact.clone(),
            result,
            by,
            reads,
        };
        if let Some(value) = self.answers.get(fact) {
            return step(Ok(value.clone()), By::Answer, Vec::new());
        }
        if let Some(reason) = self.ruleset.why_not(fact) {
            let gap = Blocked::unsupported(Gap {
                fact: fact.clone(),
                reason,
                effect: Effect::Unclear,
            });
            return step(Err(gap), By::Nothing, Vec::new());
        }
        let Some(rule) = self.ruleset.rule(fact.key()) else {
            let missing = Blocked::missing(fact.clone());
            return step(Err(missing), By::Nothing, Vec::new());
        };
        self.working.borrow_mut().push(Vec::new());
        let result = (rule.run)(self, fact.subject());
        let reads = self.working.borrow_mut().pop().unwrap_or_default();
        step(result, By::Rule(*rule), reads)
    }

    /// The person an item belongs to. `None` if it belongs to the whole household.
    fn owner(&self, item: &ItemRef) -> Eval<Option<EntityId>> {
        let list = self.ruleset.outermost(Scope::Item(item.list()));
        let Some(key) = list.and_then(|list| list.belongs_to) else {
            return Ok(None);
        };
        let mut outermost = item.clone();
        while let Some(parent) = outermost.parent() {
            outermost = parent;
        }
        match self.value(&FactRef::unchecked(key, Subject::Item(outermost)))? {
            Value::Id(owner) => Ok(Some(owner)),
            _ => Ok(None),
        }
    }

    /// What blocks us from knowing that the list held by `holder` is finished.
    fn unfinished(&self, holder: Subject, list: FactKey) -> Option<Blocked> {
        let complete = FactRef::unchecked(list, holder);
        match self.value(&complete) {
            Ok(Value::Bool(true)) => None,
            // "No, there are more" leaves the same question open.
            Ok(_) => Some(Blocked::missing(complete)),
            Err(blocked) => Some(blocked),
        }
    }

    /// The items of a list that are at or below a subject. `unowned` says whether to include the
    /// ones that could be, because we don't know whose they are.
    fn items_below(&self, subject: &Subject, scope: Scope, unowned: bool) -> Found {
        let mut found = Found {
            items: Vec::new(),
            unfinished: None,
        };
        let people = match subject {
            Subject::Return(id) => self
                .answers
                .tax_return(id)
                .map(|known| known.people.clone()),
            Subject::Person(id) => Some(vec![id.clone()]),
            _ => None,
        };
        for item in self.answers.items() {
            if Scope::Item(item.list()) != scope {
                continue;
            }
            let inside = match (subject, &people) {
                (Subject::Item(holder), _) => item.ids().starts_with(holder.ids()),
                (_, Some(people)) => match self.owner(item) {
                    Ok(owner) => owner.is_some_and(|owner| people.contains(&owner)),
                    Err(blocked) => {
                        found.unfinished = Some(and(found.unfinished.take(), blocked));
                        unowned
                    }
                },
                (_, None) => true,
            };
            if inside {
                found.items.push(Subject::Item(item.clone()));
            }
        }
        found
    }

    /// Everything of this scope below a subject, and what stops us knowing that it is everything.
    fn list_below(&self, subject: &Subject, scope: Scope, unowned: bool) -> Found {
        let mut found = Found {
            items: Vec::new(),
            unfinished: None,
        };
        let on_return = match subject {
            Subject::Return(id) => self.answers.tax_return(id),
            _ => None,
        };
        match scope {
            Scope::Person => {
                let people = on_return.map_or(self.answers.people(), |known| &known.people);
                found.items = people.iter().cloned().map(Subject::Person).collect();
            }
            Scope::Dependent => {
                let all = on_return.map_or(self.answers.dependents(), |known| &known.dependents);
                found.items = all.iter().cloned().map(Subject::Dependent).collect();
            }
            _ => found = self.items_below(subject, scope, unowned),
        }

        // Every list between the subject and these items must be finished.
        let mut level = self.ruleset.list(scope);
        while let Some(list) = level {
            let parent = match list.scope {
                Scope::Item(key) => key.parent().map(Scope::Item),
                _ => None,
            };
            let holders = match parent {
                None => vec![Subject::Household],
                Some(parent) => {
                    let holders = self.items_below(subject, parent, unowned);
                    // A document that could be theirs may have rows nobody has listed.
                    if let Some(blocked) = holders.unfinished {
                        found.unfinished = Some(and(found.unfinished.take(), blocked));
                    }
                    holders.items
                }
            };
            for holder in holders {
                if let Some(blocked) = self.unfinished(holder, list.complete) {
                    found.unfinished = Some(and(found.unfinished.take(), blocked));
                }
            }
            level = parent
                .filter(|parent| subject.scope() != *parent)
                .and_then(|parent| self.ruleset.list(parent));
        }
        found
    }
}

impl Source for Evaluation<'_> {
    fn year(&self) -> u16 {
        self.ruleset.year()
    }

    fn value(&self, fact: &FactRef) -> Eval<Value> {
        if let Some(reads) = self.working.borrow_mut().last_mut() {
            reads.push(fact.clone());
        }
        let known = self
            .steps
            .borrow()
            .get(fact)
            .map(|step| step.result.clone());
        if let Some(result) = known {
            return result;
        }
        // `Ruleset` has checked that there are no loops, so this always ends.
        let step = self.work_out(fact);
        let result = step.result.clone();
        self.steps.borrow_mut().insert(fact.clone(), step);
        result
    }

    fn above(&self, subject: &Subject, scope: Scope) -> Eval<Option<Subject>> {
        if subject.scope() == scope {
            return Ok(Some(subject.clone()));
        }
        Ok(match (scope, subject) {
            (Scope::Household, _) => Some(Subject::Household),
            (Scope::Item(_), Subject::Item(item)) => {
                let mut holder = item.parent();
                while let Some(item) = &holder
                    && Scope::Item(item.list()) != scope
                {
                    holder = item.parent();
                }
                holder.map(Subject::Item)
            }
            (Scope::Person, Subject::Item(item)) => self.owner(item)?.map(Subject::Person),
            (Scope::Return, Subject::Item(item)) => match self.owner(item)? {
                Some(owner) => self.above(&Subject::Person(owner), scope)?,
                None => None,
            },
            (Scope::Return, _) => {
                let known = self.answers.return_of(subject);
                known.map(|known| Subject::Return(known.id.clone()))
            }
            _ => None,
        })
    }

    fn below(&self, subject: &Subject, scope: Scope) -> Found {
        self.list_below(subject, scope, false)
    }
}
