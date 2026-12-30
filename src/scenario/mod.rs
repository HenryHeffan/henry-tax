//! Tests part of the graph: set some facts, and ask for another.
//!
//! ```ignore
//! let scenario = Scenario::new(2025)
//!     .set::<us::Agi>(Money::dollars(60_000))
//!     .set::<us::TotalDeductions>(Money::dollars(15_750));
//! assert_eq!(scenario.eval::<us::TaxableIncome>(), Ok(Money::dollars(44_250)));
//! ```
//!
//! Setting a fact that a rule works out replaces the rule. It starts with one person, `p1`, on
//! one return, `r1`. Mistakes in a test panic, so this exists only while testing.

use crate::engine::{
    Answers, EntityId, Eval, Evaluation, Fact, Ruleset, Scope, Subject, TaxReturn,
};
use crate::rulebook;

#[derive(Clone)]
pub struct Scenario {
    ruleset: Ruleset,
    answers: Answers,
    tax_return: TaxReturn,
}

fn id(text: &str) -> EntityId {
    EntityId::new(text).expect("an id")
}

impl Scenario {
    pub fn new(year: u16) -> Self {
        Self::with(rulebook::for_year(year).expect("a year with rules"))
    }

    pub fn with(ruleset: Ruleset) -> Self {
        let mut answers = Answers::default();
        answers.add_person(id("p1"));
        Self {
            ruleset,
            answers,
            tax_return: TaxReturn {
                id: id("r1"),
                people: vec![id("p1")],
                dependents: Vec::new(),
            },
        }
    }

    /// Adds a person, dependent or item, such as `person/p2` or `w2s/w1`. People and dependents
    /// join the return.
    #[must_use]
    pub fn add(mut self, about: &str) -> Self {
        match self.subject(about) {
            Subject::Person(id) => {
                self.answers.add_person(id.clone());
                self.tax_return.people.push(id);
            }
            Subject::Dependent(id) => {
                self.answers.add_dependent(id.clone());
                self.tax_return.dependents.push(id);
            }
            Subject::Item(item) => self.answers.add_item(item),
            other => panic!("{other} is always there"),
        }
        self
    }

    /// Sets a fact about the household, the return or `p1`.
    #[must_use]
    pub fn set<F: Fact>(self, value: F::Value) -> Self {
        let about = usual(F::SCOPE);
        self.set_on::<F>(about, value)
    }

    /// Sets a fact about something else, such as `w2s/w1`.
    #[must_use]
    pub fn set_on<F: Fact>(mut self, about: &str, value: F::Value) -> Self {
        let subject = self.subject(about);
        assert!(
            self.answers.set::<F>(subject, value),
            "{} isn't about {about}",
            F::KEY
        );
        self
    }

    /// Works out a fact about the household, the return or `p1`.
    pub fn eval<F: Fact>(&self) -> Eval<F::Value> {
        self.eval_on::<F>(usual(F::SCOPE))
    }

    /// Works out a fact about something else, such as `w2s/w1`.
    pub fn eval_on<F: Fact>(&self, about: &str) -> Eval<F::Value> {
        let mut answers = self.answers.clone();
        answers.add_return(self.tax_return.clone());
        let evaluation = match Evaluation::new(&self.ruleset, &answers) {
            Ok(evaluation) => evaluation,
            Err(problems) => {
                let problems: Vec<_> = problems.iter().map(ToString::to_string).collect();
                panic!("{}", problems.join("; "))
            }
        };
        let result = evaluation.get::<F>(self.subject(about));
        result.unwrap_or_else(|| panic!("{} isn't about {about}", F::KEY))
    }

    /// What blocks a fact about the household, the return or `p1`, such as
    /// `facts.w2s.wages of w2s/w1`. Something unsupported starts with `unsupported`.
    pub fn blocked<F: Fact>(&self) -> Vec<String> {
        let Err(blocked) = self.eval::<F>() else {
            return Vec::new();
        };
        let missing = blocked.missing_facts().iter().map(ToString::to_string);
        let gaps = blocked.gaps().iter();
        missing
            .chain(gaps.map(|gap| format!("unsupported {}", gap.fact)))
            .collect()
    }

    fn subject(&self, about: &str) -> Subject {
        let subject = self.ruleset.subject(about);
        subject.unwrap_or_else(|| panic!("`{about}` isn't written like anything in a household"))
    }
}

fn usual(scope: Scope) -> &'static str {
    match scope {
        Scope::Household => "household",
        Scope::Return => "return/r1",
        Scope::Person => "person/p1",
        _ => panic!("say which one, with `set_on` or `eval_on`"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::engine::Money;
    use crate::engine::samples::{MODULES, sale, town};

    fn sale() -> Scenario {
        Scenario::with(Ruleset::new(2025, &MODULES, &[]).unwrap())
    }

    #[test]
    fn setting_a_result_cuts_the_graph_there() {
        let scenario = sale()
            .set::<sale::StallSize>(sale::StallSize::Small)
            .set::<town::TakingsFromTrays>(Money::dollars(1_000));
        // 1,000 less the 600 pitch fee and the 50 power fee.
        assert_eq!(scenario.eval::<town::Profit>(), Ok(Money::dollars(350)));
        assert!(scenario.blocked::<town::Profit>().is_empty());
        assert_eq!(
            sale().blocked::<town::Costs>(),
            ["sale.stall_size of return/r1"]
        );
        let post = sale().set::<sale::SoldByPost>(true);
        let blocked = post.blocked::<town::PostageRefund>();
        assert_eq!(blocked, ["unsupported town.postage_refund of return/r1"]);
    }

    #[test]
    fn it_starts_with_the_real_rules() {
        assert_eq!(Scenario::new(2025).ruleset.year(), 2025);
    }

    #[test]
    fn people_and_items() {
        let scenario = sale()
            .add("person/p2")
            .add("dependent/d1")
            .add("trays/t1")
            .set::<sale::trays::Complete>(true)
            .set::<sale::dependents::Complete>(true)
            .set_on::<sale::trays::Owner>("trays/t1", id("p2"))
            .set_on::<sale::trays::Takings>("trays/t1", Money::dollars(7))
            .set_on::<sale::trays::GivenAway>("trays/t1", false)
            .set_on::<sale::dependent::WoreApron>("dependent/d1", false);
        assert_eq!(
            scenario.eval::<town::TakingsFromTrays>(),
            Ok(Money::dollars(7))
        );
        assert_eq!(scenario.eval::<town::FullHelpers>(), Ok(0));
        let qualifies = scenario.eval_on::<town::dependent::Qualifies>("dependent/d1");
        assert_eq!(qualifies, Ok(false));
    }

    #[test]
    #[should_panic(expected = "say which one")]
    fn an_item_must_be_named() {
        let _ = sale().set::<sale::trays::Takings>(Money::ZERO);
    }

    #[test]
    #[should_panic(expected = "isn't in the household")]
    fn a_forgotten_item_is_an_error() {
        let scenario = sale().set_on::<sale::trays::Takings>("trays/t1", Money::ZERO);
        let _ = scenario.eval::<town::Profit>();
    }
}
