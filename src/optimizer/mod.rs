//! Compares the allowed choices and ranks the results.
//!
//! It only recommends. Nothing here answers a question for anyone.

use crate::engine::{
    AnswerProblem, Answers, Eval, Evaluation, Fact, FactKey, FactRef, Kind, Money, Ruleset, Value,
};
use crate::facts;

/// The choices that can be compared. A filing status also changes who is on the return, so it can't be.
pub const COMPARED: &[FactKey] = &[facts::FederalDeduction::KEY];

/// The two final results of one tax return. At most one of them isn't zero.
pub struct Balance {
    pub refund: FactRef,
    pub owed: FactRef,
}

/// What one option leads to.
pub struct Tried {
    pub option: &'static str,
    /// What each return owes, in the order of the balances. A refund is below zero.
    pub owed: Vec<Eval<Money>>,
    /// All of them together, unless one can't be finished.
    pub total: Option<Money>,
}

/// Works out every option of a choice, or nothing when no balance depends on it.
pub fn compare(
    ruleset: &Ruleset,
    answers: &Answers,
    choice: &FactRef,
    balances: &[Balance],
) -> Result<Vec<Tried>, Vec<AnswerProblem>> {
    let Some(Kind::Code(codes)) = ruleset.fact(choice.key()).map(|info| info.kind) else {
        return Ok(Vec::new());
    };
    let mut answers = answers.clone();
    answers.unset(choice);
    let goals: Vec<_> = (balances.iter())
        .flat_map(|balance| [balance.refund.clone(), balance.owed.clone()])
        .collect();
    if !Evaluation::new(ruleset, &answers)?
        .needed_now(&goals)
        .contains(choice)
    {
        return Ok(Vec::new());
    }
    let mut tried = Vec::new();
    for code in codes {
        if !code.years.contain(ruleset.year()) {
            continue;
        }
        let subject = choice.subject().clone();
        answers.set_value(choice.key(), subject, Value::Code(code.text));
        let evaluation = Evaluation::new(ruleset, &answers)?;
        let owed: Vec<_> = (balances.iter())
            .map(|balance| {
                Ok(money(&evaluation, &balance.owed)? - money(&evaluation, &balance.refund)?)
            })
            .collect();
        tried.push(Tried {
            option: code.text,
            total: owed.iter().cloned().sum::<Eval<Money>>().ok(),
            owed,
        });
    }
    Ok(tried)
}

/// The option with the lowest total, and how much less it is than the next. Nothing if any option
/// can't be finished, because that one might have been better, or if the best ones are equal.
pub fn best(tried: &[Tried]) -> Option<(&'static str, Money)> {
    let mut totals = (tried.iter())
        .map(|tried| Some((tried.total?, tried.option)))
        .collect::<Option<Vec<_>>>()?;
    totals.sort_unstable();
    let [(least, option), (next, _), ..] = totals[..] else {
        return None;
    };
    (least < next).then(|| (option, next - least))
}

fn money(evaluation: &Evaluation, fact: &FactRef) -> Eval<Money> {
    match evaluation.result(fact)? {
        Value::Money(amount) => Ok(amount),
        // A balance is always money, which the rules' own types make sure of.
        _ => Ok(Money::ZERO),
    }
}
