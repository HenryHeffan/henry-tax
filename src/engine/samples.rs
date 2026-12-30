//! Sample rules in the real syntax, for gate 0, and tests that run them.
//!
//! The rules are for an invented bake sale, so that nobody mistakes them for tax law. `sale` holds
//! what we are told, `town` the town's rules, and `club` the rules of a club that reads the town's
//! facts. The engine's own words stay: a return is a stall, a dependent is a helper, and a list
//! holds trays.

use std::collections::{BTreeMap, BTreeSet};

use super::*;

mod evaluation;
mod ruleset;

pub mod sale {
    use crate::engine::{
        Date, Dependent, EntityId, Fact, Household, ListInfo, Module, Money, Person, Return, Scope,
        choice, codes, facts, list,
    };

    facts! {
        sale, scope = Return {
            /// Whether this stall sold anything by post.
            #[ask("Did you sell anything by post?")]
            sold_by_post: bool,
        }
    }

    choice! {
        /// How big the stall is.
        #[ask("How big is your stall?")]
        sale.stall_size, scope = Return {
            Small, DoubleWidth, Medium, Large, Corner,
        }
    }

    codes! {
        /// The stickers a tray can have.
        Sticker { G, N, V, GF: 2024.., EF: 2026.. }
    }

    codes! {
        /// The days of the sale.
        Day { Fri, Sat, Sun }
    }

    list! {
        /// One tray, copied from its card.
        #[ask("Have you listed every tray?")]
        sale.trays, belongs_to = owner {
            /// Who baked it.
            #[paper("1")]
            owner: EntityId,
            /// What it tastes of.
            #[paper("2")]
            flavor: String,
            /// What it sold for.
            #[paper("3")]
            takings: Money,
            /// What the ingredients cost.
            #[paper("4")]
            ingredients: Money,
            /// Whether it was given away.
            #[paper("5")]
            given_away: bool,
            /// One extra charge, with its sticker.
            #[paper("6")]
            #[ask("Have you listed every sticker on this tray?")]
            extras: {
                /// The sticker, which says what the charge is for.
                #[ask("Which sticker is it?")]
            code: Sticker,
                /// The amount beside the sticker.
                #[ask("How much was charged for it?")]
                amount: Money,
            },
            /// Something the baker chose to add.
            #[paper(2023..=2025 => "7", 2026.. => "7a")]
            #[ask("Have you listed every note the baker added on this tray?")]
            other: {
                /// The label the baker wrote.
                #[ask("What did the baker write?")]
            label: String,
                /// The amount beside the label.
                #[ask("What amount is beside it?")]
                amount: Money,
            },
            /// One day's sales.
            #[paper("8 to 10")]
            #[ask("Have you listed every day of sales on this tray?")]
            sales: {
                /// The day.
                #[ask("Which day was it?")]
            day: Day,
                /// What was sold that day.
                #[ask("How much was sold that day?")]
                takings: Money,
                /// Tips left that day.
                #[ask("How much was left in tips that day?")]
            tips: Money,
            },
        }
    }

    facts! {
        sale.person, scope = Person {
            /// When they joined the bake sale.
            #[ask("When did you join the bake sale?")]
            joined: Date,
        }
    }

    facts! {
        sale.dependents, scope = Household {
            /// Whether every helper is listed.
            #[ask("Have you listed every helper?")]
            complete: bool,
        }
    }

    pub const MODULE: Module = Module {
        facts: &[
            FACTS,
            dependent::FACTS,
            dependents::FACTS,
            person::FACTS,
            trays::FACTS,
            &[StallSize::INFO],
        ],
        lists: &[
            trays::LISTS,
            &[ListInfo {
                scope: Scope::Dependent,
                complete: dependents::Complete::KEY,
                belongs_to: None,
                about: "Someone who helps at the sale.",
                paper: &[],
            }],
        ],
        ..Module::EMPTY
    };

    facts! {
        sale.dependent, scope = Dependent {
            /// Whether they wore an apron.
            #[ask("Did they wear an apron?")]
            wore_apron: bool,
            /// Whether they stayed all day.
            #[ask("Did they stay all day?")]
            stayed_all_day: bool,
        }
    }
}

