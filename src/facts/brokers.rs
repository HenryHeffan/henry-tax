//! Sales of stock, funds and other investments, as on Form 1099-B.

use crate::engine::{EntityId, Money, list};

list! {
    /// Sales through one broker. Use one for each Form 1099-B, with its totals.
    #[ask("Have you listed every broker you sold investments through?")]
    facts.broker_forms, belongs_to = owner {
        /// Whose sales they are.
        #[ask("Whose sales are these?")]
        owner: EntityId,
        /// Whether any sale needs Form 8949.
        // Instructions for Schedule D, Lines 1a and 8a.
        #[ask("Does anything on this form need more than its totals?", "Say yes if any sale has an amount for a wash sale (box 1g) or market discount (box 1f), if the form says the cost wasn’t reported to the IRS (box 12 isn’t checked, or box 5 is), or if box 2 says “Ordinary”, box 3 or box 7 is checked, or there is anything in boxes 8 to 11 or 13. Also say yes if a cost is wrong or missing, or if you sold crypto, collectibles such as gold or art, or stock from an employer whose cost leaves out what was already taxed as pay.")]
        needs_form_8949: bool,
        /// Proceeds of short-term sales, added up.
        #[paper("1d")]
        short_proceeds: Money,
        /// Cost of the same sales, added up.
        #[paper("1e")]
        short_cost: Money,
        /// Proceeds of long-term sales, added up.
        #[paper("1d")]
        long_proceeds: Money,
        /// Cost of the same long-term sales, added up.
        #[paper("1e")]
        long_cost: Money,
        /// Federal income tax withheld.
        #[paper("4")]
        federal_withheld: Money,
        /// State tax withheld.
        #[paper("16")]
        state_withheld: Money,
    }
}
