//! Sample rules in the real syntax, for gate 0, and tests that run them.
//!
//! They show how rules read. They are not the project's tax rules: those are written from the
//! sources by a rule writer, and checked by someone else.

use std::collections::BTreeMap;

use super::*;

mod facts {
    use crate::engine::{Dependent, EntityId, Money, Return, choice, codes, facts, list};

    facts! {
        facts, scope = Return {
            /// Whether anyone on this return paid income tax to a foreign country.
            paid_foreign_tax: bool,
        }
    }

    choice! {
        /// How this return is filed.
        facts.filing_status, scope = Return {
            Single, MarriedJoint, MarriedSeparate, HeadOfHousehold, SurvivingSpouse,
        }
    }

    codes! {
        /// Some of the codes in box 12 of Form W-2.
        W2Code { D, Q, W, II: 2024.., TP: 2026.. }
    }

    codes! {
        /// Some of the states.
        UsState { GA, MA, NY }
    }

    list! {
        /// One Form W-2, copied as printed.
        facts.w2s, belongs_to = owner {
            /// Whose W-2 it is.
            #[paper("a")]
            owner: EntityId,
            /// The employer's identification number.
            #[paper("b")]
            employer_ein: String,
            /// Wages, tips and other compensation.
            #[paper("1")]
            wages: Money,
            /// Social Security tax withheld.
            #[paper("4")]
            social_security_withheld: Money,
            /// Whether the statutory employee box is checked.
            #[paper("13")]
            statutory_employee: bool,
            /// One amount with a code.
            #[paper("12")]
            coded: {
                /// The code, which gives the amount its meaning.
                code: W2Code,
                /// The amount beside the code.
                amount: Money,
            },
            /// Something the employer chose to report.
            #[paper(2023..=2025 => "14", 2026.. => "14a")]
            other: {
                /// The label the employer printed.
                label: String,
                /// The amount beside the label.
                amount: Money,
            },
            /// One state's wages and tax.
            #[paper("15 to 17")]
            states: {
                /// The state.
                state: UsState,
                /// The wages that state counts.
                wages: Money,
                /// The state income tax withheld.
                withheld: Money,
            },
        }
    }

    facts! {
        facts.dependent, scope = Dependent {
            /// Whether they are related to you in one of the ways that count.
            relationship: bool,
            /// Whether they lived with you for more than half the year.
            lived_with_you: bool,
        }
    }
}

mod us {
    use std::num::NonZeroU32;

    use super::facts::w2s::coded::{Amount, Code};
    use super::facts::w2s::{EmployerEin, SocialSecurityWithheld, StatutoryEmployee, Wages};
    use super::facts::{self, FilingStatus, W2Code, W2s};
    use crate::engine::{
        Dependent, Eval, In, List, Money, Person, Return, RoundTo, Rounding, Rule, all_of, facts,
        read_all, rule, unsupported,
    };

    facts! {
        us, scope = Return {
            /// Wages from every W-2 that count as wages on the return.
            wages_from_w2s: Money,
            /// Everything subtracted from income.
            total_deductions: Money,
            /// Income that is taxed.
            taxable_income: Money,
            /// The credit for tax paid to a foreign country.
            foreign_tax_credit: Money,
            /// Social Security tax withheld above the yearly limit, for everyone on the return.
            excess_social_security: Money,
        }
    }

    facts! {
        us.person, scope = Person {
            /// Nontaxable combat pay.
            combat_pay: Money,
            /// The most that any one employer withheld for Social Security.
            most_from_one_employer: Money,
        }
    }

    facts! {
        us.dependent, scope = Dependent {
            /// Whether they pass every test that this sample checks.
            qualifies: bool,
        }
    }

