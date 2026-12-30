//! What only a New York return needs to know.

use crate::engine::{Money, Person, Return, facts};

facts! {
    facts.new_york, scope = Return {
        /// Whether New York changes to income might apply.
        #[ask("Did you put money into or take it from a New York 529 account, or do you know of any other New York addition to or subtraction from income?")]
        has_other_changes: bool,
        /// Whether some dividends come from US government bonds. Only matters if there are dividends.
        #[ask("Did any of your dividends come from a fund that says part of them is from US government bonds and isn't taxed by New York?")]
        has_bond_fund_dividends: bool,
        /// Whether there are New York credits to claim.
        #[ask("Do you want to claim any New York credit, such as for college tuition, property tax or rent, tax paid to another state, or as a parent paying child support?")]
        has_other_credits: bool,
        /// Whether sales or use tax is due.
        #[ask("Did you buy anything for use in New York without paying New York sales tax, such as online or in another state?")]
        owes_use_tax: bool,
        /// Everything paid directly for the year. Only matters if anything was paid directly.
        #[ask("How much New York State, New York City and Yonkers income tax did you (and your spouse, if you file jointly) pay directly for this year (0 if none), counting estimated payments (even one made the next January), any of last year's New York refund that you applied to this year, and anything you paid when asking for more time to file?")]
        payments: Money,
        /// The county of the home at the end of the year. It only goes on the form.
        #[ask("In which New York county did you live on December 31 (Bronx, Kings for Brooklyn, New York for Manhattan, Queens, or Richmond for Staten Island)?")]
        county: String,
        /// The school district of the home at the end of the year. It only goes on the form.
        #[ask("What is the name of the public school district where you lived on December 31, even if nobody in your home went to school?")]
        school_district: String,
        /// The number of that school district. It only goes on the form.
        #[ask("What is that school district's code number, from the list on New York's website?")]
        school_district_code: String,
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
