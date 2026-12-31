# To do

What to work on next, most useful first. The order is a suggestion.

Add something when you find it, and remove it in the same change that finishes it. What the app can't handle yet is declared with `unsupported!` in each `gaps.rs`, so this list only has what we plan to do.

## Next

1. **Massachusetts tax withheld from interest and dividends.** The amount is already asked for (box 17 of Form 1099-INT, box 16 of Form 1099-DIV), but not which state it was for. Ask for that, and the payer's number for Schedule 62-WH, only when the box isn't blank. New York keeps stopping: its instructions for Form IT-201, lines 72 to 74, list Forms W-2, 1099-R, 1099-G and W-2G, and don't say what to do with these.
2. **Dependents, beyond the first version.** For married couples and unmarried parents, their own children who lived with them all year work on the federal, Massachusetts and New York returns. Shared custody, children there for part of the year, other relatives and childcare costs still stop.
3. **The 2025 deductions for tips, overtime and car loan interest.** Schedule 1-A is already filled in for the senior deduction.
4. **IRA contributions,** then HSAs. The only adjustments to income so far are student loan interest and the penalty for early withdrawals.

## Massachusetts

- With more than 10 dependents, Schedule DI needs a statement that lists the rest. We stop.
- A head of household who let the other parent claim a child should fill in the "Custodial parent" oval on Form 1. We don't mention it. It changes no amount.
- The sources disagree about whether the family credit covers a disabled child of 13 or older who can care for themselves. We stop if the federal return shows that they are disabled. Nobody asks about that from 13 to 18, or for a student under 24. TIR 24-4 may answer it, but we couldn't find it on mass.gov.
- The 4% surtax on high incomes.
- Health insurance for only part of the year, and more than one kind of insurance.

## New York

- From 2025, the instructions for Form IT-213 and the law only name children who are citizens or nationals, or who have an ITIN. The state's website only asks for a number. We stop for a child with a Social Security number who is neither.
- Until 2024, line 2 of Form IT-213 asks whether a federal credit for the children was claimed. We stop when that credit came to $0 and the answer changes New York's credit.
- In 2025, line 36 of Form IT-201 has room for less than $10,000, so a family with ten or more dependents can't get the form.
- With more than six children for the child credit, or seven dependents, the person has to fill in Form IT-213-ATT or a separate sheet by hand.

## Later

- Georgia, the third state in the spec.
- 2026, once its final forms are out.

## Small things

- On Form 1040 for 2023 and 2024, someone who can't get the earned income credit because of their number, or because they are someone else's qualifying child, should write "No" beside line 27. It changes no tax.
- When no child has a valid number, Schedule EIC lists up to three of them. Its instructions only ask for the first.
- A parent whose Social Security number or ITIN came after the return was due can't get the credits for children. The return stops, but it could leave them out instead.
- Form 1040 has room for four dependents. The person has to write a page for the rest by hand.
- The earned income credit after the IRS has refused it before, which may need Form 8862.
- The breakdown pages for government bond income (Form IT-201 line 28, Schedule B line 6a) can leave out a part that rounds to zero.
- Schedule 62-WH, line 15a, has to be added up by hand when there are more than four 1099s.