    // A total over a list.
    #[rule(
        fact = WagesFromW2s,
        scope = Return,
        years = 2023..,
        cite = "Form 1040 instructions, Line 1a; Were You a Statutory Employee?",
    )]
    fn wages_from_w2s(w2s: List<W2s, (Wages, StatutoryEmployee)>) -> Eval<Money> {
        let total = w2s.only(StatutoryEmployee, |yes| !yes).sum(Wages)?;
        Ok(total.round(RoundTo::Dollar, Rounding::HalfUp))
    }

    // A calculation, and a law that changed. The change here is invented.
    #[rule(fact = TaxableIncome, scope = Return, years = 2023..=2024, cite = "Sample")]
    fn taxable_income_v2023(
        wages: In<WagesFromW2s>,
        deductions: In<TotalDeductions>,
    ) -> Eval<Money> {
        let (wages, deductions) = read_all!(wages, deductions)?;
        Ok((wages - deductions).max(Money::ZERO))
    }

    #[rule(fact = TaxableIncome, scope = Return, years = 2025.., cite = "Sample")]
    fn taxable_income_v2025(
        wages: In<WagesFromW2s>,
        deductions: In<TotalDeductions>,
        status: In<FilingStatus>,
    ) -> Eval<Money> {
        let (wages, deductions, status) = read_all!(wages, deductions, status)?;
        let extra = match status {
            FilingStatus::MarriedJoint | FilingStatus::SurvivingSpouse => Money::dollars(200),
            FilingStatus::Single
            | FilingStatus::MarriedSeparate
            | FilingStatus::HeadOfHousehold => Money::dollars(100),
        };
        Ok((wages - deductions - extra).max(Money::ZERO))
    }

    // One box 12 code.
    #[rule(
        fact = person::CombatPay,
        scope = Person,
        years = 2023..,
        cite = "Form W-2 instructions, Box 12, Code Q",
    )]
    fn combat_pay(coded: List<facts::w2s::Coded, (Code, Amount)>) -> Eval<Money> {
        coded.only(Code, |code| code == W2Code::Q).sum(Amount)
    }

    // Groups, because one employer can issue two W-2s.
    #[rule(fact = person::MostFromOneEmployer, scope = Person, years = 2023.., cite = "Sample")]
    fn most_from_one_employer(
        w2s: List<W2s, (EmployerEin, SocialSecurityWithheld)>,
    ) -> Eval<Money> {
        let employers = w2s.by(EmployerEin).sum(SocialSecurityWithheld)?;
        Ok(employers.into_values().max().unwrap_or(Money::ZERO))
    }

    // A return that adds up a result for each person on it.
    #[rule(fact = ExcessSocialSecurity, scope = Return, years = 2023.., cite = "Sample")]
    fn excess_social_security(people: List<Person, person::MostFromOneEmployer>) -> Eval<Money> {
        const HUNDRED: RoundTo = RoundTo::Dollars(NonZeroU32::MIN.saturating_add(99));
        Ok(people
            .sum(person::MostFromOneEmployer)?
            .round(HUNDRED, Rounding::Down))
    }

    // An eligibility test.
    #[rule(fact = dependent::Qualifies, scope = Dependent, years = 2023.., cite = "Sample")]
    fn qualifies(
        relationship: In<facts::dependent::Relationship>,
        lived_with_you: In<facts::dependent::LivedWithYou>,
    ) -> Eval<bool> {
        all_of![relationship, lived_with_you]
    }

    unsupported! {
        fact = ForeignTaxCredit,
        years = 2023..,
        applies_if = facts::PaidForeignTax,
        otherwise = Money::ZERO,
        effect = MayOverpay,
        reason = "We can't work out the foreign tax credit yet.",
    }

    pub const RULES: &[Rule] = &[
        wages_from_w2s,
        taxable_income_v2023,
        taxable_income_v2025,
        combat_pay,
        most_from_one_employer,
        excess_social_security,
        qualifies,
        foreign_tax_credit,
    ];
}

mod ma {
    use super::facts::w2s::EmployerEin;
    use super::facts::w2s::states::{State, Wages};
    use super::facts::{UsState, W2s, w2s};
    use crate::engine::{Eval, In, List, Money, Rule, facts, read_all, rule};

    facts! {
        ma.w2, scope = W2s {
            /// The Massachusetts wages on one W-2.
            wages: Money,
            /// The employer and Massachusetts wages, as one line of text.
            line: String,
        }
    }

    // The state rows on one W-2.
    #[rule(fact = w2::Wages, scope = W2s, years = 2023.., cite = "Sample")]
    fn wages_on_w2(rows: List<w2s::States, (State, Wages)>) -> Eval<Money> {
        rows.only(State, |state| state == UsState::MA).sum(Wages)
    }

