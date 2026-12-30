//! Tests of the evaluator: what is still needed, how a result was reached, and what is refused.

use proptest::prelude::*;

use super::*;

fn fact(name: &str, about: &str) -> FactRef {
    FactRef::unchecked(key(name), subject(about))
}

fn names(facts: &BTreeSet<FactRef>) -> Vec<String> {
    facts.iter().map(ToString::to_string).collect()
}

enum Ask {
    NeededNow,
    PossiblyNeeded,
    NotNeeded,
}

/// Asks one of the interview's questions about one goal.
fn ask(sample: &Sample, goal: &FactRef, question: Ask) -> Vec<String> {
    let ruleset = sample.ruleset();
    let evaluation = Evaluation::new(&ruleset, &sample.answers).unwrap();
    let goals = std::slice::from_ref(goal);
    names(&match question {
        Ask::NeededNow => evaluation.needed_now(goals),
        Ask::PossiblyNeeded => evaluation.possibly_needed(goals),
        Ask::NotNeeded => evaluation.not_needed(goals),
    })
}

#[test]
fn an_empty_household_leads_to_the_first_questions() {
    let mut sample = Sample::empty();
    let share = fact("town.town_share", "r");
    let first = [
        "sale.stall_size of return/r",
        "sale.trays.complete of household",
    ];
    assert_eq!(ask(&sample, &share, Ask::NeededNow), first);
    assert_eq!(ask(&sample, &share, Ask::PossiblyNeeded), first);

    // "No, there are more" leaves the question open.
    sample.set("sale.trays.complete", "household", false);
    assert_eq!(ask(&sample, &share, Ask::NeededNow), first);
}

#[test]
fn what_is_needed_shrinks_as_answers_arrive() {
    let mut sample = Sample::complete();
    let goal = fact("town.dependent.qualifies", "d1");
    let none: [&str; 0] = [];
    assert_eq!(ask(&sample, &goal, Ask::NeededNow), none);
    assert_eq!(ask(&sample, &goal, Ask::PossiblyNeeded), none);

    let wore_apron = "sale.dependent.wore_apron";
    let stayed = "sale.dependent.stayed_all_day of dependent/d1";
    sample.unset(wore_apron, "d1");
    sample.unset("sale.dependent.stayed_all_day", "d1");
    let both = [stayed, "sale.dependent.wore_apron of dependent/d1"];
    assert_eq!(ask(&sample, &goal, Ask::NeededNow), both);
    assert_eq!(ask(&sample, &goal, Ask::NotNeeded), none);

    // One failed test settles it, so the other no longer matters.
    sample.set(wore_apron, "d1", false);
    assert_eq!(ask(&sample, &goal, Ask::NeededNow), none);
    assert_eq!(ask(&sample, &goal, Ask::PossiblyNeeded), none);
    assert_eq!(ask(&sample, &goal, Ask::NotNeeded), [stayed]);
}

#[test]
fn a_fact_that_only_might_matter() {
    let mut sample = Sample::complete();
    sample.unset("sale.trays.given_away", "trays/t1");
    sample.unset("sale.trays.takings", "trays/t1");
    let goal = fact("town.takings_from_trays", "r");
    let given_away = "sale.trays.given_away of trays/t1";
    let takings = "sale.trays.takings of trays/t1";
    // The takings don't matter if it was given away.
    assert_eq!(ask(&sample, &goal, Ask::NeededNow), [given_away]);
    assert_eq!(
        ask(&sample, &goal, Ask::PossiblyNeeded),
        [given_away, takings]
    );
}

#[test]
fn a_tray_nobody_has_claimed_blocks_every_return_it_could_be_on() {
    let mut sample = Sample::complete();
    sample.unset("sale.trays.owner", "trays/t3");
    let owner = ["sale.trays.owner of trays/t3"];
    let takings = fact("town.takings_from_trays", "r");
    assert_eq!(ask(&sample, &takings, Ask::NeededNow), owner);

    // This tray has no rows, and we don't know that there are none. It may be on this return.
    sample.unset("sale.trays.sales.complete", "trays/t3");
    type Rows = List<sale::trays::Sales, sale::trays::sales::Takings>;
    let ruleset = sample.ruleset();
    let evaluation = Evaluation::new(&ruleset, &sample.answers).unwrap();
    let rows = Rows::read(&evaluation, &subject("r"));
    let blocked = rows.sum(sale::trays::sales::Takings).unwrap_err();
    assert_eq!(names(blocked.missing_facts()), owner);
}