pub mod town {
    use std::num::NonZeroU32;

    use super::sale::trays::extras::{Amount, Code};
    use super::sale::trays::{Flavor, GivenAway, Ingredients, Takings};
    use super::sale::{self, StallSize, Sticker, Trays};
    use crate::engine::{
        Brackets, Dependent, Eval, In, List, Module, Money, Param, Person, Return, RoundTo,
        Rounding, Rule, all_of, facts, outcomes, params, read_all, rule, unsupported,
    };

    facts! {
        town, scope = Return {
            /// Takings from every tray that was sold.
            takings_from_trays: Money,
            /// What the stall pays to take part.
            costs: Money,
            /// The town's share of the profit.
            town_share: Money,
            /// How many helpers count as full helpers.
            full_helpers: u32,
            /// Takings after costs.
            profit: Money,
            /// What the town pays back for postage.
            postage_refund: Money,
            /// What the town pays back for ingredients, for everyone on the stall.
            ingredients_refund: Money,
        }
    }

    facts! {
        town.person, scope = Person {
            /// What was charged extra for nuts.
            nut_charges: Money,
            /// The most spent on ingredients for any one flavor.
            most_on_one_flavor: Money,
        }
    }

    facts! {
        town.dependent, scope = Dependent {
            /// Whether they count as a full helper.
            qualifies: bool,
        }
    }

    params! {
        town, from = "src/engine/samples", years = 2023..=2025 {
            /// What a pitch costs.
            pitch_fee: Money by StallSize,
            /// The town's share of each slice of the profit.
            share_rates: Brackets by StallSize,
            /// A charge for electricity, which started in 2025.
            power_fee: Money in 2025..,
        }
    }

    // A yearly number that depends on the size of the stall.
    #[rule(fact = Costs, scope = Return, years = 2023..=2024, cite = "Sample")]
    pub fn costs_v2023(amount: Param<PitchFee>, size: In<StallSize>) -> Eval<Money> {
        let (amount, size) = read_all!(amount, size)?;
        Ok(amount(size))
    }

    // A rule that changed: 2025 adds a charge.
    #[rule(fact = Costs, scope = Return, years = 2025.., cite = "Sample")]
    fn costs_v2025(
        amount: Param<PitchFee>,
        extra: Param<PowerFee>,
        size: In<StallSize>,
    ) -> Eval<Money> {
        let (amount, extra, size) = read_all!(amount, extra, size)?;
        Ok(amount(size) + extra)
    }

    // Rates that apply to slices of an amount.
    #[rule(fact = TownShare, scope = Return, years = 2023.., cite = "Sample")]
    pub fn town_share(
        rates: Param<ShareRates>,
        size: In<StallSize>,
        profit: In<Profit>,
    ) -> Eval<Money> {
        let (rates, size, profit) = read_all!(rates, size, profit)?;
        let rates: Brackets = rates(size);
        Ok(rates.tax(profit).round(RoundTo::Dollar, Rounding::HalfUp))
    }

