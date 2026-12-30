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
        /// Whether some of it may not count.
        // The first part is about loans for a child, which count only if the child was a dependent
        // when the loan was taken out.
        #[ask("Was any of this loan for someone other than you, your spouse or a person who was your dependent when you took it out, used for something besides the costs of college, borrowed from a relative or through a plan at work, or paid with money from a 529 account?")]
        limited: bool,
    }
}
