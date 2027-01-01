//! Businesses that someone runs for themselves, as on Schedule C.

use crate::engine::{Date, EntityId, Money, codes, list};

codes! {
    /// What a business cost was for.
    BusinessCostKind {
        Advertising, Commissions, ContractLabor, Insurance, Professional, Office, Supplies, Taxes,
        Travel, Meals, Utilities, EquipmentRent, Rent, Repairs, Interest, SomethingElse,
    }
}

list! {
    /// One business, with its totals for the year.
    #[ask("Have you listed every business or kind of work that you do for yourself?")]
    facts.businesses, belongs_to = owner {
        /// Who runs it.
        #[ask("Whose business is it?")]
        owner: EntityId,
        /// What it does.
        // Schedule C (Form 1040), line A. The lines after it are B, C, D, E, H, I and J.
        #[ask("What kind of work is it?", "Say what you do or sell, and for whom, such as “graphic design for small businesses” or “delivering food for an app”.")]
        work: String,
        /// The six-digit code for that kind of work.
        #[ask("What is the six-digit code for this kind of work?", "Find it in the list at the end of the IRS instructions for Schedule C. For work that isn’t in it, use 999999.")]
        code: String,
        /// Its name, if it has one of its own.
        #[ask("What is the business called, if it has a name of its own?", "Leave this empty if you work under your own name.")]
        name: String,
        /// Its employer identification number, if it has one.
        #[ask("What is the business’s employer identification number (EIN), if it has one?", "Leave this empty if you don’t have one. Don’t enter your Social Security number, or a number from a 1099 that someone sent you.")]
        ein: String,
        /// Its street address, if it isn't the owner's home.
        #[ask("What is the street address of the business, if it isn’t your home?", "Leave this empty if you work from home.")]
        street: String,
        /// The city, state and ZIP code of that address.
        #[ask("Which city, state and ZIP code is that in?", "Such as Albany, NY 12207. Leave this empty if you work from home.")]
        city: String,
        /// Whether it began in this year.
        #[ask("Did you start this business during the year?", "Say yes too if you started it again after a break, and had no Schedule C for it last year.")]
        started_this_year: bool,
        /// Whether it paid anyone enough to have to send them a Form 1099.
        #[ask("Did the business pay anyone in a way that you must report on a Form 1099?", "The usual case is $600 or more in the year to someone who isn’t your employee, such as a contractor, or for rent. It doesn’t count if you paid by card or through an app such as PayPal.")]
        must_send_1099s: bool,
        /// Whether those forms were or will be sent. Only matters if there are any.
        #[ask("Did you send those Forms 1099, or will you?")]
        sends_1099s: bool,
        /// Everything the business was paid, before costs.
        // Schedule C (Form 1040), line 1.
        #[ask("How much was the business paid during the year, before any costs?", "Count everything: what is on a 1099-NEC or 1099-K, and cash, checks and app payments that aren’t on any form. Don’t take off the fees that an app or a card company kept. List those as costs.")]
        receipts: Money,
        /// Whether the business has something that we can't handle.
        // Schedule C (Form 1040), lines 2, 4, 6, 9, 13, 26, 30, F and G; Instructions for Schedule SE.
        #[ask("Does any of these apply to this business?", "Say yes if you: run it with your spouse or anyone else; made things or bought them to sell; gave refunds to customers; had employees; used equipment that has to be written off over several years; paid costs before the business opened; count income when it is earned and not when it is paid; had losses in earlier years that you couldn’t use; had tax withheld on a 1099; or drive long distances under federal limits on hours, which changes how meals count. Also say yes if you don’t work in it regularly, or if it is farming, fishing, work as a notary or as a member of the clergy, renting out property, care for someone in your home that Medicaid pays for, or a marijuana business of any kind. Before 2025, also say yes if you deduct costs of research, or of creating or improving your own product, app or software, even if you paid someone else to develop it. Ready-made software and subscriptions don’t count, and neither does work for clients who own the result and pay you whether or not it succeeds.")]
        // Marijuana: IRC section 280E, as in the Massachusetts Form 1 Instructions, Schedule C, line 26. Research
        // before 2025: IRS Rev. Proc. 2025-28, section 3.03, and Notice 2023-63, section 6.04, for contractors.
        is_unusual: bool,
        /// Whether a car was driven for the business.
        #[ask("Did you drive your own car for this business?", "Say no if you don’t want to deduct it. Driving between home and a regular place of work doesn’t count, unless your home is the main place of this business and you deduct a part of it for this business.")]
        has_car_costs: bool,
        /// Whether the standard rate for each mile may not be all there is to deduct, or not be allowed.
        // Instructions for Schedule C (Form 1040), line 9.
        #[ask("Does any of these apply to your car?", "Say yes if you: used more than one car for the business; want to deduct what the car really cost instead of the rate for each mile, or interest on a loan for it; or deducted its real costs or depreciation in an earlier year.")]
        has_unusual_car: bool,
        /// Parking fees and tolls on business trips.
        // Instructions for Schedule C (Form 1040), line 9.
        #[ask("How much did you pay for parking and tolls on business trips?", "If a trip was for more than one business of yours, count it only once.")]
        parking_and_tolls: Money,
        /// Miles driven for the business.
        // Schedule C (Form 1040), line 44a.
        #[ask("How many miles did you drive for the business during the year?", "Use your records. The IRS can ask for them. If a trip was for more than one business of yours, count each mile for only one.")]
        business_miles: u32,
        /// Miles between home and a regular place of work.
        // Schedule C (Form 1040), line 44b.
        #[ask("How many miles did you drive the same car between home and a regular place of work?", "Enter 0 if you have no regular place of work, or if your home is the main place of this business and you deduct a part of it for this business. Then those miles are for the business.")]
        commuting_miles: u32,
        /// All other miles.
        // Schedule C (Form 1040), line 44c.
        #[ask("How many other miles did you drive that car during the year?", "Count personal trips, and any for another business of yours.")]
        other_miles: u32,
        /// When the car was first used for the business.
        // Schedule C (Form 1040), line 43. The lines after it are 45, 46, 47a and 47b.
        #[ask("When did you start using this car for the business?")]
        car_first_used: Date,
        /// Whether the car could be used privately.
        #[ask("Could you use this car for yourself when you weren’t working?")]
        car_used_privately: bool,
        /// Whether there is another car for private use.
        #[ask("Do you or your spouse have another car for private use?")]
        has_another_car: bool,
        /// Whether there are records of the miles.
        #[ask("Do you have evidence for the miles you entered?", "Such as a mileage log, an app or a calendar. Without any, the IRS can refuse the deduction.")]
        has_mileage_records: bool,
        /// Whether those records are written. Only matters if there are any.
        #[ask("Is that evidence written down?", "Records on a phone or computer count.")]
        mileage_records_are_written: bool,
        /// Whether to deduct part of the home.
        // Publication 587, Qualifying for a Deduction; Instructions for Schedule C (Form 1040), line 30.
        #[ask("Do you want to deduct a part of your home that you use for this business?", "You can if you use that part regularly, and only for work that you do for yourself, and it is one of these: your main place of business; where you do its paperwork, if you don’t do much of that at any other fixed place; where you regularly meet clients in person; or a separate building. We use the simplified method: $5 for each square foot, up to 300. It is instead of the real costs, such as rent or utilities.")]
        uses_home_office: bool,
        /// Whether the simplified method needs a worksheet that we don't have, or isn't wanted.
        // Instructions for Schedule C (Form 1040), line 30, and the Simplified Method Worksheet.
        #[ask("Does any of these apply to your home office?", "Say yes if you: are filing this return after it was due, counting any extra time you asked for, because the simplified method is only for a return filed on time; used it for less than the whole calendar year, such as because the business started or you moved, or its size changed; used more than one home for the business; earned some of its money at another place of business, such as a shop or a rented office; want to deduct its real costs instead (Form 8829); share the space with someone who deducts it for their own business, even your spouse; or use it for daycare, or to store what you sell.")]
        has_unusual_home_office: bool,
        /// The size of that part.
        // Schedule C (Form 1040), line 30(b).
        #[ask("How many square feet of your home do you use for this business, and for nothing personal?", "Multiply its length by its width in feet. Enter all of it, even if it is over 300.")]
        office_square_feet: u32,
        /// The size of the whole home. The form asks, and Massachusetts for someone who rents.
        // Schedule C (Form 1040), line 30(a).
        #[ask("How many square feet is your whole home?", "Your lease, property tax bill or a listing may say.")]
        home_square_feet: u32,
        /// What the business cost to run, by kind.
        #[ask("Have you listed every cost of this business?")]
        costs: {
            /// What it was for.
            #[ask("What was this cost for?")]
            kind: BusinessCostKind,
            /// What exactly, for a cost of any other kind.
            // Schedule C (Form 1040), Part V.
            #[ask("What was it?", "A few words, such as “software” or “bank fees”.")]
            what: String,
            /// How much it was.
            #[ask("How much did it cost during the year?", "For meals, enter the whole cost. We take the half that counts. If it was for more than one business of yours, split it between them. Leave out anything personal, what you spent on a car, and what your home itself costs, such as rent, heat and electricity.")]
            amount: Money,
        },
    }
}