    // A result for each W-2, which reads another.
    #[rule(fact = w2::Line, scope = W2s, years = 2023.., cite = "Sample")]
    fn line(employer: In<EmployerEin>, wages: In<w2::Wages>) -> Eval<String> {
        let (employer, wages) = read_all!(employer, wages)?;
        Ok(format!("{employer} {wages}"))
    }

    pub const RULES: &[Rule] = &[wages_on_w2, line];
}

/// A stand-in for the evaluator that F4 will build: one return, `r`, holding everyone.
struct Sample {
    year: u16,
    facts: BTreeMap<(String, Subject), Value>,
    items: Vec<Subject>,
}

fn id(text: &str) -> EntityId {
    EntityId::new(text).unwrap()
}

/// `w2s/w1` is a W-2 and `w2s.states/w1/s1` is a row on it. `p1` is a person and `d1` a dependent.
fn subject(text: &str) -> Subject {
    let mut parts = text.split('/');
    let first = parts.next().unwrap();
    let ids: Vec<_> = parts.map(id).collect();
    match first {
        "household" => Subject::Household,
        "r" => Subject::Return(id("r")),
        _ if first.starts_with('p') => Subject::Person(id(first)),
        _ if first.starts_with('d') => Subject::Dependent(id(first)),
        _ => {
            let list = ListKey::declared(String::leak(first.to_owned()));
            Subject::Item(ItemRef::new(list, ids).unwrap())
        }
    }
}

impl Sample {
    /// Two people. The first has two W-2s from one employer, and the second has one.
    fn new() -> Self {
        let mut sample = Self {
            year: 2025,
            facts: BTreeMap::new(),
            items: Vec::new(),
        };
        for item in ["p1", "p2", "d1"] {
            sample.items.push(subject(item));
        }
        sample.set("facts.w2s.complete", "household", true);
        for (w2, owner, employer, wages, withheld) in [
            ("w1", "p1", "11-1", 1_000, 60),
            ("w2", "p1", "11-1", 500, 70),
            ("w3", "p2", "22-2", 300, 90),
        ] {
            let about = format!("w2s/{w2}");
            sample.items.push(subject(&about));
            sample.set("facts.w2s.owner", &about, id(owner));
            sample.set("facts.w2s.employer_ein", &about, employer.to_owned());
            sample.set("facts.w2s.wages", &about, Money::dollars(wages));
            sample.set(
                "facts.w2s.social_security_withheld",
                &about,
                Money::dollars(withheld),
            );
            sample.set("facts.w2s.statutory_employee", &about, false);
            sample.set("facts.w2s.states.complete", &about, true);
            sample.set("facts.w2s.coded.complete", &about, true);
        }
        for (row, state, wages) in [
            ("w1/s1", "MA", 600),
            ("w1/s2", "NY", 400),
            ("w2/s1", "MA", 500),
        ] {
            let about = format!("w2s.states/{row}");
            sample.items.push(subject(&about));
            let state = facts::UsState::from_value(Value::Code(state)).unwrap();
            sample.set("facts.w2s.states.state", &about, state);
            sample.set("facts.w2s.states.wages", &about, Money::dollars(wages));
        }
        for (row, code, amount) in [("w1/c1", "D", 40), ("w1/c2", "Q", 20), ("w3/c1", "Q", 5)] {
            let about = format!("w2s.coded/{row}");
            sample.items.push(subject(&about));
            let code = facts::W2Code::from_value(Value::Code(code)).unwrap();
            sample.set("facts.w2s.coded.code", &about, code);
            sample.set("facts.w2s.coded.amount", &about, Money::dollars(amount));
        }
        sample
    }

    fn set(&mut self, fact: &str, about: &str, value: impl FactValue) {
        let key = (fact.to_owned(), subject(about));
        self.facts.insert(key, value.into_value());
    }

    fn unset(&mut self, fact: &str, about: &str) {
        let known = self.facts.remove(&(fact.to_owned(), subject(about)));
        assert!(known.is_some(), "{fact} of {about} was never set");
    }

    fn get<F: Fact>(&self, about: &str) -> Result<F::Value, Vec<String>> {
        let fact = FactRef::new::<F>(subject(about)).unwrap();
        let value = self.value(&fact).map_err(|blocked| {
            let missing = blocked.missing_facts().iter().map(FactRef::key);
            let gaps = blocked.gaps().iter().map(|gap| gap.fact.key());
            missing
                .map(|key| key.to_string())
                .chain(gaps.map(|key| format!("can't do {key}")))
                .collect::<Vec<_>>()
        })?;
        Ok(F::Value::from_value(value).unwrap())
    }

