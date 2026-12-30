//! Money from retirement plans and IRAs, as on Form 1099-R.

use crate::engine::{EntityId, Money, codes, list};
use crate::facts::State;

codes! {
    /// What is in box 7 of Form 1099-R. We only tell apart the ones we handle.
    RetirementCode {
        Early1, EarlyWithException2, Normal7, DirectRolloverG, RothQ, SomethingElse,
    }
}

codes! {
    /// Where the money came from, which decides how much of it New York taxes.
    RetirementSource { GovernmentPension, IraOrRegularPayments, SomethingElse }
}

codes! {
    /// What Massachusetts needs to know about the money. It taxes what people pay into an IRA, and
    /// some of what they pay into a pension, and then doesn’t tax it again.
    MassachusettsSource { GovernmentPension, NeverTaxed, SomethingElse }
}

list! {
    /// One Form 1099-R, copied as printed.
    #[ask("Have you listed every 1099-R?")]
    facts.retirement_forms, belongs_to = owner {
        /// Whose money it is.
        #[ask("Whose money is this?")]
        owner: EntityId,
        /// Who paid it.
        #[ask("Who paid this money?")]
        payer: String,
        /// The payer’s address. Only New York’s copy of the form needs it, and what is marked the same
        /// way below, and only if New York tax was withheld.
        #[paper("Payer")]
        #[ask("What is the payer’s address, all on one line?")]
        payer_address: String,
        /// The payer’s federal identification number, which Massachusetts needs too.
        #[paper("Payer")]
        #[ask("What is the payer’s TIN, on the left of the form?")]
        payer_id: String,
        /// The number of the account.
        #[paper("Account")]
        #[ask("What is the account number, near the bottom of the form?")]
        account_number: String,
        /// Whether it is a corrected form.
        #[paper("Top")]
        #[ask("Is “CORRECTED” checked at the top?")]
        corrected: bool,
        /// Gross distribution.
        #[paper("1")]
        gross: Money,
        /// Taxable amount.
        #[paper("2a")]
        taxable: Money,
        /// Whether "Taxable amount not determined" is checked.
        #[paper("2b")]
        #[ask("Box 2b: is “Taxable amount not determined” checked?")]
        taxable_not_determined: bool,
        /// Whether "Total distribution" is checked.
        #[paper("2b")]
        #[ask("Box 2b: is “Total distribution” checked?")]
        total_distribution: bool,
        /// Capital gain that is part of box 2a.
        #[paper("3")]
        capital_gain: Money,
        /// Federal income tax withheld.
        #[paper("4")]
        federal_withheld: Money,
        /// Net unrealized appreciation in employer’s securities.
        #[paper("6")]
        unrealized_appreciation: Money,
        /// What is in box 7, which says what kind of payment it was.
        #[paper("7")]
        #[ask("Box 7: what is the distribution code?")]
        code: RetirementCode,
        /// Whether the IRA/SEP/SIMPLE box is checked.
        #[paper("7")]
        #[ask("Box 7: is the IRA/SEP/SIMPLE box checked?")]
        ira: bool,
        /// Other.
        #[paper("8")]
        other: Money,
        /// Their percentage of the whole distribution, if others got some of it.
        #[paper("9a")]
        #[ask("Box 9a: what is your percentage of total distribution?")]
        percentage: String,
        /// What an employee paid in.
        #[paper("9b")]
        #[ask("Box 9b: how much are total employee contributions?")]
        employee_contributions: Money,
        /// Amount allocable to an in-plan Roth rollover.
        #[paper("10")]
        roth_rollover: Money,
        /// The first year of a designated Roth contribution.
        #[paper("11")]
        #[ask("Box 11: what is the first year of designated Roth contributions?")]
        roth_year: String,
        /// Local tax withheld, for every locality on the form.
        #[paper("17")]
        local_withheld: Money,
        /// Whether the boxes about a locality say anything else. New York wants to see them.
        #[paper("18")]
        #[ask("Boxes 18 and 19: is New York City or Yonkers named, or is there an amount in box 19?")]
        names_locality: bool,
        /// Whether something happened to the money that can make less of it taxable.
        #[ask("Does any of these apply to this money?", "You put some of it back or into another retirement account yourself, turned it into Roth money, had it sent straight from an IRA to a charity or a health savings account, or want to leave out insurance premiums as a retired public safety officer.")]
        moved_or_given: bool,
        /// Where the money came from. Only New York needs it.
        #[ask("Where did this money come from?")]
        source: RetirementSource,
        /// Whether Massachusetts taxes the money. Only Massachusetts needs it.
        #[ask("For Massachusetts, which of these is this money from?")]
        massachusetts_source: MassachusettsSource,
        /// Tax withheld for one state.
        #[paper("14 to 16")]
        #[ask("Have you listed every state on this 1099-R?")]
        states: {
            /// State tax withheld.
            #[paper("14")]
            withheld: Money,
            /// The state.
            #[paper("15")]
            state: State,
            /// The part of the payment that belongs to the state.
            #[paper("16")]
            distribution: Money,
        },
    }
}
