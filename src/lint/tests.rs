use super::*;
use crate::engine::samples::{MODULES, club, sale, town};
use crate::engine::{Fact, Years};

const CASE: &str = include_str!("../cases/bake_sale.json");

const ACCEPTED: &[Exception] = &[
    Exception {
        check: Check::EverythingIsUsed,
        about: "sale.person.joined",
        reason: "Shows a date",
    },
    Exception {
        check: Check::EverythingIsUsed,
        about: "sale.trays.other.label",
        reason: "Shows a label",
    },
    Exception {
        check: Check::EverythingIsUsed,
        about: "sale.trays.other.amount",
        reason: "Shows a label",
    },
    Exception {
        check: Check::EverythingIsUsed,
        about: "sale.trays.other.complete",
        reason: "Shows a label",
    },
    Exception {
        check: Check::EverythingIsUsed,
        about: "sale.trays.sales.tips",
        reason: "Copied from the card",
    },
];

/// Everything the bake sale needs to pass.
fn bake_sale(modules: &[Module]) -> Input<'_> {
    let mut expected: BTreeSet<_> = cases::expects(CASE).into_iter().collect();
    expected.insert((2024, "town.costs".into()));
    Input {
        modules,
        years: 2023..=2025,
        world: "sale",
        federal: "town",
        expected,
        outputs: BTreeSet::from([
            town::TownShare::KEY,
            town::FullHelpers::KEY,
            town::PostageRefund::KEY,
            town::IngredientsRefund::KEY,
            town::person::NutCharges::KEY,
            club::tray::Line::KEY,
        ]),
        exceptions: ACCEPTED,
    }
}

fn found(input: &Input) -> Vec<String> {
    check(input).iter().map(ToString::to_string).collect()
}

/// The problems once the bake sale's modules are changed.
fn changed(change: impl Fn(&mut [Module; 3])) -> Vec<String> {
    let mut modules = MODULES;
    change(&mut modules);
    found(&bake_sale(&modules))
}

fn assert_has(found: &[String], expected: &str) {
    assert!(
        found.iter().any(|line| line == expected),
        "{expected}: {found:#?}"
    );
}

/// Keeps a list for the rest of the test run.
fn keep<T>(list: Vec<T>) -> &'static [T] {
    Vec::leak(list)
}

/// The town's rules, with one changed or left out.
fn town_rules(change: impl Fn(&Rule) -> Option<Rule>) -> &'static [&'static [Rule]] {
    let rules = town::MODULE.rules.iter().copied().flatten();
    keep(vec![keep(rules.filter_map(change).collect())])
}

#[test]
fn good_rules_have_no_problems() {
    assert_eq!(found(&bake_sale(&MODULES)), [""; 0]);
}

#[test]
fn the_real_rules_only_lack_cases() {
    // The `lint` command reads the real cases, and this can't.
    let mut problems = run(&[]);
    problems.retain(|problem| problem.check != Check::EveryRuleHasACase);
    assert_eq!(problems, []);
}

#[test]
fn a_year_that_does_not_fit_together() {
    let found = changed(|modules| {
        modules[1].rules = town_rules(|rule| {
            let mut rule = *rule;
            if rule.name == "costs_v2023" {
                rule.years.last = None;
            }
            Some(rule)
        });
    });
    assert_eq!(
        found,
        [
            "YearFitsTogether: `2025` `costs_v2023` and `costs_v2025` both produce `town.costs` this year"
        ]
    );
}

#[test]
fn a_fact_without_a_rule() {
    let without = |name: &'static str| {
        changed(move |modules| {
            modules[1].rules = town_rules(|rule| (rule.name != name).then_some(*rule));
        })
    };
    assert_has(
        &without("town_share"),
        "EveryFactHasARule: `town.town_share` has no rule in any year",
    );

    let gap = changed(|modules| {
        modules[1].rules = town_rules(|rule| {
            let mut rule = *rule;
            if rule.name == "costs_v2023" {
                rule.years = Years {
                    first: 2023,
                    last: Some(2023),
                };
            }
            Some(rule)
        });
    });
    assert_has(&gap, "EveryFactHasARule: `town.costs` has no rule for 2024");

    let told = changed(|modules| {
        let mut rule = town::TOWN_SHARE;
        rule.fact = sale::SoldByPost::KEY;
        modules[0].rules = keep(vec![keep(vec![rule])]);
    });
    assert_has(
        &told,
        "EveryFactHasARule: `sale.sold_by_post` is something people tell us, so no rule should produce it",
    );
}