    fn person_of(&self, item: &ItemRef) -> Eval<Subject> {
        let list = ListKey::declared("w2s");
        let w2 = Subject::Item(ItemRef::new(list, item.ids()[..1].to_vec()).unwrap());
        let owner = self.value(&FactRef::new::<facts::w2s::Owner>(w2).unwrap())?;
        Ok(Subject::Person(EntityId::from_value(owner).unwrap()))
    }
}

impl Source for Sample {
    fn value(&self, fact: &FactRef) -> Eval<Value> {
        let key = fact.key();
        if let Some(value) = self.facts.get(&(key.to_string(), fact.subject().clone())) {
            return Ok(value.clone());
        }
        let rule = us::RULES
            .iter()
            .chain(ma::RULES)
            .find(|rule| rule.fact == key && rule.years.contain(self.year));
        match rule {
            Some(rule) => (rule.run)(self, fact.subject()),
            None => Err(Blocked::missing(fact.clone())),
        }
    }

    fn above(&self, about: &Subject, scope: Scope) -> Eval<Subject> {
        match (about, scope) {
            (_, Scope::Household) => Ok(Subject::Household),
            (_, Scope::Return) => Ok(subject("r")),
            (Subject::Item(item), Scope::Person) => self.person_of(item),
            (Subject::Item(item), Scope::Item(list)) if item.list() != list => {
                Ok(Subject::Item(item.parent().unwrap()))
            }
            _ => Ok(about.clone()),
        }
    }

    fn below(&self, about: &Subject, scope: Scope) -> Found {
        let mut items = Vec::new();
        let mut blocked = None;
        let mut check = |complete: Eval<Value>| match complete {
            Ok(Value::Bool(true)) => {}
            Ok(_) => panic!("only ever set to true"),
            Err(more) => blocked = Some(rule::and(blocked.take(), more)),
        };
        if let Scope::Item(list) = scope {
            if !matches!(about, Subject::Item(_)) {
                check(
                    self.value(&FactRef::new::<facts::w2s::Complete>(Subject::Household).unwrap()),
                );
            }
            if let Some(outer) = list.parent() {
                let key =
                    FactKey::declared(String::leak(format!("facts.{}.complete", list.as_str())));
                let holders = match about {
                    Subject::Item(_) => vec![about.clone()],
                    _ => self.below(about, Scope::Item(outer)).items,
                };
                for holder in holders {
                    check(self.value(&FactRef::unchecked(key, holder)));
                }
            }
        }
        for item in self.items.iter().filter(|item| item.scope() == scope) {
            let inside = match (about, item) {
                (Subject::Item(about), Subject::Item(item)) => item.ids().starts_with(about.ids()),
                (Subject::Person(_), Subject::Item(item)) => {
                    self.person_of(item).as_ref() == Ok(about)
                }
                _ => true,
            };
            if inside {
                items.push(item.clone());
            }
        }
        Found {
            items,
            unfinished: blocked,
        }
    }
}

mod tests {
    use super::facts::w2s::{Coded, States, coded, states};
    use super::*;

    fn missing(facts: &[&str]) -> Vec<String> {
        facts.iter().map(|fact| (*fact).to_owned()).collect()
    }

    #[test]
    fn a_total_over_a_list() {
        let mut sample = Sample::new();
        assert_eq!(
            sample.get::<us::WagesFromW2s>("r"),
            Ok(Money::dollars(1_800))
        );

        // Cents are added first and the total rounded.
        sample.set("facts.w2s.wages", "w2s/w1", Money::cents(100_030));
        sample.set("facts.w2s.wages", "w2s/w2", Money::cents(50_030));
        assert_eq!(
            sample.get::<us::WagesFromW2s>("r"),
            Ok(Money::dollars(1_801))
        );

        sample.set("facts.w2s.statutory_employee", "w2s/w3", true);
        assert_eq!(
            sample.get::<us::WagesFromW2s>("r"),
            Ok(Money::dollars(1_501))
        );
    }