#[test]
fn separate_returns_see_only_their_own_trays() {
    let mut sample = Sample::empty();
    sample.answers = Answers::default();
    for (person, tax_return, tray, takings) in
        [("p1", "r1", "trays/t1", 100), ("p2", "r2", "trays/t2", 7)]
    {
        sample.answers.add_person(id(person));
        sample.answers.add_return(TaxReturn {
            id: id(tax_return),
            people: vec![id(person)],
            dependents: Vec::new(),
        });
        sample.answers.add_item(item(tray));
        sample.set("sale.trays.owner", tray, id(person));
        sample.set("sale.trays.takings", tray, Money::dollars(takings));
        sample.set("sale.trays.given_away", tray, false);
    }
    sample.set("sale.trays.complete", "household", true);
    assert_eq!(
        sample.get::<town::TakingsFromTrays>("r1"),
        Ok(Money::dollars(100))
    );
    assert_eq!(
        sample.get::<town::TakingsFromTrays>("r2"),
        Ok(Money::dollars(7))
    );
}

#[test]
fn an_explanation_lists_every_step_once() {
    let sample = Sample::complete();
    let ruleset = sample.ruleset();
    let evaluation = Evaluation::new(&ruleset, &sample.answers).unwrap();
    let steps = evaluation.explain(&fact("town.town_share", "r"));

    let By::Rule(rule) = steps[0].by else {
        panic!("the share is worked out by a rule");
    };
    assert_eq!(rule.name, "town_share");
    assert_eq!(rule.basis, Basis::Cite("Sample"));
    assert_eq!(steps[0].result, Ok(Value::Money(Money::dollars(60))));
    let reads: Vec<_> = steps[0].reads.iter().map(ToString::to_string).collect();
    assert_eq!(
        reads,
        ["sale.stall_size of return/r", "town.profit of return/r"]
    );

    let explained: Vec<_> = steps.iter().map(|step| step.fact.clone()).collect();
    let once: BTreeSet<_> = explained.iter().cloned().collect();
    assert_eq!(explained.len(), once.len());
    // Whose a tray is, and whether the list is finished, are part of the reason.
    assert!(once.contains(&fact("sale.trays.owner", "trays/t3")));
    assert!(once.contains(&fact("sale.trays.complete", "household")));
    // Nothing unrelated is.
    assert!(!once.contains(&fact("sale.dependent.wore_apron", "d1")));
}

#[test]
fn a_result_worked_out_elsewhere_replaces_the_rule() {
    let mut sample = Sample::empty();
    sample.set("sale.stall_size", "r", sale::StallSize::DoubleWidth);
    sample.set("town.profit", "r", Money::dollars(600));
    assert_eq!(sample.get::<town::TownShare>("r"), Ok(Money::dollars(70)));

    let ruleset = sample.ruleset();
    let evaluation = Evaluation::new(&ruleset, &sample.answers).unwrap();
    let step = evaluation.explain(&fact("town.profit", "r")).remove(0);
    assert!(matches!(step.by, By::Answer));
}

#[test]
fn nobody_is_asked_for_something_they_cannot_answer() {
    let sample = Sample::complete();
    let gap = |year: u16, rules: &'static [&'static [Rule]], goal: FactRef| {
        let mut modules = MODULES;
        modules[1].rules = rules;
        let ruleset = Ruleset::new(year, &modules, &[]).unwrap();
        let evaluation = Evaluation::new(&ruleset, &sample.answers).unwrap();
        let goals = std::slice::from_ref(&goal);
        assert!(evaluation.needed_now(goals).is_empty());
        assert!(evaluation.possibly_needed(goals).is_empty());
        assert!(matches!(evaluation.explain(&goal)[0].by, By::Nothing));
        let blocked = evaluation.value(&goal).unwrap_err();
        blocked
            .gaps()
            .iter()
            .map(|gap| gap.reason)
            .collect::<Vec<_>>()
    };
    let all = town::MODULE.rules;
    assert_eq!(
        gap(2025, all, fact("town.typo", "r")),
        ["there is no such fact"]
    );
    assert_eq!(
        gap(2025, all, fact("town.town_share", "p1")),
        ["that fact isn't about this"]
    );
    let old: &[&[Rule]] = const { &[&[town::COSTS_V2023]] };
    assert_eq!(
        gap(2025, old, fact("town.costs", "r")),
        ["no rule works this out for this year"]
    );
}

