//! What only a New York return needs to know.

use crate::engine::{Person, Return, facts};

facts! {
    facts.new_york, scope = Return {
        /// Whether New York changes to income might apply.
        #[ask("Did you put money into or take it from a New York 529 account, get dividends from a fund that holds US government bonds, or know of any other New York addition to or subtraction from income?")]
        has_other_changes: bool,
        /// Whether there are New York credits to claim.
        #[ask("Do you want to claim any New York credit, such as for college tuition, property tax or rent, tax paid to another state, or as a parent paying child support?")]
        has_other_credits: bool,
        /// Whether sales or use tax is due.
        #[ask("Did you buy anything for use in New York without paying New York sales tax, such as online or in another state?")]
        owes_use_tax: bool,
    }
}

facts! {
    facts.new_york_person, scope = Person {
        /// Whether they were a New York State resident for all of the year.
        #[ask("Were you a New York State resident for the whole year?")]
        state_resident_all_year: bool,
        /// Whether they were a New York City resident for all of the year.
        #[ask("Were you a New York City resident for the whole year?")]
        city_resident_all_year: bool,
        /// Whether they were a New York City resident for only part of the year.
        #[ask("Were you a New York City resident for only part of the year?")]
        city_resident_part_of_year: bool,
        /// Whether they had a home in New York City and spent 184 days or more there. That can make
        /// them a city resident, even when their main home is somewhere else.
        #[ask("Did you have, or have the use of, an apartment or other living quarters in New York City, and also spend 184 days or more in the city, counting any part of a day?")]
        city_home_for_184_days: bool,
        /// Whether they lived or worked in Yonkers.
        #[ask("Did you live or work in Yonkers at any time in the year?")]
        lived_or_worked_in_yonkers: bool,
    }
}