    #[test]
    fn a_list_reports_only_what_matters() {
        let mut sample = Sample::new();
        sample.set("facts.w2s.statutory_employee", "w2s/w1", true);
        sample.unset("facts.w2s.wages", "w2s/w1");
        // The first W-2 is left out, so its missing wages don't matter.
        assert_eq!(sample.get::<us::WagesFromW2s>("r"), Ok(Money::dollars(800)));

        // Until we know whether it counts, ask only that.
        sample.unset("facts.w2s.statutory_employee", "w2s/w1");
        let expected = missing(&["facts.w2s.statutory_employee"]);
        assert_eq!(sample.get::<us::WagesFromW2s>("r"), Err(expected));

        // Everything known to be missing is reported together.
        sample.set("facts.w2s.statutory_employee", "w2s/w1", false);
        sample.unset("facts.w2s.complete", "household");
        let expected = missing(&["facts.w2s.complete", "facts.w2s.wages"]);
        assert_eq!(sample.get::<us::WagesFromW2s>("r"), Err(expected));
    }

    #[test]
    fn rows_on_one_document() {
        let mut sample = Sample::new();
        let wages = |sample: &Sample, w2| sample.get::<ma::w2::Wages>(w2);
        assert_eq!(wages(&sample, "w2s/w1"), Ok(Money::dollars(600)));
        assert_eq!(wages(&sample, "w2s/w2"), Ok(Money::dollars(500)));
        assert_eq!(wages(&sample, "w2s/w3"), Ok(Money::ZERO));
        assert_eq!(
            sample.get::<ma::w2::Line>("w2s/w1"),
            Ok("11-1 600.00".to_owned())
        );

        sample.unset("facts.w2s.states.complete", "w2s/w1");
        assert_eq!(
            wages(&sample, "w2s/w1"),
            Err(missing(&["facts.w2s.states.complete"]))
        );
        assert_eq!(wages(&sample, "w2s/w2"), Ok(Money::dollars(500)));
    }

    #[test]
    fn a_code_counts_only_for_its_owner() {
        let sample = Sample::new();
        assert_eq!(
            sample.get::<us::person::CombatPay>("p1"),
            Ok(Money::dollars(20))
        );
        assert_eq!(
            sample.get::<us::person::CombatPay>("p2"),
            Ok(Money::dollars(5))
        );
    }

    #[test]
    fn groups_and_people() {
        let mut sample = Sample::new();
        // Two W-2s from one employer count together: 60 + 70.
        let most = |sample: &Sample, who| sample.get::<us::person::MostFromOneEmployer>(who);
        assert_eq!(most(&sample, "p1"), Ok(Money::dollars(130)));
        assert_eq!(most(&sample, "p2"), Ok(Money::dollars(90)));
        // 130 + 90, down to the hundred.
        assert_eq!(
            sample.get::<us::ExcessSocialSecurity>("r"),
            Ok(Money::dollars(200))
        );

        sample.unset("facts.w2s.employer_ein", "w2s/w1");
        sample.unset("facts.w2s.social_security_withheld", "w2s/w2");
        let expected = missing(&[
            "facts.w2s.employer_ein",
            "facts.w2s.social_security_withheld",
        ]);
        assert_eq!(most(&sample, "p1"), Err(expected));
    }

    #[test]
    fn a_law_that_changed() {
        let mut sample = Sample::new();
        let taxable = |sample: &Sample| sample.get::<us::TaxableIncome>("r");
        // The 2025 rule asks for one more fact, and both are reported together.
        let both = missing(&["facts.filing_status", "us.total_deductions"]);
        assert_eq!(taxable(&sample), Err(both));
        sample.set(
            "facts.filing_status",
            "r",
            facts::FilingStatus::MarriedJoint,
        );
        sample.set("us.total_deductions", "r", Money::dollars(800));
        assert_eq!(taxable(&sample), Ok(Money::dollars(800)));
        sample.set("facts.filing_status", "r", facts::FilingStatus::Single);
        assert_eq!(taxable(&sample), Ok(Money::dollars(900)));
        for year in [2023, 2024] {
            sample.year = year;
            assert_eq!(taxable(&sample), Ok(Money::dollars(1_000)));
        }
    }