    // A total over a list.
    #[rule(
        fact = TakingsFromTrays,
        scope = Return,
        years = 2023..,
        cite = "Sample, with a longer citation",
    )]
    fn takings_from_trays(trays: List<Trays, (Takings, GivenAway)>) -> Eval<Money> {
        let total = trays.only(GivenAway, |yes| !yes).sum(Takings)?;
        Ok(total.round(RoundTo::Dollar, Rounding::HalfUp))
    }

    // A calculation.
    #[rule(fact = Profit, scope = Return, years = 2023.., cite = "Sample")]
    fn profit(takings: In<TakingsFromTrays>, costs: In<Costs>) -> Eval<Money> {
        let (takings, costs) = read_all!(takings, costs)?;
        Ok((takings - costs).max(Money::ZERO))
    }

    // One of the stickers.
    #[rule(
        fact = person::NutCharges,
        scope = Person,
        years = 2023..,
        cite = "Sample",
    )]
    fn nut_charges(extras: List<sale::trays::Extras, (Code, Amount)>) -> Eval<Money> {
        extras.only(Code, |code| code == Sticker::N).sum(Amount)
    }

    // Groups, because one baker can bring two trays of a flavor.
    #[rule(fact = person::MostOnOneFlavor, scope = Person, years = 2023.., cite = "Sample")]
    fn most_on_one_flavor(trays: List<Trays, (Flavor, Ingredients)>) -> Eval<Money> {
        let flavors = trays.by(Flavor).sum(Ingredients)?;
        Ok(flavors.into_values().max().unwrap_or(Money::ZERO))
    }

    // A stall that adds up a result for each person on it.
    #[rule(fact = IngredientsRefund, scope = Return, years = 2023.., cite = "Sample")]
    fn ingredients_refund(people: List<Person, person::MostOnOneFlavor>) -> Eval<Money> {
        const HUNDRED: RoundTo = RoundTo::Dollars(NonZeroU32::MIN.saturating_add(99));
        Ok(people
            .sum(person::MostOnOneFlavor)?
            .round(HUNDRED, Rounding::Down))
    }

    // An eligibility test.
    #[rule(fact = dependent::Qualifies, scope = Dependent, years = 2023.., cite = "Sample")]
    fn qualifies(
        wore_apron: In<sale::dependent::WoreApron>,
        stayed_all_day: In<sale::dependent::StayedAllDay>,
    ) -> Eval<bool> {
        all_of![wore_apron, stayed_all_day]
    }

    // A count of the helpers who pass.
    #[rule(fact = FullHelpers, scope = Return, years = 2023.., cite = "Sample")]
    fn full_helpers(all: List<Dependent, dependent::Qualifies>) -> Eval<u32> {
        let count = all.only(dependent::Qualifies, |yes| yes).count()?;
        Ok(u32::try_from(count).unwrap_or(u32::MAX))
    }

    unsupported! {
        fact = PostageRefund,
        years = 2023..,
        applies_if = sale::SoldByPost,
        otherwise = Money::ZERO,
        effect = MayOverpay,
        reason = "We can't work out postage yet.",
    }

    const RULES: &[Rule] = &[
        TAKINGS_FROM_TRAYS,
        COSTS_V2023,
        COSTS_V2025,
        PROFIT,
        TOWN_SHARE,
        FULL_HELPERS,
        NUT_CHARGES,
        MOST_ON_ONE_FLAVOR,
        INGREDIENTS_REFUND,
        QUALIFIES,
        POSTAGE_REFUND,
    ];

    outcomes! {
        sale::Sticker {
            G => "It only labels the tray.",
            N => NUT_CHARGES,
            V => "It only labels the tray.",
            GF => "It only labels the tray.",
            EF => "It only labels the tray.",
        }
    }

    pub const MODULE: Module = Module {
        facts: &[FACTS, person::FACTS, dependent::FACTS],
        rules: &[RULES],
        params: &[PARAMS],
        outcomes: &[STICKER_OUTCOMES],
        ..Module::EMPTY
    };
}

pub mod club {
    use super::sale::trays::Flavor;
    use super::sale::trays::sales;
    use super::sale::trays::sales::Takings;
    use super::sale::{self, Day, Trays, trays};
    use crate::engine::{Eval, In, List, Module, Money, Rule, facts, outcomes, read_all, rule};

    facts! {
        club.tray, scope = Trays {
            /// The Saturday takings from one tray.
            takings: Money,
            /// The flavor and Saturday takings, as one line of text.
            line: String,
        }
    }

    // The days on one tray.
    #[rule(fact = tray::Takings, scope = Trays, years = 2023.., cite = "Sample")]
    fn saturday_takings(rows: List<trays::Sales, (sales::Day, Takings)>) -> Eval<Money> {
        rows.only(sales::Day, |day| day == Day::Sat).sum(Takings)
    }

    // A result for each tray, which reads another.
    #[rule(fact = tray::Line, scope = Trays, years = 2023.., cite = "Sample")]
    fn line(flavor: In<Flavor>, takings: In<tray::Takings>) -> Eval<String> {
        let (flavor, takings) = read_all!(flavor, takings)?;
        Ok(format!("{flavor} {takings}"))
    }

    const RULES: &[Rule] = &[SATURDAY_TAKINGS, LINE];

