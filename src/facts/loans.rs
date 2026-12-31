//! Interest on student loans, as on Form 1098-E, and on car loans.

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

list! {
    /// Interest on a loan for one car, truck or motorcycle.
    // Section 163(h)(4) of the Internal Revenue Code, which leaves out debts to related people, and the instructions for Schedule 1-A, Part IV.
    #[ask("Have you listed every car loan that you paid interest on?")]
    facts.car_loans, belongs_to = owner {
        /// Who paid it. Either spouse, if both did.
        #[ask("Who paid this loan (either of you, if both did)?")]
        owner: EntityId,
        /// The number that identifies the vehicle.
        #[ask("What is the vehicle identification number (VIN)?", "It has 17 letters and numbers, and is on your registration and insurance card.")]
        vin: String,
        /// Whether the interest can be deducted.
        #[ask("Are all of these true of this loan?", "You took it out after 2024 to buy the vehicle, not to lease it, and the lender can take the vehicle if you don’t pay. (A later loan that replaced such a loan counts too.) You didn’t borrow from a relative, or from a business that you or a relative controls. The vehicle was new, its final assembly was in the United States, which the dealer’s label or the VIN shows, and it weighs less than 14,000 pounds fully loaded. When you bought it, you expected to use it mostly for yourself or your family, not for a business of your own.")]
        qualifies: bool,
        /// The interest paid.
        #[ask("How much interest did you pay on it during the year?", "Leave out interest on anything else that the loan paid for, such as what you still owed on a car you traded in, or insurance. Taxes, fees and a service plan for this vehicle are fine.")]
        interest: Money,
    }
}