    #[test]
    fn an_eligibility_test() {
        let mut sample = Sample::new();
        let qualifies = |sample: &Sample| sample.get::<us::dependent::Qualifies>("d1");
        let (first, second) = (
            "facts.dependent.lived_with_you",
            "facts.dependent.relationship",
        );
        assert_eq!(qualifies(&sample), Err(missing(&[first, second])));
        sample.set(second, "d1", true);
        assert_eq!(qualifies(&sample), Err(missing(&[first])));
        sample.set(first, "d1", true);
        assert_eq!(qualifies(&sample), Ok(true));
        // One failure settles it, whatever else is missing.
        sample.set(second, "d1", false);
        sample.unset(first, "d1");
        assert_eq!(qualifies(&sample), Ok(false));
    }

    #[test]
    fn something_unsupported() {
        let mut sample = Sample::new();
        let credit = |sample: &Sample| sample.get::<us::ForeignTaxCredit>("r");
        assert_eq!(credit(&sample), Err(missing(&["facts.paid_foreign_tax"])));
        sample.set("facts.paid_foreign_tax", "r", false);
        assert_eq!(credit(&sample), Ok(Money::ZERO));
        sample.set("facts.paid_foreign_tax", "r", true);
        assert_eq!(
            credit(&sample),
            Err(missing(&["can't do us.foreign_tax_credit"]))
        );
        let Basis::Unsupported {
            applies_if, effect, ..
        } = us::foreign_tax_credit.basis
        else {
            panic!("not declared as unsupported");
        };
        assert_eq!(applies_if.as_str(), "facts.paid_foreign_tax");
        assert_eq!(effect, Effect::MayOverpay);
    }

    /// Reads a list the way a rule about `about` would.
    fn read<T: Input>(sample: &Sample, about: &str) -> T {
        T::read(sample, &subject(about))
    }

    #[test]
    fn the_other_list_operations() {
        type W2s = List<facts::W2s, (facts::w2s::Wages, facts::w2s::StatutoryEmployee)>;
        use super::facts::w2s::{StatutoryEmployee, Wages};
        let mut sample = Sample::new();
        let list = |sample: &Sample| read::<W2s>(sample, "r");
        let big = |wages| wages >= Money::dollars(1_000);
        let positive = |wages| wages > Money::ZERO;

        assert_eq!(list(&sample).count(), Ok(3));
        assert_eq!(
            list(&sample).largest(Wages),
            Ok(Some(Money::dollars(1_000)))
        );
        assert_eq!(list(&sample).smallest(Wages), Ok(Some(Money::dollars(300))));
        assert_eq!(
            list(&sample).only(Wages, |_| false).largest(Wages),
            Ok(None)
        );
        assert_eq!(list(&sample).any(Wages, big), Ok(true));
        assert_eq!(list(&sample).all(Wages, big), Ok(false));
        assert_eq!(list(&sample).all(Wages, positive), Ok(true));
        assert_eq!(
            list(&sample).any(Wages, |wages| wages == Money::ZERO),
            Ok(false)
        );

        // One item settles `any` and `all`, but nothing else can be known.
        sample.unset("facts.w2s.complete", "household");
        assert_eq!(list(&sample).any(Wages, big), Ok(true));
        assert_eq!(list(&sample).all(Wages, big), Ok(false));
        assert!(list(&sample).all(Wages, positive).is_err());
        assert!(list(&sample).count().is_err());

        // An item that might not count can't settle anything.
        sample.set("facts.w2s.complete", "household", true);
        sample.unset("facts.w2s.statutory_employee", "w2s/w1");
        let counted = |sample: &Sample| list(sample).only(StatutoryEmployee, |yes| !yes);
        assert!(counted(&sample).any(Wages, big).is_err());
        assert!(counted(&sample).count().is_err());
    }

    #[test]
    fn nested_rows_from_further_up() {
        type Rows = List<States, (facts::w2s::EmployerEin, states::State, states::Wages)>;
        let mut sample = Sample::new();
        let rows = |sample: &Sample| {
            read::<Rows>(sample, "r").only(states::State, |state| state == facts::UsState::MA)
        };
        assert_eq!(rows(&sample).sum(states::Wages), Ok(Money::dollars(1_100)));
        // A row can use a box from the form it is on.
        let by_employer = rows(&sample).by(facts::w2s::EmployerEin).sum(states::Wages);
        let expected = BTreeMap::from([("11-1".to_owned(), Money::dollars(1_100))]);
        assert_eq!(by_employer, Ok(expected));
        // Any W-2 with unfinished rows blocks the total.
        sample.unset("facts.w2s.states.complete", "w2s/w3");
        assert!(rows(&sample).sum(states::Wages).is_err());
    }

