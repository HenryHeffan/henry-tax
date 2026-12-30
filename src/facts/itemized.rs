//! What can be itemized: mortgage interest, as on Form 1098, and other deductions.

use crate::engine::{Date, EntityId, Money, codes, list};

codes! {
    /// What a deduction is for.
    DeductionKind {
        PropertyTax, GiftOfMoney, GiftOfThings, Medical, StateTaxPaidDirectly, UnionDues,
        SomethingElse,
    }
}

list! {
    /// Interest on one mortgage, copied from Form 1098 as printed.
    #[ask("Have you listed every 1098?")]
    facts.mortgages, belongs_to = owner {
        /// Who paid it. Either spouse, if both did.
        #[ask("Who paid this mortgage (either of you, if both did)?")]
        owner: EntityId,
        /// Who was paid.
        #[ask("Who sent this form?")]
        lender: String,
        /// Mortgage interest received from the borrower.
        #[paper("1")]
        interest: Money,
        /// Outstanding mortgage principal.
        #[paper("2")]
        principal: Money,
        /// When the mortgage started.
        #[paper("3")]
        #[ask("Box 3: when did the mortgage start?")]
        started: Date,
        /// Refund of overpaid interest.
        #[paper("4")]
        refund: Money,
        /// Points paid on buying a main home.
        #[paper("6")]
        points: Money,
        /// Whether only part of the interest can be deducted, whatever the size of the mortgage.
        #[ask("Does any of these apply to this mortgage?", "Some of it was used for something other than buying, building or improving the home, it is a credit line that you borrowed more on during the year, box 1 includes interest for the next year, more was owed on the home than it was worth, it was for a home that isn’t your main or second home, or someone else paid part of it (not counting a spouse on this return).")]
        limited: bool,
    }
}

list! {
    /// One other thing that can be deducted.
    #[ask("Have you listed everything you want to deduct?")]
    facts.deductions, belongs_to = owner {
        /// Who paid it. Either spouse, if both did.
        #[ask("Who paid or gave this (either of you, if both did)?")]
        owner: EntityId,
        /// What it was for.
        #[ask("What was it for?")]
        kind: DeductionKind,
        /// Who was paid.
        #[ask("Who did you pay or give it to?")]
        paid_to: String,
        /// How much was paid in the year.
        #[ask("How much did you pay or give during the year, after taking off anything you got back?")]
        amount: Money,
    }
}
