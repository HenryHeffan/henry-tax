//! Businesses that someone runs for themselves, as on Schedule C.

use crate::engine::{EntityId, Money, codes, list};

codes! {
    /// What a business cost was for.
    BusinessCostKind {
        Advertising, Commissions, ContractLabor, Insurance, Professional, Office, Supplies, Taxes,
        Travel, Meals, Utilities, SomethingElse,
    }
}

list! {
    /// One business, with its totals for the year.
    #[ask("Have you listed every business or kind of work that you do for yourself?")]
    facts.businesses, belongs_to = owner {
        /// Who runs it.
        #[ask("Whose business is it?")]
        owner: EntityId,
        /// Everything the business was paid, before costs.
        // Schedule C (Form 1040), line 1.
        #[ask("How much was the business paid during the year, before any costs?", "Count everything: what is on a 1099-NEC or 1099-K, and cash, checks and app payments that aren’t on any form. Don’t take off the fees that an app or a card company kept. List those as costs.")]
        receipts: Money,
        /// Whether the business has something that we can't handle.
        // Schedule C (Form 1040), lines 2, 4, 6, 9, 13, 26, 30, F and G; Instructions for Schedule SE.
        #[ask("Does any of these apply to this business?", "Say yes if it: made things or bought them to sell; gave refunds to customers; had employees; used equipment that has to be written off over several years; used part of your home that you want to deduct; used more than one car, or a car whose real costs you want to deduct instead of the rate for each mile; counts income when it is earned and not when it is paid; had losses in earlier years that you couldn’t use; or had tax withheld on a 1099. Also say yes if you don’t work in it regularly, or if it is farming, fishing, work as a notary or as a member of the clergy, or renting out property.")]
        is_unusual: bool,
        /// Whether a car was driven for the business.
        #[ask("Did you drive your own car for this business?", "Say no if you don’t want to deduct it. Driving between home and a regular place of work doesn’t count.")]
        has_car_costs: bool,
        /// Parking fees and tolls on business trips.
        // Instructions for Schedule C (Form 1040), line 9.
        #[ask("How much did you pay for parking and tolls on business trips?")]
        parking_and_tolls: Money,
        /// Miles driven for the business.
        // Schedule C (Form 1040), line 44a.
        #[ask("How many miles did you drive for the business during the year?", "Use your records. The IRS can ask for them.")]
        business_miles: u32,
        /// Miles between home and a regular place of work.
        // Schedule C (Form 1040), line 44b.
        #[ask("How many miles did you drive the same car between home and a regular place of work?", "Enter 0 if you work from home or have no regular place of work.")]
        commuting_miles: u32,
        /// All other miles.
        // Schedule C (Form 1040), line 44c.
        #[ask("How many other miles did you drive that car during the year?")]
        other_miles: u32,
        /// What the business cost to run, by kind.
        #[ask("Have you listed every cost of this business?")]
        costs: {
            /// What it was for.
            #[ask("What was this cost for?")]
            kind: BusinessCostKind,
            /// How much it was.
            #[ask("How much did it cost during the year?", "For meals, enter the whole cost. We take the half that counts. Leave out anything personal, and what you spent on a car.")]
            amount: Money,
        },
    }
}
