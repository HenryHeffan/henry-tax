//! Sales of stock, funds and other investments, as on Form 1099-B.

use crate::engine::{EntityId, Money, list};

list! {
    /// Sales through one broker. Use one for each Form 1099-B, with its totals.
    #[ask("Have you listed every broker you sold investments through?")]
    facts.broker_forms, belongs_to = owner {
        /// Whose sales they are.
        #[ask("Whose sales are these?")]
        owner: EntityId,
        /// Whether the form itself shows that a sale needs Form 8949.
        // Instructions for Schedule D, Lines 1a and 8a. A short sale goes on Form 8949 too.
        #[ask("Does this form show anything that needs more than its totals?", "Say yes if any sale has an amount for a wash sale (box 1g) or market discount (box 1f); if the form says the cost wasn’t reported to the IRS (box 12 isn’t checked, or box 5 is); if box 2 says “Ordinary”; if box 3 or box 7 is checked; or if there is anything in boxes 8 to 11 or 13. Also say yes for a short sale, or if a cost or a date is wrong or missing.")]
        needs_form_8949: bool,
        /// Whether a sale needs Form 8949 for a reason that the form may not show.
        // Instructions for Schedule D, Wash Sales; for Form 8949, columns (b), (e), (f) and (g).
        #[ask("Do any of these apply to what you sold?", "Say yes if you sold any of these: stock you got through a job, such as from an RSU, a stock option or an employee purchase plan; anything you inherited or were given; collectibles, such as gold or art; crypto; or small-business stock. Also say yes if you sold something at a loss and you or your spouse bought the same thing within 30 days before or after, in any account, including an IRA; if you sold at a loss to family; or if you paid selling costs that the form leaves out.")]
        has_special_sales: bool,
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
