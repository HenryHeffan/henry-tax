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
        /// The number that the IRS gives some people to stop others from filing in their name.
        #[ask("If the IRS gave you an Identity Protection PIN (IP PIN), what are the 6 digits of the newest one?")]
        protection_pin: String,
        /// Whether $3 of what the government collects goes to presidential campaigns.
        #[ask("Do you want $3 of federal tax money to go to the Presidential Election Campaign Fund?", "It doesn’t change your tax or refund.")]
        gives_to_campaign_fund: bool,
    }
}

facts! {
    facts.contact, scope = Return {
        /// The street address, or a post office box.
        #[ask("What is your street address, without the apartment number?", "Use your PO box if the post office doesn’t deliver to your home.")]
        street: String,
        /// The apartment number, if there is one.
        #[ask("What is your apartment number, if you have one?")]
        apartment: String,
        /// The city, town or post office.
        #[ask("Which city or town is your mailing address in?")]
        city: String,
        /// The state of the address.
        #[ask("Which state is your mailing address in?")]
        state: State,
        /// The ZIP code.
        #[ask("What is the ZIP code of your mailing address?")]
        zip_code: String,
        /// The phone number for the day.
        #[ask("What is your daytime phone number, with the area code?")]
        phone: String,
        /// An email address, which nobody has to give.
        #[ask("What is your email address?")]
        email: String,
        /// Whether everyone on the return had a main home in the United States. The form for 2025 asks.
        #[ask("Was your main home in the United States for more than half of the year?", "That is the place where you regularly live. If you file jointly, your spouse’s must have been too. Long active military duty abroad counts as in the United States.")]
        main_home_in_us: bool,
    }
}

choice! {
    /// The kind of account that a refund goes to.
    #[ask("Where should your refund go?")]
    facts.refund.account_kind, scope = Return { PersonalChecking, PersonalSavings, PaperCheck }
}

facts! {
    facts.designee, scope = Return {
        /// Whether the tax agencies may talk to someone else about the return.
        #[ask("Do you want to let someone else discuss this return with the IRS and your state?", "It could be a friend or relative.")]
        allowed: bool,
        /// Who that is.
        #[ask("What is that person’s name?")]
        name: String,
        /// Their phone number.
        #[ask("What is that person’s phone number, with the area code?")]
        phone: String,
        /// Their email address, which New York asks for.
        #[ask("What is that person’s email address?")]
        email: String,
        /// Five digits that they choose.
        #[ask("Which five digits does that person choose as a PIN, to show who they are?")]
        pin: String,
    }
}

facts! {
    facts.refund, scope = Return {
        /// The bank’s routing number.
        #[ask("What is the bank’s 9-digit routing number?")]
        routing_number: String,
        /// The number of the account.
        #[ask("What is the account number?", "Include any hyphens, but not spaces or the check number.")]
        account_number: String,
    }
}
