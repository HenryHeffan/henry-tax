//! Who was paid for childcare, as Form 2441 asks.

use crate::engine::{EntityId, Money, list};

list! {
    /// Someone who was paid for childcare.
    #[ask("Have you listed everyone who was paid for care, by you or by an employer’s plan?")]
    facts.care_providers, belongs_to = owner {
        /// Who paid them. Either spouse, if both did.
        #[ask("Who paid them (either of you, if both did)?")]
        owner: EntityId,
        /// The name.
        #[ask("What is the name of the person or business that was paid?")]
        name: String,
        /// The street address.
        #[ask("What is their street address?")]
        street: String,
        /// The rest of the address.
        #[ask("What is their city, state and ZIP code?", "Enter it like Albany, NY 12207.")]
        city: String,
        /// A Social Security number, an ITIN or an employer identification number.
        #[ask("What is their Social Security number, ITIN or employer identification number (EIN)?", "It is on a daycare’s yearly statement, or you can ask for it with Form W-10. If it is a church, school or other organization that doesn’t pay tax, enter “Tax-Exempt”.")]
        number: String,
        /// What they were paid.
        // Instructions for Form 2441, line 1, column (e). It has what was paid in the year, whenever
        // the care was given.
        #[ask("How much were they paid during the year?", "Count everything for all of the children on your list of dependents: what you paid, even if someone paid some of it back to you, and what an employer’s plan paid them for you. Leave out what was paid in another year.")]
        amount: Money,
        /// Whether they were a household employee, which can mean other taxes.
        // Instructions for Form 2441, line 1, column (d); Publication 926.
        #[ask("Did this person work in your home, with you deciding what they did and how?", "Say yes for most nannies and regular babysitters. Say no for a daycare, someone who looks after children in their own home, or someone who works for an agency.")]
        employee: bool,
    }
}