    outcomes! {
        sale::Day {
            Fri => "The club only looks at Saturday.",
            Sat => SATURDAY_TAKINGS,
            Sun => "The club only looks at Saturday.",
        }
    }

    pub const MODULE: Module = Module {
        facts: &[tray::FACTS],
        rules: &[RULES],
        outcomes: &[DAY_OUTCOMES],
        ..Module::EMPTY
    };
}

pub const MODULES: [Module; 3] = [sale::MODULE, town::MODULE, club::MODULE];

/// An invented household for tests: two people on one stall, `r`, with one helper.
struct Sample {
    year: u16,
    answers: Answers,
}

fn id(text: &str) -> EntityId {
    EntityId::new(text).unwrap()
}

fn item(text: &str) -> ItemRef {
    let mut parts = text.split('/');
    let list = String::leak(parts.next().unwrap().to_owned());
    ItemRef::new(ListKey::declared(list), parts.map(id).collect()).unwrap()
}

/// `trays/t1` is a tray and `trays.sales/t1/s1` is a row on it. `p1` is a person, `d1` a dependent
/// (a helper) and `r` a return (a stall).
fn subject(text: &str) -> Subject {
    match text.chars().next().unwrap() {
        'h' => Subject::Household,
        'r' => Subject::Return(id(text)),
        'p' => Subject::Person(id(text)),
        'd' => Subject::Dependent(id(text)),
        _ => Subject::Item(item(text)),
    }
}

fn key(text: &str) -> FactKey {
    FactKey::declared(String::leak(text.to_owned()))
}

fn joint() -> TaxReturn {
    TaxReturn {
        id: id("r"),
        people: vec![id("p1"), id("p2")],
        dependents: vec![id("d1")],
    }
}

impl Sample {
    /// Two people. The first has two trays of one flavor, and the second has one.
    fn new() -> Self {
        Self::with_items(|_| {})
    }

    /// The same, with the items put in another order.
    fn with_items(arrange: impl Fn(&mut Vec<&str>)) -> Self {
        let mut sample = Self::empty();
        let mut items = vec![
            "trays/t1",
            "trays/t2",
            "trays/t3",
            "trays.sales/t1/s1",
            "trays.sales/t1/s2",
            "trays.sales/t2/s1",
            "trays.extras/t1/c1",
            "trays.extras/t1/c2",
            "trays.extras/t3/c1",
        ];
        arrange(&mut items);
        for about in items {
            sample.answers.add_item(item(about));
        }

        sample.set("sale.trays.complete", "household", true);
        for (about, owner, flavor, takings, spent) in [
            ("trays/t1", "p1", "lemon", 1_000, 60),
            ("trays/t2", "p1", "lemon", 500, 70),
            ("trays/t3", "p2", "plain", 300, 90),
        ] {
            sample.set("sale.trays.owner", about, id(owner));
            sample.set("sale.trays.flavor", about, flavor.to_owned());
            sample.set("sale.trays.takings", about, Money::dollars(takings));
            sample.set("sale.trays.ingredients", about, Money::dollars(spent));
            sample.set("sale.trays.given_away", about, false);
            sample.set("sale.trays.sales.complete", about, true);
            sample.set("sale.trays.extras.complete", about, true);
        }
        for (about, day, takings) in [
            ("trays.sales/t1/s1", sale::Day::Sat, 600),
            ("trays.sales/t1/s2", sale::Day::Sun, 400),
            ("trays.sales/t2/s1", sale::Day::Sat, 500),
        ] {
            sample.set("sale.trays.sales.day", about, day);
            sample.set("sale.trays.sales.takings", about, Money::dollars(takings));
        }
        for (about, code, amount) in [
            ("trays.extras/t1/c1", sale::Sticker::G, 40),
            ("trays.extras/t1/c2", sale::Sticker::N, 20),
            ("trays.extras/t3/c1", sale::Sticker::N, 5),
        ] {
            sample.set("sale.trays.extras.code", about, code);
            sample.set("sale.trays.extras.amount", about, Money::dollars(amount));
        }
        sample
    }

    /// The people and the return, with nothing answered.
    fn empty() -> Self {
        let mut answers = Answers::default();
        answers.add_person(id("p1"));
        answers.add_person(id("p2"));
        answers.add_dependent(id("d1"));
        answers.add_return(joint());
        Self {
            year: 2025,
            answers,
        }
    }

