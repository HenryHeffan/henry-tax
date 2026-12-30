//! Tests of the checks that run when a year's rules are put together.

use super::*;

fn problems(year: u16, modules: &[Module]) -> Vec<String> {
    match Ruleset::new(year, modules, &[]) {
        Ok(_) => Vec::new(),
        Err(problems) => problems.iter().map(ToString::to_string).collect(),
    }
}

/// The sample modules and one more.
fn with(module: Module) -> Vec<Module> {
    MODULES.into_iter().chain([module]).collect()
}

mod broken {
    use crate::engine::{
        Eval, ExactAmount, In, List, Money, Param, Return, facts, list, params, read_all, rule,
    };

    facts! {
        broken, scope = Return {
            /// Needs `egg`.
            chicken: Money,
            /// Needs `chicken`.
            egg: Money,
            /// Only worked out in some years.
            old: Money,
            /// Reads `old`.
            reads_old: Money,
            /// Reads a yearly number.
            reads_number: Money,
            /// Reads a list with no owner.
            reads_ownerless: Money,
        }
    }

    list! {
        /// Things that belong to the whole household.
        sale.things {
            /// What it is worth.
            worth: Money,
        }
    }

    params! {
        broken, from = "src/engine/samples", years = 2025..=2025 {
            /// A number for 2025 only.
            power_fee: Money,
        }
    }

    #[rule(fact = Chicken, scope = Return, years = 2023.., cite = "Sample")]
    pub fn chicken(egg: In<Egg>) -> Eval<Money> {
        egg.get()
    }

    #[rule(fact = Egg, scope = Return, years = 2023.., cite = "Sample")]
    pub fn egg(chicken: In<Chicken>) -> Eval<Money> {
        chicken.get()
    }

    #[rule(fact = Old, scope = Return, years = 2023..=2024, cite = "Sample")]
    pub fn old(egg: In<Egg>) -> Eval<Money> {
        egg.get()
    }

    #[rule(fact = ReadsOld, scope = Return, years = 2023.., cite = "Sample")]
    pub fn reads_old(old: In<Old>) -> Eval<Money> {
        old.get()
    }

    #[rule(fact = ReadsNumber, scope = Return, years = 2023.., cite = "Sample")]
    pub fn reads_number(number: Param<PowerFee>, egg: In<Egg>) -> Eval<Money> {
        let (number, egg) = read_all!(number, egg)?;
        Ok(number + egg)
    }

    #[rule(fact = ReadsOwnerless, scope = Return, years = 2023.., cite = "Sample")]
    pub fn reads_ownerless(things: List<Things, things::Worth>) -> Eval<Money> {
        things.sum(things::Worth)
    }
}

const BROKEN: Module = Module {
    facts: &[broken::FACTS, broken::things::FACTS],
    lists: &[broken::things::LISTS],
    ..Module::EMPTY
};

#[test]
fn the_samples_fit_together_every_year() {
    for year in 2023..=2025 {
        assert_eq!(problems(year, &MODULES), Vec::<String>::new());
    }
}

#[test]
fn a_year_without_numbers_is_refused() {
    let problems = problems(2026, &MODULES);
    assert!(
        problems.contains(
            &"`town_share` reads `town.share_rates`, which has no number this year".to_owned()
        ),
        "{problems:?}"
    );
}

#[test]
fn facts_and_rules_that_clash() {
    let found = problems(
        2025,
        &with(Module {
            rules: &[],
            ..town::MODULE
        }),
    );
    assert!(
        found.contains(&"`town.town_share` is declared twice".to_owned()),
        "{found:?}"
    );

    let found = problems(
        2025,
        &with(Module {
            rules: &[&[town::TOWN_SHARE]],
            ..Module::EMPTY
        }),
    );
    assert_eq!(
        found,
        ["`town_share` and `town_share` both produce `town.town_share` this year"]
    );

    let found = problems(
        2025,
        &[
            Module {
                facts: &[],
                ..town::MODULE
            },
            sale::MODULE,
        ],
    );
    assert!(
        found.contains(&"`town_share` uses `town.town_share`, which isn't declared".to_owned()),
        "{found:?}"
    );
}

#[test]
fn rules_that_cannot_run() {
    let old = [Module {
        rules: &[&[broken::OLD, broken::READS_OLD]],
        ..BROKEN
    }];
    assert_eq!(problems(2024, &old), [""; 0]);
    assert_eq!(
        problems(2025, &old),
        ["`reads_old` reads `broken.old`, which no rule produces this year"]
    );

    let number = [Module {
        rules: &[&[broken::READS_NUMBER]],
        ..BROKEN
    }];
    assert_eq!(problems(2025, &number), [""; 0]);
    assert_eq!(
        problems(2024, &number),
        ["`reads_number` reads `broken.power_fee`, which has no number this year"]
    );
}

#[test]
fn lists_that_cannot_be_read() {
    let ownerless = Module {
        rules: &[&[broken::READS_OWNERLESS]],
        ..BROKEN
    };
    let found = problems(2025, &[ownerless]);
    assert_eq!(found.len(), 1);
    assert!(
        found[0].contains("doesn't say whose its items are"),
        "{found:?}"
    );

    let found = problems(
        2025,
        &[Module {
            lists: &[],
            ..ownerless
        }],
    );
    assert_eq!(found.len(), 1);
    assert!(found[0].contains("isn't declared"), "{found:?}");
}

#[test]
fn a_loop_is_refused() {
    let found = problems(
        2025,
        &[Module {
            rules: &[&[broken::CHICKEN, broken::EGG]],
            ..BROKEN
        }],
    );
    assert_eq!(
        found,
        ["these facts need each other: `broken.chicken` needs `broken.egg` needs `broken.chicken`"]
    );
}

mod circular {
    use crate::engine::samples::sale::trays::{self, sales};
    use crate::engine::{Eval, Household, List, Money, rule};

    // Whether the list is finished can't depend on what is in it.
    #[rule(fact = trays::Complete, scope = Household, years = 2023.., cite = "Sample")]
    pub fn finished(rows: List<trays::Sales, sales::Takings>) -> Eval<bool> {
        rows.any(sales::Takings, |takings| takings > Money::ZERO)
    }
}

#[test]
fn a_loop_through_a_list_is_refused() {
    let modules = [Module {
        rules: &[&[circular::FINISHED]],
        ..sale::MODULE
    }];
    assert_eq!(
        problems(2025, &modules),
        ["these facts need each other: `sale.trays.complete` needs `sale.trays.complete`"]
    );
}

#[test]
fn a_state_can_keep_an_older_rule() {
    let sample = Sample::complete();
    let older = [town::COSTS_V2023];
    let ruleset = Ruleset::new(2025, &MODULES, &older).unwrap();
    let evaluation = Evaluation::new(&ruleset, &sample.answers).unwrap();
    let costs = evaluation.get::<town::Costs>(subject("r")).unwrap();
    // The older rule, with this year's number, and without the extra 50.
    assert_eq!(costs, Ok(Money::dollars(1_200)));
}
