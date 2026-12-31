# To do

What to work on next, most useful first. The order is a suggestion.

Add something when you find it, and remove it in the same change that finishes it. What the app can't handle yet is declared with `unsupported!` in each `gaps.rs`, so this list only has what we plan to do.

## Next

1. **Massachusetts tax withheld from interest and dividends.** The amount is already asked for (box 17 of Form 1099-INT, box 16 of Form 1099-DIV), but not which state it was for. Ask for that, and the payer's number for Schedule 62-WH, only when the box isn't blank. New York keeps stopping: its instructions for Form IT-201, lines 72 to 74, list Forms W-2, 1099-R, 1099-G and W-2G, and don't say what to do with these.
2. **Dependents.** The largest gap, because anyone with children is stopped. It covers the child tax credit, head of household, the earned income credit with children, and the states' versions. Agree on how much to support before starting.
3. **The 2025 deductions for tips, overtime and car loan interest.** Schedule 1-A is already filled in for the senior deduction.
4. **IRA contributions,** then HSAs. The only adjustments to income so far are student loan interest and the penalty for early withdrawals.

## Massachusetts

- The 4% surtax on high incomes.
- Health insurance for only part of the year, and more than one kind of insurance.

## Later

- Georgia, the third state in the spec.
- 2026, once its final forms are out.

## Small things

- The earned income credit after the IRS has refused it before, which may need Form 8862.
- The breakdown pages for government bond income (Form IT-201 line 28, Schedule B line 6a) can leave out a part that rounds to zero.
- Schedule 62-WH, line 15a, has to be added up by hand when there are more than four 1099s.