    /// Every fact that the sample rules read.
    fn complete() -> Self {
        let mut sample = Self::new();
        sample.set("sale.stall_size", "r", sale::StallSize::DoubleWidth);
        sample.set("sale.sold_by_post", "r", false);
        sample.set("sale.dependents.complete", "household", true);
        sample.set("sale.dependent.wore_apron", "d1", true);
        sample.set("sale.dependent.stayed_all_day", "d1", true);
        sample
    }

    fn set(&mut self, fact: &str, about: &str, value: impl FactValue) {
        self.answers
            .set_value(key(fact), subject(about), value.into_value());
    }

    fn unset(&mut self, fact: &str, about: &str) {
        let fact = FactRef::unchecked(key(fact), subject(about));
        assert!(self.answers.unset(&fact).is_some(), "{fact} was never set");
    }

    fn ruleset(&self) -> Ruleset {
        Ruleset::new(self.year, &MODULES, &[]).unwrap()
    }

    /// The value, or the names of what blocks it.
    fn get<F: Fact>(&self, about: &str) -> Result<F::Value, Vec<String>> {
        let ruleset = self.ruleset();
        let evaluation = Evaluation::new(&ruleset, &self.answers).unwrap();
        evaluation
            .get::<F>(subject(about))
            .unwrap()
            .map_err(|blocked| {
                let missing = blocked
                    .missing_facts()
                    .iter()
                    .map(|fact| fact.key().to_string());
                let gaps = blocked.gaps().iter();
                missing
                    .chain(gaps.map(|gap| format!("can't do {}", gap.fact.key())))
                    .collect()
            })
    }
}

/// Reads an input as a rule about `about` would.
fn read<T: Input, R>(sample: &Sample, about: &str, then: impl Fn(T) -> R) -> R {
    let ruleset = sample.ruleset();
    let evaluation = Evaluation::new(&ruleset, &sample.answers).unwrap();
    then(T::read(&evaluation, &subject(about)))
}

mod tests {
    use super::sale::trays::{Extras, Sales, extras, sales};
    use super::*;

    fn missing(facts: &[&str]) -> Vec<String> {
        facts.iter().map(|fact| (*fact).to_owned()).collect()
    }

    #[test]
    fn a_total_over_a_list() {
        let mut sample = Sample::new();
        assert_eq!(
            sample.get::<town::TakingsFromTrays>("r"),
            Ok(Money::dollars(1_800))
        );

        // Cents are added first and the total rounded.
        sample.set("sale.trays.takings", "trays/t1", Money::cents(100_030));
        sample.set("sale.trays.takings", "trays/t2", Money::cents(50_030));
        assert_eq!(
            sample.get::<town::TakingsFromTrays>("r"),
            Ok(Money::dollars(1_801))
        );

        sample.set("sale.trays.given_away", "trays/t3", true);
        assert_eq!(
            sample.get::<town::TakingsFromTrays>("r"),
            Ok(Money::dollars(1_501))
        );
    }

    #[test]
    fn a_list_reports_only_what_matters() {
        let mut sample = Sample::new();
        sample.set("sale.trays.given_away", "trays/t1", true);
        sample.unset("sale.trays.takings", "trays/t1");
        // The first tray is left out, so its missing takings don't matter.
        assert_eq!(
            sample.get::<town::TakingsFromTrays>("r"),
            Ok(Money::dollars(800))
        );

        // Until we know whether it counts, ask only that.
        sample.unset("sale.trays.given_away", "trays/t1");
        let expected = missing(&["sale.trays.given_away"]);
        assert_eq!(sample.get::<town::TakingsFromTrays>("r"), Err(expected));

        // Everything known to be missing is reported together.
        sample.set("sale.trays.given_away", "trays/t1", false);
        sample.unset("sale.trays.complete", "household");
        let expected = missing(&["sale.trays.complete", "sale.trays.takings"]);
        assert_eq!(sample.get::<town::TakingsFromTrays>("r"), Err(expected));
    }

