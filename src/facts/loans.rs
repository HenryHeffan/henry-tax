//! Interest on student loans, as on Form 1098-E.

use crate::engine::{EntityId, Money, list};

list! {
    /// Interest paid to one student loan lender, copied from Form 1098-E as printed.
    #[ask("Have you listed every 1098-E?")]
    facts.student_loans, belongs_to = owner {
        /// Whose loan it is.
        #[ask("Whose loan is it?")]
        owner: EntityId,
        /// Who was paid.
        #[ask("Who sent this form?")]
        lender: String,
        /// Student loan interest received by the lender.
        #[paper("1")]
        interest: Money,
        /// Whether the loan may not be one whose interest counts.
        // Loans for a child count only if the child was a dependent when the loan was taken out
        // (Publication 970, chapter 4).
        #[ask("Does any of these apply to this loan?", "It is in the name of someone other than you or your spouse, it was for anyone who wasn’t you, your spouse or your dependent when you took it out, it was for studying less than half-time or for something besides the costs of college, or it was borrowed from a relative or through a plan at work.")]
        limited: bool,
        /// Whether some of the interest was paid with money that wasn’t taxed.
        // Box 1 is what the lender got, whoever paid it.
        #[ask("Was any of this interest paid by an employer, by a program that helps people repay loans, or with money from a 529 account?")]
        paid_by_others: bool,
    }
}