    #[test]
    fn the_order_of_items_never_matters() {
        let sample = Sample::new();
        let mut reversed = Sample::new();
        reversed.items.reverse();
        assert_eq!(
            sample.get::<us::WagesFromW2s>("r"),
            reversed.get::<us::WagesFromW2s>("r")
        );
        type Codes = List<Coded, coded::Amount>;
        let amounts = |sample| read::<Codes>(sample, "r").sum(coded::Amount);
        assert_eq!(amounts(&sample), amounts(&reversed));
    }

    #[test]
    fn a_value_of_the_wrong_kind_stops_the_return() {
        let mut sample = Sample::new();
        sample.set("facts.w2s.wages", "w2s/w1", true);
        assert_eq!(
            sample.get::<us::WagesFromW2s>("r"),
            Err(missing(&["can't do facts.w2s.wages"]))
        );
    }

    #[test]
    fn what_the_macros_record() {
        let named = |name| us::RULES.iter().find(|rule| rule.name == name).unwrap();
        let rule = named("taxable_income_v2023");
        assert_eq!(rule.name, "taxable_income_v2023");
        assert_eq!(rule.fact.as_str(), "us.taxable_income");
        assert_eq!(rule.scope, Scope::Return);
        assert_eq!(rule.basis, Basis::Cite("Sample"));
        assert!(rule.years.contain(2023) && rule.years.contain(2024));
        assert!(!rule.years.contain(2022) && !rule.years.contain(2025));
        assert!(named("taxable_income_v2025").years.contain(2030));

        let w2s = Scope::Item(ListKey::declared("w2s"));
        let reads: Vec<_> = named("wages_from_w2s").inputs.concat();
        let read = |fact| Read {
            fact: FactKey::declared(fact),
            scope: w2s,
            each: Some(w2s),
        };
        let expected = [
            read("facts.w2s.wages"),
            read("facts.w2s.statutory_employee"),
        ];
        assert_eq!(reads, expected);

        let keys: Vec<_> = facts::w2s::FACTS
            .iter()
            .map(|fact| fact.key.as_str())
            .collect();
        assert_eq!(keys.len(), 16);
        assert_eq!(keys[0], "facts.w2s.complete");
        assert!(keys.contains(&"facts.w2s.states.withheld"));
        assert_eq!(facts::w2s::BELONGS_TO, Some(facts::w2s::Owner::KEY));
        assert_eq!(facts::w2s::Complete::SCOPE, Scope::Household);
        assert_eq!(facts::w2s::states::Complete::SCOPE, w2s);
        assert_eq!(us::person::FACTS.len(), 2);

        let wages = facts::w2s::Wages::INFO;
        assert_eq!(wages.about, "Wages, tips and other compensation.");
        assert_eq!(wages.paper[0].1, "1");
        assert!(wages.paper[0].0.contain(2023));
        let label = |year| {
            facts::w2s::other::PAPER
                .iter()
                .find(|(years, _)| years.contain(year))
        };
        assert_eq!(label(2025).map(|(_, label)| *label), Some("14"));
        assert_eq!(label(2026).map(|(_, label)| *label), Some("14a"));

        assert!(facts::FilingStatus::INFO.choice && !wages.choice);
        assert_eq!(
            facts::FilingStatus::MarriedJoint.into_value(),
            Value::Code("married_joint")
        );
        let Kind::Code(codes) = facts::W2Code::KIND else {
            panic!("not a set of codes");
        };
        let ii = codes.iter().find(|code| code.text == "II").unwrap();
        assert!(!ii.years.contain(2023) && ii.years.contain(2024));
    }

    #[test]
    fn blank_boxes() {
        assert_eq!(Money::BLANK, Some(Money::ZERO));
        assert_eq!(bool::BLANK, Some(false));
        // There is no sensible meaning for these.
        assert_eq!(String::BLANK, None);
        assert_eq!(facts::UsState::BLANK, None);
    }
}