    #[test]
    fn rows_on_one_tray() {
        let mut sample = Sample::new();
        let takings = |sample: &Sample, tray| sample.get::<club::tray::Takings>(tray);
        assert_eq!(takings(&sample, "trays/t1"), Ok(Money::dollars(600)));
        assert_eq!(takings(&sample, "trays/t2"), Ok(Money::dollars(500)));
        assert_eq!(takings(&sample, "trays/t3"), Ok(Money::ZERO));
        assert_eq!(
            sample.get::<club::tray::Line>("trays/t1"),
            Ok("lemon 600.00".to_owned())
        );

        sample.unset("sale.trays.sales.complete", "trays/t1");
        assert_eq!(
            takings(&sample, "trays/t1"),
            Err(missing(&["sale.trays.sales.complete"]))
        );
        assert_eq!(takings(&sample, "trays/t2"), Ok(Money::dollars(500)));
    }

    #[test]
    fn a_code_counts_only_for_its_owner() {
        let sample = Sample::new();
        assert_eq!(
            sample.get::<town::person::NutCharges>("p1"),
            Ok(Money::dollars(20))
        );
        assert_eq!(
            sample.get::<town::person::NutCharges>("p2"),
            Ok(Money::dollars(5))
        );
    }

    #[test]
    fn groups_and_people() {
        let mut sample = Sample::new();
        // Two trays of one flavor count together: 60 + 70.
        let most = |sample: &Sample, who| sample.get::<town::person::MostOnOneFlavor>(who);
        assert_eq!(most(&sample, "p1"), Ok(Money::dollars(130)));
        assert_eq!(most(&sample, "p2"), Ok(Money::dollars(90)));
        // 130 + 90, down to the hundred.
        assert_eq!(
            sample.get::<town::IngredientsRefund>("r"),
            Ok(Money::dollars(200))
        );

        sample.unset("sale.trays.flavor", "trays/t1");
        sample.unset("sale.trays.ingredients", "trays/t2");
        let expected = missing(&["sale.trays.flavor", "sale.trays.ingredients"]);
        assert_eq!(most(&sample, "p1"), Err(expected));
    }

    #[test]
    fn yearly_numbers_and_a_rule_that_changed() {
        let mut sample = Sample::new();
        let costs = |sample: &Sample| sample.get::<town::Costs>("r");
        assert_eq!(costs(&sample), Err(missing(&["sale.stall_size"])));
        sample.set("sale.stall_size", "r", sale::StallSize::DoubleWidth);
        // Takings are 1,800 every year. The rates are 10%, then 20% over 500.
        for (year, cost, profit, town_share) in [
            (2023, 1_000, 800, 110),
            (2024, 1_100, 700, 90),
            (2025, 1_200 + 50, 550, 60),
        ] {
            sample.year = year;
            assert_eq!(costs(&sample), Ok(Money::dollars(cost)));
            assert_eq!(sample.get::<town::Profit>("r"), Ok(Money::dollars(profit)));
            assert_eq!(
                sample.get::<town::TownShare>("r"),
                Ok(Money::dollars(town_share))
            );
        }
    }

    #[test]
    fn every_sample_rule_runs_for_all_three_years() {
        let mut sample = Sample::complete();
        for year in [2023, 2024, 2025] {
            sample.year = year;
            let ruleset = sample.ruleset();
            let evaluation = Evaluation::new(&ruleset, &sample.answers).unwrap();
            let rules = town::MODULE.rules.iter().chain(club::MODULE.rules);
            let rules = rules.copied().flatten();
            let rules: Vec<_> = rules.filter(|rule| rule.years.contain(year)).collect();
            assert_eq!(rules.len(), 12);
            for rule in rules {
                let about = match rule.scope {
                    Scope::Return => "r",
                    Scope::Person => "p1",
                    Scope::Dependent => "d1",
                    _ => "trays/t1",
                };
                let fact = FactRef::unchecked(rule.fact, subject(about));
                assert!(evaluation.value(&fact).is_ok(), "{fact} in {year}");
                assert!(matches!(evaluation.explain(&fact)[0].by, By::Rule(_)));
            }
        }
    }

