//! The children on a return.
//!
//! These come from Steps 1 to 3 of "Who Qualifies as Your Dependent" in the instructions for Form
//! 1040. Only someone's own child who lived with them all year is supported. One question finds
//! everything else that could change the answer.

use crate::engine::{Date, Dependent, Fact, Household, ListInfo, Scope, choice, facts};

facts! {
    facts.dependents, scope = Household {
        /// Whether every dependent is listed.
        #[ask("Have you listed every child or other person who might be your dependent?")]
        complete: bool,
    }
}

pub const DEPENDENTS: &[ListInfo] = &[ListInfo {
    scope: Scope::Dependent,
    complete: dependents::Complete::KEY,
    belongs_to: None,
    about: "A child or another person who might be a dependent.",
    paper: &[],
}];

choice! {
    /// How they are related to the people on the return. An adopted child is a son or daughter.
    #[ask("How is this person related to you?", "An adopted child is your son or daughter, and so is a child placed with you to be adopted. If you file jointly, they can be your spouse’s child instead. A foster child counts as one only if an agency or a court placed them with you.")]
    facts.dependent.relationship, scope = Dependent {
        Son, Daughter, Stepson, Stepdaughter, FosterChild, Other,
    }
}

facts! {
    facts.dependent, scope = Dependent {
        /// The first name. It only goes on the forms.
        #[ask("What is this person’s first name, as on their Social Security card?")]
        first_name: String,
        /// The last name. It only goes on the forms.
        #[ask("What is this person’s last name, as on their Social Security card?")]
        last_name: String,
        /// The Social Security number. It only goes on the forms.
        #[ask("What is this person’s Social Security number?")]
        social_security_number: String,
        /// The date of birth.
        #[ask("When was this person born?")]
        birth_date: Date,
        /// Whether they lived with the filer all year.
        // Temporary absences count as time at home. A child who was born, or was placed for adoption
        // or foster care, during the year only has to live there from then on.
        #[ask("Did this child live with you in the US all year?", "Count time away at school, on vacation, in the hospital or in military service as time at home. If they were born, adopted or placed with you this year, say yes if they lived with you from then on.")]
        lived_with_you_all_year: bool,
        /// Whether anything unusual could change who may claim them, or for what.
        #[ask("Does any of these apply to this child?", "They paid for more than half of their own living costs, were married at the end of the year, died during the year, don’t have a Social Security number that was issued before this return is due (including any extension), aren’t younger than you or your spouse, or weren’t a US citizen, US national or US resident. Or their other parent isn’t on this return and lived with you, someone else is going to claim them this year, or you signed Form 8332 or an agreement that lets someone else claim them.")]
        special: bool,
        /// Whether they have a Social Security number that the child tax credit and the earned
        /// income credit need. Only matters under 17, or when income is low.
        #[ask("Is this child’s Social Security number valid for work?", "It is if it was issued before this return is due (including any extension), on a card that doesn’t say “Not valid for employment” or need a work authorization that has ended.")]
        ssn_valid_for_work: bool,
        /// Whether they were a full-time student. Only matters from 19 to 23.
        #[ask("Was this child a full-time student during any part of five months of the year?", "A school counts if it has a regular teaching staff, courses and students. So does a full-time farm training course from a school or a government agency. Online-only schools, correspondence schools and on-the-job training don’t count.")]
        full_time_student: bool,
        /// Whether they were permanently and totally disabled. Only matters from 19, unless they
        /// were a student under 24.
        #[ask("Was this child permanently and totally disabled at any time in the year?", "It means they couldn’t do any substantial paid work because of a physical or mental condition that a doctor says has lasted or will last at least a year, or can lead to death.")]
        disabled: bool,
        /// Whether they couldn't look after themselves. Only Massachusetts needs it, from 13.
        // mass.gov, Massachusetts Child and Family Tax Credit, Qualifying Individuals; Publication 503,
        // Persons not able to care for themselves.
        #[ask("At the end of the year, was this child physically or mentally unable to care for themselves?", "It means they couldn’t dress, wash or feed themselves, or needed constant attention so that they didn’t hurt themselves or others. Massachusetts gives a credit for a child of 13 or older like this.")]
        cannot_care_for_self: bool,
        /// Whether they were a citizen or national. Only New York needs it, from 2025, under 17.
        // Instructions for Form IT-213 (2025), Qualifying child.
        #[ask("Is this child a US citizen or US national?", "People born in American Samoa are US nationals. New York’s child credit needs this. A child with a green card or a visa is neither.")]
        citizen_or_national: bool,
    }
}
