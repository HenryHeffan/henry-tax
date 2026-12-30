//! Who files the return and where they get mail and money. These only fill in the forms. No rule reads
//! them, so nothing here changes a result, and a form can be printed without them.

use crate::engine::{Person, Return, choice, facts};
use crate::facts::State;

facts! {
    facts.identity, scope = Person {
        /// The first name.
        #[ask("What is your first name, as on your Social Security card?")]
        first_name: String,
        /// The middle initial, if there is one.
        #[ask("What is your middle initial, if you have one?")]
        middle_initial: String,
        /// The last name.
        #[ask("What is your last name, as on your Social Security card?")]
        last_name: String,
        /// The Social Security number.
        #[ask("What is your Social Security number?")]
        social_security_number: String,
        /// The occupation, which goes beside the signature.
        #[ask("What is your occupation?")]
        occupation: String,
    }
}

facts! {
    facts.contact, scope = Return {
        /// The street address, or a post office box.
        #[ask("What is your street address (or PO box, if the post office doesn't deliver to your home), without the apartment number?")]
        street: String,
        /// The apartment number, if there is one.
        #[ask("What is your apartment number, if you have one?")]
        apartment: String,
        /// The city, town or post office.
        #[ask("Which city or town is that in?")]
        city: String,
        /// The state of the address.
        #[ask("Which state is that in?")]
        state: State,
        /// The ZIP code.
        #[ask("What is the ZIP code?")]
        zip_code: String,
        /// The phone number for the day.
        #[ask("What is your daytime phone number, with the area code?")]
        phone: String,
    }
}

choice! {
    /// The kind of account that a refund goes to.
    #[ask("What kind of account is it?")]
    facts.refund.account_kind, scope = Return { PersonalChecking, PersonalSavings }
}

facts! {
    facts.refund, scope = Return {
        /// The bank's routing number.
        #[ask("What is the bank's 9-digit routing number?")]
        routing_number: String,
        /// The number of the account.
        #[ask("What is the account number, with any hyphens but without spaces or the check number?")]
        account_number: String,
    }
}
