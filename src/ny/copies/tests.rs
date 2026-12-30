use super::*;
use crate::facts::w2s::{coded, localities, other, states};
use crate::ny::tests::city_worker;
use crate::us::tests::with_retirement;

/// Cents on the paper, and dollars on the copy. $1.39 and $2.50 are the examples on the forms.
const AMOUNTS: [(i64, i64); 5] = [(139, 1), (149, 1), (150, 2), (250, 3), (0, 0)];

#[test]
fn a_w2_in_whole_dollars() {
    for year in [2023, 2024, 2025] {
        for (cents, whole) in AMOUNTS {
            let (cents, whole) = (Money::cents(cents), Ok(Money::dollars(whole)));
            let (code, box_14) = ("w2s.coded/w1/c9", "w2s.other/w1/o9");
            let (state, place) = ("w2s.states/w1/s9", "w2s.localities/w1/l9");
            let scenario = city_worker(year)
                .add(code)
                .add(box_14)
                .add(state)
                .add(place)
                .set_on::<w2s::Wages>("w2s/w1", cents)
                .set_on::<coded::Amount>(code, cents)
                .set_on::<other::Amount>(box_14, cents)
                .set_on::<states::Wages>(state, cents)
                .set_on::<states::Withheld>(state, cents)
                .set_on::<localities::Wages>(place, cents)
                .set_on::<localities::Withheld>(place, cents);
            assert_eq!(scenario.eval_on::<w2::Wages>("w2s/w1"), whole);
            assert_eq!(scenario.eval_on::<w2_coded::Amount>(code), whole);
            assert_eq!(scenario.eval_on::<w2_other::Amount>(box_14), whole);
            assert_eq!(scenario.eval_on::<w2_state::Wages>(state), whole);
            assert_eq!(scenario.eval_on::<w2_state::Withheld>(state), whole);
            assert_eq!(scenario.eval_on::<w2_locality::Wages>(place), whole);
            assert_eq!(scenario.eval_on::<w2_locality::Withheld>(place), whole);
        }
    }
}

#[test]
fn a_1099_r_in_whole_dollars() {
    let (form, row) = ("retirement_forms/r1", "retirement_forms.states/r1/s1");
    for year in [2023, 2024, 2025] {
        for (cents, whole) in AMOUNTS {
            let (cents, whole) = (Money::cents(cents), Ok(Money::dollars(whole)));
            let scenario = with_retirement(city_worker(year), "r1", cents)
                .add(row)
                .set_on::<retirement_forms::Taxable>(form, cents)
                .set_on::<retirement_forms::states::Withheld>(row, cents);
            assert_eq!(scenario.eval_on::<retirement_form::Gross>(form), whole);
            assert_eq!(scenario.eval_on::<retirement_form::Taxable>(form), whole);
            assert_eq!(
                scenario.eval_on::<retirement_form_state::Withheld>(row),
                whole
            );
        }
    }
}

#[test]
fn a_missing_amount_is_asked_for() {
    let row = "w2s.states/w1/s9";
    let missing = city_worker(2025)
        .add(row)
        .eval_on::<w2_state::Withheld>(row);
    let missing: Vec<String> = missing
        .unwrap_err()
        .missing_facts()
        .iter()
        .map(ToString::to_string)
        .collect();
    assert_eq!(missing, ["facts.w2s.states.withheld of w2s.states/w1/s9"]);
}
