//! What only a New York return needs to know.

use crate::engine::{Money, Person, Return, codes, facts};

facts! {
    facts.new_york, scope = Return {
        /// Whether New York changes to income might apply.
        #[ask("Do you have any other New York addition to or subtraction from income?", "It counts if you put money into or took it from a New York 529 account.")]
        has_other_changes: bool,
        /// Whether some dividends come from US government bonds. Only matters if there are dividends.
        #[ask("Did any of your dividends come from a fund that says part of them is from US government bonds and isn’t taxed by New York?", "Treasury bills and notes count as bonds. Many money market funds hold them.")]
        has_bond_fund_dividends: bool,
        /// How much of the dividends that is. Only matters if there are some.
        #[ask("How much of the dividends in box 1a of your 1099-DIVs is from US government bonds and isn’t taxed by New York?", "Your fund or broker gives a percentage for each fund, often in a tax guide on its website. Multiply box 1a by it, and add up the funds. Include your spouse’s if you file jointly. Leave out a fund that didn’t meet New York’s 50% asset requirement in every quarter. The guide says so.")]
        bond_fund_dividends: Money,
        /// Whether some taxable interest is from Build America Bonds. Only matters if it could raise a
        /// household credit, the child credit until 2024, or the city's childcare credit.
        // Instructions for Form IT-201, Item G, code A6, and line 40, Note 1; Instructions for Form
        // IT-213 (until 2024), line 3; Instructions for Form IT-216, New York City credit, Note.
        #[ask("Is any of your taxable interest from Build America Bonds?", "States and cities sold these taxable bonds in 2009 and 2010. Your broker’s statement names them. New York leaves this interest out when it works out some credits.")]
        has_build_america_interest: bool,
        /// Whether there are New York credits to claim.
        #[ask("Do you want to claim any other New York credit?", "Leave out the credits for children, childcare and low income, the household credit, New York City’s school tax credit, and the credit for another state’s tax on pay when a W-2 shows that state, because we work those out. Examples are credits for college tuition, property tax or rent, another state’s tax on anything else, the care of your spouse or of anyone who isn’t on your list of dependents, or as a parent paying child support.")]
        has_other_credits: bool,
        /// Whether sales or use tax is due.
        #[ask("Did you buy anything for use in New York without paying New York sales tax?", "It could be online or in another state.")]
        owes_use_tax: bool,
        /// Everything paid directly for the year. Only matters if anything was paid directly.
        #[ask("How much New York State, New York City and Yonkers income tax did you pay directly for this year?", "Enter 0 if none. Include what your spouse paid if you file jointly, estimated payments (even one made the next January), any of last year’s New York refund that you applied to this year, and anything you paid when asking for more time to file.")]
        payments: Money,
        /// The county of the home at the end of the year. It only goes on the form.
        #[ask("In which New York county did you live on December 31?", "In New York City it is Bronx, Kings for Brooklyn, New York for Manhattan, Queens, or Richmond for Staten Island.")]
        county: String,
        /// The school district of the home at the end of the year. It only goes on the form.
        #[ask("What is the name of the public school district where you lived on December 31?", "Answer even if nobody in your home went to school.")]
        school_district: String,
        /// The number of that school district. It only goes on the form.
        #[ask("What is that school district’s code number?", "It is in the list on New York’s website.")]
        school_district_code: String,
        /// Whether the address on the return isn’t where they lived at the end of the year.
        #[ask("Did you live somewhere other than your mailing address on December 31?", "You may have moved since, or get your mail somewhere else.")]
        lived_elsewhere: bool,
        /// That home’s street address.
        #[ask("What was the street address of the New York home where you lived on December 31, without the apartment number?")]
        home_street: String,
        /// Its apartment number, if there is one.
        #[ask("What was the apartment number of that New York home, if it had one?")]
        home_apartment: String,
        /// Its city, village or post office.
        #[ask("Which city, village or post office was that New York home in?")]
        home_city: String,
        /// Its ZIP code.
        #[ask("What was the ZIP code of that New York home?")]
        home_zip_code: String,
    }
}

codes! {
    /// How much of the year someone was a New York City resident.
    CityResidence { AllYear, PartOfYear, No }
}

facts! {
    facts.new_york_person, scope = Person {
        /// How much of the year they were a New York City resident.
        #[ask("Was New York City your permanent home?", "It is the Bronx, Brooklyn, Manhattan, Queens and Staten Island. It counts even if you were away from it for some of the year.")]
        city_residence: CityResidence,
        /// Whether there was somewhere for them to live in the city. Only matters to people whose
        /// permanent home was somewhere else.
        #[ask("Did you have living quarters in New York City at any time in the year?", "Count an apartment, a house or anything else that you had or could use, including a place that family or an employer kept mainly for you, even if you never stayed there.")]
        has_city_living_quarters: bool,
        /// The days they were in the city. Only matters if anyone on the return had living quarters
        /// there.
        #[ask("On how many days were you in New York City for any reason?", "Count any part of a day, but not days when you only went through it to catch a plane, train or bus.")]
        days_in_city: u32,
        /// Whether they had anything to do with Yonkers.
        #[ask("Did you live or work in Yonkers, or have the use of living quarters there, at any time in the year?")]
        had_yonkers_ties: bool,
        /// Whether their own business worked in or near New York City. Only matters when it earned
        /// enough for the commuter tax.
        // Instructions for Form IT-201, lines 54a through 54e.
        #[ask("Did you do any of your work for yourself in New York City, or in Dutchess, Nassau, Orange, Putnam, Rockland, Suffolk or Westchester County?")]
        self_employed_near_city: bool,
    }
}