#[test]
fn everything_on_a_return_can_read_its_facts() {
    let mut sample = Sample::complete();
    let size = |sample: &Sample, about| read(sample, about, In::<sale::StallSize>::get);
    for about in ["r", "p1", "p2", "d1", "trays/t1", "trays.sales/t1/s1"] {
        assert_eq!(
            size(&sample, about),
            Ok(sale::StallSize::DoubleWidth),
            "{about}"
        );
    }
    // A row can also read its tray, its baker and the household.
    let row = "trays.sales/t1/s1";
    let flavor = read(&sample, row, In::<sale::trays::Flavor>::get);
    assert_eq!(flavor, Ok("lemon".to_owned()));
    let nuts = read(&sample, row, In::<town::person::NutCharges>::get);
    assert_eq!(nuts, Ok(Money::dollars(20)));
    let helpers = read(&sample, row, In::<sale::dependents::Complete>::get);
    assert_eq!(helpers, Ok(true));

    // Someone who isn't on a return has none to read, and nobody can answer that.
    sample.answers.add_person(id("p3"));
    let blocked = size(&sample, "p3").unwrap_err();
    assert!(blocked.missing_facts().is_empty());
    let reasons: Vec<_> = blocked.gaps().iter().map(|gap| gap.reason).collect();
    assert_eq!(reasons, ["this belongs to someone who isn't on a return"]);
}

#[test]
fn results_cover_every_rule_and_everything_it_is_about() {
    let sample = Sample::complete();
    let ruleset = sample.ruleset();
    let evaluation = Evaluation::new(&ruleset, &sample.answers).unwrap();
    let results = evaluation.results();
    let about = |name: &str| {
        let facts = results.keys().filter(|fact| fact.key().as_str() == name);
        facts
            .map(|fact| fact.subject().to_string())
            .collect::<Vec<_>>()
    };
    assert_eq!(about("town.town_share"), ["return/r"]);
    assert_eq!(about("town.person.nut_charges"), ["person/p1", "person/p2"]);
    assert_eq!(about("town.dependent.qualifies"), ["dependent/d1"]);
    assert_eq!(
        about("club.tray.line"),
        ["trays/t1", "trays/t2", "trays/t3"]
    );
    assert!(about("sale.stall_size").is_empty());
    assert!(results.values().all(Result::is_ok));
}

#[test]
fn things_are_written_and_read_the_same_way() {
    let ruleset = Sample::empty().ruleset();
    for text in [
        "household",
        "return/r",
        "person/p1",
        "dependent/d1",
        "trays/t1",
        "trays.sales/t1/s1",
    ] {
        assert_eq!(ruleset.subject(text).unwrap().to_string(), text);
    }
    for text in [
        "",
        "person",
        "person/",
        "person/a/b",
        "trays/t1/s1",
        "trays.sales/t1",
        "typo/a",
        "household/a",
    ] {
        assert_eq!(ruleset.subject(text), None, "{text}");
    }
}

#[test]
fn a_household_sees_everyone_and_a_return_only_its_own() {
    type People = List<Person, town::person::NutCharges>;
    type Helpers = List<Dependent, sale::dependent::WoreApron>;
    let mut sample = Sample::complete();
    sample.answers.add_person(id("p3"));
    sample.answers.add_dependent(id("d2"));
    let people = |about| read::<People, _>(&sample, about, |all| all.count());
    let helpers = |about| read::<Helpers, _>(&sample, about, |all| all.count());
    assert_eq!((people("household"), helpers("household")), (Ok(3), Ok(2)));
    assert_eq!((people("r"), helpers("r")), (Ok(2), Ok(1)));
}

#[test]
fn a_typed_answer_goes_only_where_it_belongs() {
    let mut sample = Sample::empty();
    let size = sale::StallSize::Small;
    assert!(!sample.answers.set::<sale::StallSize>(subject("p1"), size));
    assert_eq!(sample.answers.facts().count(), 0);
    assert!(sample.answers.set::<sale::StallSize>(subject("r"), size));
    assert_eq!(sample.get::<sale::StallSize>("r"), Ok(size));
}

#[test]
fn a_fact_about_the_wrong_kind_of_thing_is_refused() {
    let sample = Sample::complete();
    let ruleset = sample.ruleset();
    let evaluation = Evaluation::new(&ruleset, &sample.answers).unwrap();
    assert!(evaluation.get::<town::TownShare>(subject("p1")).is_none());
}