    #[test]
    fn an_eligibility_test() {
        let mut sample = Sample::new();
        let qualifies = |sample: &Sample| sample.get::<town::dependent::Qualifies>("d1");
        let (first, second) = ("sale.dependent.stayed_all_day", "sale.dependent.wore_apron");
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
        let refund = |sample: &Sample| sample.get::<town::PostageRefund>("r");
        assert_eq!(refund(&sample), Err(missing(&["sale.sold_by_post"])));
        sample.set("sale.sold_by_post", "r", false);
        assert_eq!(refund(&sample), Ok(Money::ZERO));
        sample.set("sale.sold_by_post", "r", true);
        assert_eq!(
            refund(&sample),
            Err(missing(&["can't do town.postage_refund"]))
        );
        let Basis::Unsupported {
            applies_if, effect, ..
        } = town::POSTAGE_REFUND.basis
        else {
            panic!("not declared as unsupported");
        };
        assert_eq!(applies_if.as_str(), "sale.sold_by_post");
        assert_eq!(effect, Effect::MayOverpay);
    }

    #[test]
    fn the_other_list_operations() {
        type Trays = List<sale::Trays, (sale::trays::Takings, sale::trays::GivenAway)>;
        use super::sale::trays::{GivenAway, Takings};
        let mut sample = Sample::new();
        let list = |sample: &Sample| read::<Trays, _>(sample, "r", |list| list);
        let big = |takings| takings >= Money::dollars(1_000);
        let positive = |takings| takings > Money::ZERO;

        assert_eq!(list(&sample).count(), Ok(3));
        assert_eq!(
            list(&sample).largest(Takings),
            Ok(Some(Money::dollars(1_000)))
        );
        assert_eq!(
            list(&sample).smallest(Takings),
            Ok(Some(Money::dollars(300)))
        );
        assert_eq!(
            list(&sample).only(Takings, |_| false).largest(Takings),
            Ok(None)
        );
        assert_eq!(list(&sample).any(Takings, big), Ok(true));
        assert_eq!(list(&sample).all(Takings, big), Ok(false));
        assert_eq!(list(&sample).all(Takings, positive), Ok(true));
        assert_eq!(
            list(&sample).any(Takings, |takings| takings == Money::ZERO),
            Ok(false)
        );

        // One item settles `any` and `all`, but nothing else can be known.
        sample.unset("sale.trays.complete", "household");
        assert_eq!(list(&sample).any(Takings, big), Ok(true));
        assert_eq!(list(&sample).all(Takings, big), Ok(false));
        assert!(list(&sample).all(Takings, positive).is_err());
        assert!(list(&sample).count().is_err());

        // An item that might not count can't settle anything.
        sample.set("sale.trays.complete", "household", true);
        sample.unset("sale.trays.given_away", "trays/t1");
        let counted = |sample: &Sample| list(sample).only(GivenAway, |yes| !yes);
        assert!(counted(&sample).any(Takings, big).is_err());
        assert!(counted(&sample).count().is_err());
    }

    #[test]
    fn nested_rows_from_further_up() {
        type Rows = List<Sales, (sale::trays::Flavor, sales::Day, sales::Takings)>;
        let mut sample = Sample::new();
        let rows = |sample: &Sample| {
            read::<Rows, _>(sample, "r", |list| list).only(sales::Day, |day| day == sale::Day::Sat)
        };
        assert_eq!(rows(&sample).sum(sales::Takings), Ok(Money::dollars(1_100)));
        // A row can use a fact from the tray it is on.
        let by_flavor = rows(&sample).by(sale::trays::Flavor).sum(sales::Takings);
        let expected = BTreeMap::from([("lemon".to_owned(), Money::dollars(1_100))]);
        assert_eq!(by_flavor, Ok(expected));
        // More trays could mean more rows, but not on a tray we have.
        sample.unset("sale.trays.complete", "household");
        let blocked = rows(&sample).sum(sales::Takings).unwrap_err();
        let expected = FactRef::unchecked(key("sale.trays.complete"), Subject::Household);
        assert_eq!(blocked.missing_facts(), &BTreeSet::from([expected]));
        let saturday = sample.get::<club::tray::Takings>("trays/t1");
        assert_eq!(saturday, Ok(Money::dollars(600)));
        sample.set("sale.trays.complete", "household", true);
        // Any tray with unfinished rows blocks the total.
        sample.unset("sale.trays.sales.complete", "trays/t3");
        assert!(rows(&sample).sum(sales::Takings).is_err());
    }