#[test]
fn a_rule_that_reads_the_wrong_namespace() {
    // The town's rules may not read the club's.
    let found = changed(|modules| {
        modules[1].rules = town_rules(|rule| {
            let mut rule = *rule;
            if rule.name == "nut_charges" {
                rule.inputs = club::MODULE.rules[0][1].inputs;
            }
            Some(rule)
        });
    });
    assert_has(
        &found,
        "AllowedNamespaces: `nut_charges` reads `club.tray.takings`, but `town` may not read `club`",
    );
}

#[test]
fn something_nobody_uses() {
    let mut input = bake_sale(&MODULES);
    input.outputs.remove(&town::TownShare::KEY);
    assert_eq!(
        found(&input),
        ["EverythingIsUsed: `town.town_share` isn't read by any rule or shown on any form"]
    );
    let mut input = bake_sale(&MODULES);
    input.exceptions = &ACCEPTED[1..];
    assert_eq!(
        found(&input),
        ["EverythingIsUsed: `sale.person.joined` isn't read by any rule or shown on any form"]
    );

    let number = changed(|modules| {
        modules[1].rules = town_rules(|rule| {
            let mut rule = *rule;
            if rule.name == "costs_v2025" {
                rule.params = town::COSTS_V2023.params;
            }
            Some(rule)
        });
    });
    assert_eq!(
        number,
        ["EverythingIsUsed: `town.power_fee` has a number for 2025 that no rule reads"]
    );
}

#[test]
fn a_fact_without_a_question() {
    let found = changed(|modules| {
        let facts = modules[0].facts.iter().map(|facts| {
            let facts = facts.iter().map(|fact| {
                let mut fact = *fact;
                match fact.key.as_str() {
                    "sale.sold_by_post" => fact.ask = None,
                    // Its box is only there for some of the years.
                    "sale.trays.takings" => {
                        fact.paper = &[(
                            Years {
                                first: 2024,
                                last: None,
                            },
                            "3",
                        )];
                    }
                    _ => {}
                }
                fact
            });
            keep(facts.collect())
        });
        modules[0].facts = keep(facts.collect());
    });
    let needs = "needs a question, as in `#[ask(\"...\")]`, or a box in every year";
    assert_eq!(
        found,
        [
            format!("EveryFactHasAQuestion: `sale.sold_by_post` {needs}"),
            format!("EveryFactHasAQuestion: `sale.trays.takings` {needs}"),
        ]
    );
}

#[test]
fn a_code_without_an_outcome() {
    assert_eq!(
        changed(|modules| modules[2].outcomes = &[]),
        ["EveryCodeHasAnOutcome: `sale.trays.sales.day` holds codes that need `outcomes!`"]
    );
    let wrong = changed(|modules| {
        let mut set = club::MODULE.outcomes[0];
        set.outcomes = &[("Sat", Outcome::Rule(town::TOWN_SHARE))];
        modules[2].outcomes = keep(vec![set]);
    });
    assert_eq!(
        wrong,
        ["EveryCodeHasAnOutcome: `town_share` should read the code `Sat`, but reads no such codes"]
    );
    let years = changed(|modules| {
        let rules = club::MODULE
            .rules
            .iter()
            .copied()
            .flatten()
            .map(|rule| Rule {
                years: Years {
                    first: 2025,
                    last: None,
                },
                ..*rule
            });
        modules[2].rules = keep(vec![keep(rules.collect())]);
    });
    assert_eq!(
        years,
        [
            "EveryCodeHasAnOutcome: `saturday_takings` should read the code `Sat`, but not for 2023",
            "EveryCodeHasAnOutcome: `saturday_takings` should read the code `Sat`, but not for 2024",
        ]
    );
}

#[test]
fn a_rule_without_a_case() {
    let mut input = bake_sale(&MODULES);
    // The other version of a rule doesn't count.
    input.expected.remove(&(2024, "town.costs".to_owned()));
    assert_eq!(
        found(&input),
        ["EveryRuleHasACase: `costs_v2023` has no finished test case that expects `town.costs`"]
    );
    // Neither does a pending case.
    let pending = CASE.replacen("\"year\"", "\"pending\": true, \"year\"", 1);
    assert!(cases::expects(&pending).is_empty());
    assert!(cases::expects("not a case").is_empty());
}

#[test]
fn an_exception_nobody_needs() {
    let mut input = bake_sale(&MODULES);
    input.outputs.insert(sale::person::Joined::KEY);
    assert_eq!(
        found(&input),
        ["ExceptionsAreNeeded: `sale.person.joined` has no problem with EverythingIsUsed any more"]
    );
}