#[test]
fn answers_that_cannot_be_right_are_refused() {
    let problems = |change: fn(&mut Sample)| {
        let mut sample = Sample::complete();
        change(&mut sample);
        let ruleset = sample.ruleset();
        let problems = match Evaluation::new(&ruleset, &sample.answers) {
            Ok(_) => Vec::new(),
            Err(problems) => problems,
        };
        problems.iter().map(ToString::to_string).collect::<Vec<_>>()
    };
    let none: [&str; 0] = [];
    assert_eq!(problems(|_| {}), none);
    assert_eq!(
        problems(|s| s.answers.add_person(id("p1"))),
        ["person/p1 is listed twice"]
    );
    assert_eq!(
        problems(|s| s.answers.add_item(item("trays/t1"))),
        ["trays/t1 is listed twice"]
    );
    assert_eq!(
        problems(|s| s.answers.add_item(item("trays.sales/t9/s1"))),
        ["trays/t9 isn't in the household"]
    );
    assert_eq!(
        problems(|s| s.answers.add_item(item("typo/w1"))),
        ["there is no list typo"]
    );
    assert_eq!(
        problems(|s| s.set("sale.typo", "r", true)),
        ["there is no fact sale.typo"]
    );
    assert_eq!(
        problems(|s| s.set("sale.sold_by_post", "p1", true)),
        ["sale.sold_by_post of person/p1 can't exist: that fact isn't about this"]
    );
    assert_eq!(
        problems(|s| s.set("sale.sold_by_post", "r", 3_u32)),
        ["sale.sold_by_post of return/r has the wrong kind of value"]
    );
    // A code from another list.
    assert_eq!(
        problems(|s| s.set(
            "sale.trays.extras.code",
            "trays.extras/t1/c1",
            sale::Day::Sat
        )),
        ["sale.trays.extras.code of trays.extras/t1/c1 has the wrong kind of value"]
    );
    assert_eq!(
        problems(|s| s.set(
            "sale.trays.extras.code",
            "trays.extras/t1/c1",
            sale::Sticker::EF
        )),
        ["sale.trays.extras.code of trays.extras/t1/c1 is `EF`, which isn't used this year"]
    );
    assert_eq!(
        problems(|s| s.set("sale.trays.owner", "trays/t1", id("p9"))),
        ["person/p9 isn't in the household"]
    );
    assert_eq!(
        problems(|s| s.answers.add_return(TaxReturn {
            id: id("r2"),
            people: vec![id("p1"), id("p9")],
            dependents: Vec::new(),
        })),
        [
            "p1 is on more than one return",
            "person/p9 isn't in the household"
        ]
    );
}

/// Every answer in the complete sample.
fn all_answers() -> Vec<FactRef> {
    let all: Vec<_> = Sample::complete().answers.facts().cloned().collect();
    assert!(!all.is_empty());
    all
}

fn goals() -> Vec<FactRef> {
    vec![
        fact("town.town_share", "r"),
        fact("town.person.nut_charges", "p1"),
        fact("town.ingredients_refund", "r"),
        fact("town.full_helpers", "r"),
        fact("town.postage_refund", "r"),
        fact("club.tray.line", "trays/t1"),
    ]
}

proptest! {
    /// However much is missing, a result is either right or blocked, and the lists of what is
    /// needed can be trusted.
    #[test]
    fn missing_answers_never_change_a_result(
        keep in proptest::collection::vec(any::<bool>(), all_answers().len()),
        reverse in any::<bool>(),
    ) {
        let full = Sample::complete();
        let ruleset = full.ruleset();
        let full = Evaluation::new(&ruleset, &full.answers).unwrap();

        let mut sample = Sample::complete();
        if reverse {
            sample.answers.reverse_items();
        }
        for (answer, keep) in all_answers().iter().zip(keep) {
            if !keep {
                sample.answers.unset(answer);
            }
        }
        let some = Evaluation::new(&ruleset, &sample.answers).unwrap();

        for goal in goals() {
            let goals = std::slice::from_ref(&goal);
            let needed = some.needed_now(goals);
            let possible = some.possibly_needed(goals);
            let unneeded = some.not_needed(goals);
            prop_assert!(needed.is_subset(&possible), "{needed:?} {possible:?}");
            prop_assert!(unneeded.is_disjoint(&possible));
            match some.value(&goal) {
                Ok(value) => {
                    prop_assert_eq!(Ok(value), full.value(&goal));
                    prop_assert!(possible.is_empty());
                }
                Err(_) => prop_assert!(!needed.is_empty(), "{goal} is stuck"),
            }

            // Answering everything that could matter is enough.
            let mut answered = sample.answers.clone();
            for fact in &possible {
                let value = full.value(fact).unwrap();
                answered.set_value(fact.key(), fact.subject().clone(), value);
            }
            let answered = Evaluation::new(&ruleset, &answered).unwrap();
            prop_assert_eq!(answered.value(&goal), full.value(&goal));
        }
    }

    /// The order in which facts are asked for never matters.
    #[test]
    fn evaluation_order_never_matters(order in Just(goals()).prop_shuffle()) {
        let sample = Sample::complete();
        let ruleset = sample.ruleset();
        let first = Evaluation::new(&ruleset, &sample.answers).unwrap();
        let second = Evaluation::new(&ruleset, &sample.answers).unwrap();
        for goal in goals() {
            let _ = first.value(&goal);
        }
        for goal in order {
            prop_assert_eq!(second.value(&goal), first.value(&goal));
        }
    }
}