    #[test]
    fn the_order_of_items_never_matters() {
        let sample = Sample::new();
        let reversed = Sample::with_items(|items| items.reverse());
        assert_eq!(
            sample.get::<town::TakingsFromTrays>("r"),
            reversed.get::<town::TakingsFromTrays>("r")
        );
        type Codes = List<Extras, extras::Amount>;
        let amounts = |sample| read::<Codes, _>(sample, "r", |list| list).sum(extras::Amount);
        assert_eq!(amounts(&sample), amounts(&reversed));
    }

    #[test]
    fn what_the_macros_record() {
        let named = |name| {
            town::MODULE
                .rules
                .iter()
                .copied()
                .flatten()
                .find(|rule| rule.name == name)
                .unwrap()
        };
        let rule = named("costs_v2023");
        assert_eq!(rule.name, "costs_v2023");
        assert_eq!(rule.fact.as_str(), "town.costs");
        let numbers = rule.params.concat();
        assert_eq!(numbers.len(), 1);
        assert_eq!(numbers[0].key.as_str(), "town.pitch_fee");
        assert_eq!(numbers[0].source(2024), Some("Invented"));
        assert_eq!(numbers[0].source(2026), None);
        assert_eq!(town::PARAMS.len(), 3);
        assert_eq!(rule.scope, Scope::Return);
        assert_eq!(rule.basis, Basis::Cite("Sample"));
        assert!(rule.years.contain(2023) && rule.years.contain(2024));
        assert!(!rule.years.contain(2022) && !rule.years.contain(2025));
        assert!(named("costs_v2025").years.contain(2030));

        let trays = Scope::Item(ListKey::declared("trays"));
        let reads: Vec<_> = named("takings_from_trays").inputs.concat();
        let read = |fact| Read {
            fact: FactKey::declared(fact),
            scope: trays,
            each: Some(trays),
        };
        let expected = [read("sale.trays.takings"), read("sale.trays.given_away")];
        assert_eq!(reads, expected);

        let keys: Vec<_> = sale::trays::FACTS
            .iter()
            .map(|fact| fact.key.as_str())
            .collect();
        assert_eq!(keys.len(), 16);
        assert_eq!(keys[0], "sale.trays.complete");
        assert!(keys.contains(&"sale.trays.sales.tips"));
        assert_eq!(sale::trays::BELONGS_TO, Some(sale::trays::Owner::KEY));
        assert_eq!(sale::trays::Complete::SCOPE, Scope::Household);
        assert_eq!(sale::trays::sales::Complete::SCOPE, trays);
        assert_eq!(town::person::FACTS.len(), 2);

        let takings = sale::trays::Takings::INFO;
        assert_eq!(takings.about, "What it sold for.");
        assert_eq!(takings.paper[0].1, "3");
        assert!(takings.paper[0].0.contain(2023));
        let label = |year| {
            sale::trays::other::PAPER
                .iter()
                .find(|(years, _)| years.contain(year))
        };
        assert_eq!(label(2025).map(|(_, label)| *label), Some("7"));
        assert_eq!(label(2026).map(|(_, label)| *label), Some("7a"));

        assert!(sale::StallSize::INFO.choice && !takings.choice);
        assert_eq!(
            sale::StallSize::DoubleWidth.into_value(),
            Value::Code("double_width")
        );
        let Kind::Code(codes) = sale::Sticker::KIND else {
            panic!("not a set of codes");
        };
        let gluten_free = codes.iter().find(|code| code.text == "GF").unwrap();
        assert!(!gluten_free.years.contain(2023) && gluten_free.years.contain(2024));
    }

    #[test]
    fn blank_boxes() {
        assert_eq!(Money::BLANK, Some(Money::ZERO));
        assert_eq!(bool::BLANK, Some(false));
        // There is no sensible meaning for these.
        assert_eq!(String::BLANK, None);
        assert_eq!(sale::Day::BLANK, None);
    }
}
