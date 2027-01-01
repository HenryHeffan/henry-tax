//! Tax that a state other than home charged on pay. Each state with a credit for it asks the same.

use super::State;
use crate::engine::{Money, Return, facts};

facts! {
    facts.other_state, scope = Return {
        /// Whether another state charged tax on pay. Only matters if a W-2 shows another state.
        // Instructions for Form IT-112-R, line 24; Form 1 Instructions, line 30.
        #[ask("Did another state charge you income tax on your pay this year?", "One of your W-2s shows another state. If you file jointly, count your spouse’s pay too. Find out what that state charges before you go on, usually by working out its return for nonresidents, which we can’t do for you. Say no if it has no tax on pay, or if its return comes to no tax after credits. Tax taken from your pay doesn’t count by itself, because you may get it all back by filing there. If you live in Massachusetts, also say yes if Temporary Disability Insurance (TDI) for Rhode Island was taken from your pay.")]
        charged_tax: bool,
        /// Which state that was.
        #[ask("Which state was that?")]
        state: State,
        /// The pay that it taxed, as the federal return counts pay.
        // Instructions for Form IT-112-R, lines 1 through 18, column B.
        #[ask("How much of your pay did that state tax?", "Go by box 1 of your W-2s, because states can count pay differently in box 16. If all of a job was taxed there, it is all of box 1. If only some of your work was, count only the pay for that work. If you file jointly, add your spouse’s pay that was taxed there.")]
        pay: Money,
        /// The federal adjustments to income that it allowed too. Only matters if there are any.
        // Instructions for Form IT-112-R, column B.
        #[ask("How much of the adjustments on your federal return did that state take off your pay?", "These are the deductions on Schedule 1, such as for an IRA or student loan interest. Count only the part that the other state’s return takes off the pay it taxed. Enter 0 if it took off none.")]
        adjustments: Money,
        /// The tax on its return.
        // Instructions for Form IT-112-R, line 24.
        #[ask("How much income tax did that state charge you?", "Use the tax on its return after credits, not what was taken from your pay or what you still had to pay. Leave out sales or use tax, penalties and interest. If you file jointly here but you each filed there, add both.")]
        tax: Money,
        /// The tax on its return before credits, which Massachusetts asks for instead.
        // Form 1 Instructions, line 30 worksheet, line 8; Schedule OJC.
        #[ask("How much income tax did that state charge on your pay from there, before credits?", "Massachusetts goes by this amount. Many states first work out the tax on all of your income, then charge nonresidents only a share of it. Use that share, even if the return takes off the rest as a credit for nonresidents. On New York’s Form IT-203 it is on line 45. Don’t take off any other credits, tax taken from your pay or payments. Leave out tax for a city or county, sales or use tax, penalties and interest. If you file jointly here but you each filed there, add both. If the state is Rhode Island, add the Temporary Disability Insurance (TDI) taken from your pay.")]
        tax_before_credits: Money,
        /// What was paid toward it before its return was filed.
        // Instructions for Form IT-112-R, line 35.
        #[ask("How much of that state’s income tax was already paid before you filed there?", "Add what was taken from your pay for that state, in box 17 of your W-2s, and any estimated payments that you made to it. Leave out what you paid with its return.")]
        already_paid: Money,
        /// Whether the credit needs more than the simplest part of its form.
        // Instructions for Form IT-112-R, general instructions, Taxpayers with dual residency status, and
        // lines 1 through 24.
        #[ask("Does any of these apply to tax you paid elsewhere?", "More than one state charged you income tax. You live in New York, and a city or county in another state charged you too. You paid income tax to a province of Canada. The other state taxed something from there besides pay, such as rent or a business. (Listing all of your income to work out your share doesn’t count.) It taxed part of your pay that isn’t in box 1 of your W-2, such as money put into a 403(b) plan. It counted you as a resident. It taxed you for days when you worked in your home state.")]
        is_unusual: bool,
    }
}
