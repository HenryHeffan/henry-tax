use super::*;
use crate::ny::tests::city_worker;
use crate::us::tests::with_retirement;

#[test]
fn copies_of_the_forms() {
    let scenario = city_worker(2025);
    assert_eq!(scenario.eval::<needs::It2>(), Ok(true));
    assert_eq!(scenario.eval::<needs::It1099r>(), Ok(false));

    let row = "retirement_forms.states/r1/s1";
    for (state, withheld, needed) in [
        (State::NY, 0, false),
        (State::NY, 1, true),
        (State::MA, 1, false),
    ] {
        let scenario = with_retirement(city_worker(2025), "r1", Money::dollars(1_000))
            .add(row)
            .set_on::<retirement_forms::states::State>(row, state)
            .set_on::<retirement_forms::states::Withheld>(row, Money::cents(withheld));
        assert_eq!(scenario.eval::<needs::It1099r>(), Ok(needed));
    }
}
