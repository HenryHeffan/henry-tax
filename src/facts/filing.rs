//! How a return is filed, who is on it, and what else is going on.

use crate::engine::{Date, Money, Person, Return, choice, codes, facts};

choice! {
    /// How the return is filed.
    #[ask("What is your filing status?", "Single means that on December 31 you were never married, divorced (the divorce had to be final by then), legally separated by a court, or widowed before this tax year and not remarried. Head of household is for someone in that position who also paid for more than half of the home that they shared with their child or another relative they support, or of the home of a parent they support.")]
    facts.filing_status, scope = Return {
        Single, MarriedJoint, MarriedSeparate, HeadOfHousehold, SurvivingSpouse,
    }
}

choice! {
    /// The deduction on the federal return. Only matters when a state gives more to someone who itemizes
    /// and the standard deduction is larger. Everyone else gets the larger one.
    #[ask("Which deduction do you want on your federal return?", "Your standard deduction is larger, but Massachusetts takes off medical costs only if you itemize on your federal return.")]
    facts.federal_deduction, scope = Return { Standard, Itemized }
}

facts! {
    facts, scope = Return {
        /// Whether a filer died before the end of the year. It changes who signs, and
        /// can change whether they count as 65.
        #[ask("Is this return for someone who died before the end of the year?", "Only you count here, and your spouse if you file jointly. Say no if it was a child or anyone else you list as a dependent.")]
        someone_died: bool,
        /// Whether anyone might be a dependent on this return.
        #[ask("Did a child live with you, or do you support a child or anyone else who might be your dependent?")]
        has_dependents: bool,
        /// Whether there is income other than wages on a W-2, interest, dividends, retirement payments,
        /// Social Security and unemployment.
        // A scholarship is taxable when it pays for room, board or travel (Form 1040 instructions,
        // Schedule 1, line 8r), which people often don't expect.
        #[ask("Did you have any other income?", "Examples are money from a hobby or a one-time job, selling a home or anything else that isn’t on a 1099-B, shares that became worthless, a loan that was never paid back, tips or wages not on a W-2, pay for work you did while in prison even if it is on a W-2, railroad retirement payments, rent, prizes, income from Puerto Rico or abroad even if it isn’t taxed (but interest and dividends go on their own screens), a scholarship or stipend that paid for more than tuition and course costs, a state tax refund after itemizing (even if you applied it to this year’s tax instead of getting it), or your share of a partnership’s or trust’s income.")]
        has_other_income: bool,
        /// Whether anyone worked for themselves.
        // Schedule C (Form 1040) and its instructions, line 1.
        #[ask("Did you do any work for yourself?", "This is self-employment: freelance or contract work, driving or delivering for an app, selling a service, or running a business alone, even if it was small or you were only paid in cash. It doesn’t count if it was a hobby, or one job that you don’t plan to do again. You usually get a 1099-NEC or 1099-K for it, or no form at all. It doesn’t count if it was paid on a W-2.")]
        has_self_employment: bool,
        /// Whether anyone has deductions for the self-employed that we can't work out. Only matters with
        /// a business.
        // Schedule 1 (Form 1040), lines 16 and 17.
        #[ask("Did you pay for your own health insurance, or put money into a retirement plan for the self-employed?", "Such as a SEP, a SIMPLE IRA or a solo 401(k). Say no if you don’t want to deduct it.")]
        has_self_employed_deductions: bool,
        /// Whether customers tipped someone in their own business, for the deduction that started in 2025.
        // Schedule 1-A (Form 1040), line 5.
        #[ask("Did customers of your own work give you tips?", "Tips by card or through an app count too.")]
        has_business_tips: bool,
        /// Whether a business lost money in an earlier year, and the loss still counts against the
        /// deduction for business income. Only matters with a business.
        // Form 8995, line 3.
        #[ask("Is a business loss left over on last year’s Form 8995 or 8995-A?", "It is on line 16 of Form 8995. Say no if you didn’t have a business loss before.")]
        has_business_loss_carryover: bool,
        /// Whether losses on investments are left from earlier years.
        // Instructions for Schedule D, Capital Loss Carryover Worksheet.
        #[ask("Do you have losses on investments left over from last year?", "You do if line 16 of last year’s Schedule D shows a bigger loss than line 21. You can also have some left if line 21 shows a loss and your taxable income was zero.")]
        has_capital_loss_carryover: bool,
        /// Short-term losses from earlier years, as a positive amount. Only matters if there are any.
        // Capital Loss Carryover Worksheet, line 8.
        #[ask("How much short-term loss is left over from last year?", "Line 8 of the Capital Loss Carryover Worksheet, in this year’s instructions for Schedule D. Enter it without a minus sign, or 0 if there is none. If last year’s return was a joint one and this year’s isn’t with the same person, count only what came from your own losses.")]
        short_loss_carryover: Money,
        /// Long-term losses from earlier years, as a positive amount. Only matters if there are any.
        // Capital Loss Carryover Worksheet, line 13.
        #[ask("How much long-term loss is left over from last year?", "Line 13 of the same worksheet. Enter it without a minus sign, or 0 if there is none. Again, count only your own losses if last year’s return was with someone else.")]
        long_loss_carryover: Money,
        /// Whether anyone had anything to do with a qualified opportunity fund. Only matters with Schedule D.
        // Schedule D, the question above Part I. Holding one needs Form 8997, and putting a gain into one
        // needs Form 8949.
        #[ask("Did you have an investment in a qualified opportunity fund at any time in the year, or put money from a sale into one?", "These are funds that invest in certain low-income areas and let people put off tax on a gain. It counts if you sold it or gave it up during the year.")]
        had_opportunity_fund: bool,
        /// Whether there was anything to report about digital assets.
        #[ask("Did you get, sell, trade, spend or give away any digital assets, such as crypto or NFTs?", "It counts if you got any as payment for work or for something you sold, as a reward or award, or from mining, staking, a fork or anything similar, or if you disposed of any in any other way, or of a financial interest in any. Buying them with real money, holding them, or moving them between your own accounts doesn’t count.")]
        had_digital_assets: bool,
        /// Whether there are adjustments to income.
        #[ask("Do you want to deduct anything else that adjusts income?", "Examples are teacher expenses, moving costs in the armed forces, or unemployment from an earlier year that you paid back. IRA and HSA contributions, student loan interest and the penalty for taking savings out early don’t count, because we ask about them elsewhere.")]
        has_adjustments: bool,
        /// Whether anyone put money into an IRA of either kind for the year.
        #[ask("Did you put money into an IRA for this year?", "Traditional and Roth IRAs both count. Money you put in during the year counts, unless you said that it was for the year before. So does money you put in after the year ended, by the April due date, if you told the IRA that it was for this year. A plan at work and money moved from another plan don’t count.")]
        put_money_in_ira: bool,
        /// Whether money went into or out of a health savings account.
        #[ask("Did you use a health savings account (HSA)?", "It counts if you, your employer or anyone else put money in for this year, or if you took any out. It also counts if you put in too much in an earlier year and left it there, or once put in the full amount for a year without having the plan all year and stopped having it this year. Code W in box 12 of a W-2 means that money went in through your job. An FSA or HRA is something else.")]
        had_hsa: bool,
        /// Whether anyone got tips at work, for the deduction that started in 2025.
        #[ask("Did you get tips at work?")]
        had_tips: bool,
        /// Whether anyone was paid for overtime, for the deduction that started in 2025.
        #[ask("Were you paid extra for working overtime?")]
        had_overtime: bool,
        /// Whether anyone paid interest on a car loan that might count, for the deduction that started
        /// in 2025.
        #[ask("Did you pay interest on a loan for a new car, truck or motorcycle that you bought after 2024?")]
        paid_car_loan_interest: bool,
        /// Whether anyone was paid to look after a dependent, for the credit for that. Only matters with
        /// dependents.
        #[ask("Did you pay someone to look after a child under 13, or a dependent who can’t care for themselves, so that you could work or look for work?", "Say yes if an employer’s plan, such as a dependent care FSA, paid for any of it. If you file jointly, it only counts if both of you worked, looked for work, studied full-time or were disabled.")]
        paid_for_care: bool,
        /// Whether the credit needs more than the main part of its form.
        // Instructions for Form 2441, Qualifying Person(s), lines 4, 5 and 9b.
        #[ask("Does any of these apply to the care you paid for?", "Your spouse, or anyone of 13 or older who lived with you for more than half of the year, couldn’t dress, wash or feed themselves or needed constant attention, even if their care cost nothing. For someone who was born or died this year, count only the time they were alive. Some of the care was for your spouse, or for a child or adult who isn’t on your list of dependents. You couldn’t care for yourself, or you or your spouse were a full-time student during any part of five months. You paid this year for care that was given last year, or want to count care given this year that you paid for in an earlier year. Or someone you paid won’t give you their Social Security number, ITIN or EIN.")]
        has_unusual_care: bool,
        /// What the care given in the year cost, with what an employer's plan paid. Only matters with
        /// benefits in box 10 of a W-2.
        // Form 2441, line 16.
        #[ask("What did all the childcare this year cost, including what your employer’s plan paid?", "Box 10 of a W-2 has childcare benefits, such as money from a dependent care FSA, so we need the full cost. Count care for the children on your list of dependents, while they were under 13, that was given this year so that you could work, whoever paid for it and whenever they did. Leave out kindergarten and later grades, overnight camp, summer school and tutoring; meals, clothes and outings that were charged separately; anything you list as a medical cost; what a government agency paid; and anything paid to your spouse, the child’s parent, your dependent, or a child of yours who was under 19 at the end of the year.")]
        care_costs_incurred: Money,
        /// Whether the benefits need more than the simplest part of the form.
        // Instructions for Form 2441, line 1, columns (a) and (b), and lines 12 to 14 and 21.
        #[ask("Does any of these apply to the childcare benefits in box 10 of a W-2?", "You lost some of the money because you didn’t use it in time, or you can still use some of it next year. You used money this year that was left over from last year. Box 10 has more than your plan allows for a year, or some of it is in box 1 too. Or your employer gave the care itself, such as at work, or hired the person who gave it.")]
        has_unusual_care_benefits: bool,
        /// Whether anyone's college or other study was paid for, for the credits for that.
        // Instructions for Form 8863, Who Can Claim an Education Credit.
        #[ask("Did anyone pay for college or job training after high school this year, for you or someone on your return?", "It counts for you, your spouse if you file jointly, and your dependents, whoever paid and even if a loan did. The school must be one that can take part in US student aid programs, as nearly all colleges and trade schools can. Say no if scholarships or an employer paid for all of it, including books.")]
        paid_for_college: bool,
        /// Whether the credits for study need more than the main part of the form.
        // Instructions for Form 8863, Who Cannot Claim a Credit, Form 8862 may be required, and Ban on
        // claiming the American opportunity credit.
        #[ask("Does any of these apply to the credits for college costs?", "The IRS reduced or refused your American opportunity credit before, and you haven’t filed Form 8862 and got it since (a math or clerical error doesn’t count). The IRS barred you from claiming it for 2 or 10 years, and that isn’t over. You or your spouse were a nonresident alien for part of the year. You or your spouse had no Social Security number or ITIN on the day this return was due, counting any extension, and hadn’t applied for an ITIN by then. You got a refund or tax-free help this year for costs that gave you a credit in an earlier year. If you file jointly, it counts if it happened to either of you.")]
        has_unusual_education: bool,
        /// Whether a student is on the list twice. Only matters if there are several.
        // Form 8863, Part III, is for each student, and one student's schools share it.
        #[ask("Is any student on your list more than once?", "Each student can only be there once, even if they studied at two schools.")]
        lists_student_twice: bool,
        /// Whether a young filer can't have part of the American opportunity credit refunded. Only
        /// matters for someone under 24 who files alone and gets that credit.
        // Instructions for Form 8863, line 7, conditions 1 and 2.
        #[ask("Was a parent of yours alive at the end of the year, while you were under 18 or paid for less than half of your own support by working?", "Say yes only if a parent was alive and one of these fits your age at the end of the year. Under 18: say yes. 18: say yes if what you earned from work was less than half of what your support cost. 19 to 23: the same, but only if you were also a full-time student during any part of five months. Support is what anyone spent on your housing, food, clothing, medical care and education. If you were a full-time student, leave out scholarships.")]
        little_own_support: bool,
        /// What everyone on the return took out of retirement accounts lately. Only matters for the
        /// credit for saving.
        // Form 8880, line 4, and its instructions.
        #[ask("How much did you take out of retirement accounts, from two years before this tax year until this return is due?", "For a 2025 return, that is from January 1, 2023, until the day in 2026 when it is due, including any extension. Add up everything paid to you from IRAs (Roth too), 401(k)s, pensions and other plans at work, and ABLE accounts, even if it wasn’t taxed. Monthly pension payments count, and so does what is on this year’s 1099-Rs. If you file jointly, count both of you. Leave out money moved to another retirement account, loans from a plan, a 457(b) plan of an employer that isn’t a government, money put in by mistake or taken back in time, military pensions, dividends from an employer’s stock plan, and an IRA inherited from anyone but a spouse. Enter 0 if there was none.")]
        savings_withdrawals: Money,
        /// Whether spouses filed jointly in each of those years. Only matters if they took some out.
        #[ask("Did you two file jointly for every year in which either of you took that money out?", "For money taken out after this tax year ended, say yes if you expect to file jointly for that year too.")]
        filed_jointly_when_withdrawn: bool,
        /// Whether there are credits to claim.
        #[ask("Do you want to claim any tax credit?", "Leave out the credits for children and other dependents, for their care, the earned income credit, the credits for college costs, and the credit for saving for retirement in an IRA or a plan at work, because we work those out. Examples are credits for the care of your spouse or of anyone who isn’t on your list of dependents, adoption, money put into an ABLE account, after-tax money that you chose to put into a plan at work (not Roth), being 65 or older or disabled with a low income, clean energy, a vehicle, or foreign tax that isn’t on a 1099-DIV.")]
        has_other_credits: bool,
        /// Whether a relative could count the filer as their child for the earned income credit. Only
        /// matters if the filer files alone and could get that credit.
        // Without a child, only someone disabled can be, because the credit starts at 25. A parent can be
        // younger (Form 1040 instructions, line 27, Step 3, question 6, and Step 4, question 5).
        #[ask("Did you live with a close relative in the US for more than half of the year, while you were under 19, a full-time student under 24 (during any part of five months), or permanently and totally disabled?", "Your age is the one at the end of the year, and it counts if you were disabled at any time in it. The relative can be your parent, stepparent, foster parent, brother, sister, half or step brother or sister, or any grandparent, great-grandparent, aunt, uncle, great-aunt or great-uncle. Unless you were disabled, they or the spouse they file jointly with must be older than you. Say no if that person doesn’t have to file a tax return for the year, and doesn’t file one or only files to get back tax that they paid in.")]
        is_anothers_qualifying_child: bool,
        /// Whether a child is missing from the list because someone else claims them. Their parent can
        /// still be a head of household, or get the earned income credit. Only matters if no child is
        /// listed or income is low.
        // Head of Household, Test 2, items 2 to 4, and line 27, Step 3, in the instructions for Form 1040.
        #[ask("Did a child of yours, or a grandchild, niece, nephew, brother or sister, live with you for more than half of the year, even though you haven’t listed them?", "Say yes even if they aren’t your dependent, for example because you signed Form 8332, someone else is claiming them, or more than half of their living costs were paid with their own money. Count stepchildren, foster children, stepbrothers, stepsisters, and the children and grandchildren of anyone named here. Leave out anyone of 19 or older, unless they were a full-time student under 24, or permanently and totally disabled. Leave out a child who isn’t your own if their parent lived with you too. If a child was born or died this year, count only the time they were alive.")]
        has_unlisted_child: bool,
        /// Whether the filer paid for most of their home. Only matters if they are unmarried and have a
        /// dependent.
        // Publication 501, Keeping Up a Home and Worksheet 1.
        #[ask("Did you pay more than half of what it cost to keep up your home during the year?", "Count rent, mortgage interest, property tax, insurance on the home, repairs, utilities and food eaten at home, whoever paid them. Leave out clothes, school, medical costs, vacations, life insurance and transportation. Money from TANF or similar help counts as paid by you, but money in the name of your child or relative, such as their Social Security, doesn’t.")]
        paid_over_half_of_home: bool,
        /// Whether a head of household was still married, or could be a surviving spouse, which gives a
        /// lower tax. Only matters for a head of household.
        #[ask("Were you still married on December 31, or did your spouse die during this tax year or the two years before it?", "You were still married if you lived apart, unless you had a final divorce or a court’s decree of legal separation by then. A divorce that wasn’t final yet doesn’t count. Say no if you have remarried and divorced since your spouse died.")]
        married_or_recently_widowed: bool,
        /// Whether anyone on the return got their own number too late for the credits for children. Only
        /// matters if they have dependents.
        #[ask("On the day this return was due, were you still without a Social Security number or an ITIN?", "Say yes if either of you was, if you file jointly. Count any extension you got, and say no if you had applied for an ITIN by then or if the day hasn’t come yet.")]
        had_late_number: bool,
        /// Whether the IRS refused a credit for a child before. Only matters if they could get one.
        #[ask("Has the IRS ever reduced or refused a credit you claimed for a child or other dependent?", "It counts if it happened to you or, if you file jointly, your spouse, for the child tax credit or the credit for other dependents. Say yes if the IRS barred you from claiming them for 2 or 10 years, whatever the reason. Otherwise, say no if it was only a math or clerical error, or if you have since filed Form 8862, got the credit and not been refused again.")]
        lost_child_credits: bool,
        /// Whether another state charged tax on pay. Only matters if a W-2 shows another state.
        // Instructions for Form IT-112-R, line 24; Form 1 Instructions, line 30.
        #[ask("Did any other state charge you income tax on your pay this year?", "One of your W-2s shows another state. If you file jointly, count your spouse’s pay too. Find out what each other state charges before you go on, usually by working out its return for nonresidents, which we can’t do for you yet. Say no if none of them has a tax on pay, or if their returns come to no tax after credits. Tax taken from your pay doesn’t count by itself, because you may get it all back by filing there. If you live in Massachusetts, also say yes if Temporary Disability Insurance (TDI) for Rhode Island was taken from your pay.")]
        had_other_state_tax: bool,
        /// Whether someone else does claim the filer, not only whether they could. Only matters if they
        /// could, and the filer may get something that only this rules out.
        // Form 1040 instructions, student loan interest and Schedule 3, line 3; Form 8880, Who Can Take
        // This Credit.
        #[ask("Is someone else claiming you as a dependent on their own return for this year?", "Ask them if you aren’t sure. Say yes if they have already filed and claimed you, or plan to. It decides whether you or they can get some deductions and credits.")]
        is_claimed: bool,
        /// Whether the person who could claim the filer files a return that counts. Only matters if the
        /// filer could get the earned income credit.
        // Form 1040 instructions, line 27, Step 4, question 6.
        #[ask("Does anyone who could claim you have to file a tax return for this year, or file one for any reason except to get back tax that they already paid?", "Tax that they already paid means tax that was withheld or that they paid as estimated tax.")]
        claimer_files: bool,
        /// Whether the IRS refused the earned income credit before. Only matters if they could get it.
        #[ask("Has the IRS ever reduced or refused your earned income credit?", "It counts if it happened to you or, if you file jointly, your spouse. Say yes if the IRS barred you from claiming it for 2 or 10 years, whatever the reason. Otherwise, say no if it was only a math or clerical error, if you list no children here and the only problem was that a child didn’t count, or if you have since filed Form 8862, got the credit and not been refused again.")]
        lost_earned_income_credit: bool,
        /// Whether some dividends don’t qualify for a lower tax, because the shares weren’t held for
        /// long enough. Only matters for amounts in box 1b or 5 of a 1099-DIV.
        // Boxes 1b and 5 can include these. The limits are 61 days (91 for some preferred stock)
        // around the dividend for box 1b, and 45 days for box 5, so a sale can be in the next year.
        #[ask("Were any dividends in box 1b or 5 of your 1099-DIVs on shares that you held for less than about three months in all?", "Count shares you sold after the year ended. It also counts if you hedged the shares, sold them short or lent them out.")]
        has_briefly_held_dividends: bool,
        /// Whether some of the foreign tax on a 1099-DIV may not count. Only matters if there is any.
        #[ask("Does any of these apply to the foreign tax on your 1099-DIVs?", "It was from shares you held for less than 16 days or from dividends you had to pass on to someone else, you didn’t owe it, could get it back or could have had it lowered by a treaty, or it went to a country the United States doesn’t recognize or says supports terrorism.")]
        foreign_tax_may_not_count: bool,
        /// Whether a loss from an earlier year lowers the deduction for REIT dividends. Only
        /// matters if there are some.
        #[ask("Does your most recent Form 8995 or 8995-A carry a loss forward for REIT dividends and publicly traded partnerships?")]
        has_partnership_loss: bool,
        /// Whether an exception to the tax on early withdrawals might apply. Only matters if a
        /// 1099-R says there was one.
        #[ask("Does an exception apply to any early retirement withdrawal?", "Examples are one for medical bills, college, a first home, a birth or adoption, a disaster, an emergency, health insurance while unemployed or a divorce order, one of a series of equal payments, one taken after leaving the job at 55 or older (50 for public safety), one taken when you were 59½ or older, disabled, very ill, abused or on active duty, or any other reason that Form 5329 lists.")]
        may_avoid_early_withdrawal_tax: bool,
        /// Whether the usual worksheet might be wrong for someone’s Social Security benefits. Only
        /// matters if some of them are taxable.
        #[ask("Does any of these apply to your Social Security benefits?", "Some of them were for an earlier year, some were paid for a disability caused by a terrorist attack, or you or your spouse put money into a traditional IRA for this year while either of you had a retirement plan at work.")]
        has_unusual_benefits: bool,
        /// Whether anyone had health insurance from a Marketplace.
        #[ask("Did anyone have health insurance through HealthCare.gov or a state Marketplace?", "Count a child you claim who was on their other parent’s plan.")]
        had_marketplace_insurance: bool,
        /// Whether other federal taxes might be due.
        #[ask("Might you owe any other federal tax?", "Examples are tax for a household employee, for taking too little from a retirement account when you had to take some, for putting too much into one, or repaying a credit.")]
        owes_other_taxes: bool,
        /// Whether incentive stock options were exercised and the shares kept. It can lead to
        /// alternative minimum tax, and nothing on a W-2 shows it.
        #[ask("Did you use incentive stock options (ISOs) to buy shares that you still had at the end of the year?")]
        kept_incentive_stock: bool,
        /// Whether a vehicle credit was given to the dealer, which may have to be repaid.
        #[ask("Did you buy a clean vehicle and transfer its tax credit to the dealer, to lower the price?", "It could be new or used, such as an electric car or plug-in hybrid.")]
        transferred_vehicle_credit: bool,
        /// Whether anything was paid other than through withholding.
        #[ask("Did you make estimated tax payments, pay with an extension, or apply last year’s refund to this year, for federal or state tax?")]
        made_other_payments: bool,
        /// Estimated federal tax paid for the year. Only matters if anything was paid directly.
        // Line 26 includes a refund that was applied to the year.
        #[ask("How much estimated federal tax did you pay for this year?", "Include what your spouse paid if you file jointly, any payment made the next January, and any of last year’s federal refund that you applied to this year. Of payments made jointly with a former spouse, include only your share.")]
        estimated_payments: Money,
        /// Whether the IRS will find some of those payments under someone else’s name. Only matters if
        /// there are some.
        #[ask("Did you make any of those estimated payments jointly with a spouse you have since divorced, or under a name you have since changed?")]
        paid_under_another_name: bool,
        /// What was paid when asking for more time to file. Only matters if anything was paid directly.
        #[ask("How much did you pay the IRS when you asked for more time to file this return?", "Include what your spouse paid if you file jointly, and leave out any card fee.")]
        extension_payment: Money,
        /// Whether anyone had an account abroad, however small.
        // Instructions for Schedule B, line 7a, Question 1. "Financial interest" and "foreign country" are
        // as for the FBAR: 31 CFR 1010.350(e) and 1010.100(hhh).
        #[ask("Did you have a financial account in another country at any time in the year?", "Say yes however little was in it, and even if it earned nothing or is closed now. It counts if you owned it, alone or with someone, or could sign for one that belongs to someone else. It also counts if it was held for you by someone else, or by a company, partnership or trust that is more than half yours. Bank, investment and retirement accounts, foreign mutual funds, and life insurance or annuities with a cash value all count. What matters is where the account is: a branch in the US of a foreign bank doesn’t count, but a branch abroad of a US bank does. Puerto Rico and other US territories don’t count as another country here.")]
        had_foreign_account: bool,
        /// Whether anyone had to do with a trust abroad.
        // Schedule B, line 8, and its instructions: a trust that existed during the year.
        #[ask("Did you get anything from a foreign trust, or have you ever set one up or put anything into one that still existed this year?", "It counts even if you set it up long ago. A loan from one counts too.")]
        has_foreign_trust: bool,
        /// Whether the accounts abroad must also be reported to FinCEN. Only matters if there are any.
        // Instructions for Schedule B, line 7a, Question 2.
        #[ask("Do you have to report those accounts on FinCEN Form 114 (the FBAR)?", "You generally do if all of them together had more than $10,000 at any time in the year, even for one day. A few people don’t, such as some who can only sign for an employer’s account. The form’s own instructions, at fincen.gov, say who. If you file jointly, say yes if either of you has to.")]
        must_report_foreign_accounts: bool,
        /// The countries that they are in. Only matters if they must be reported.
        // Schedule B, line 7b.
        #[ask("Which countries are your foreign accounts in?")]
        foreign_account_countries: String,
        /// Whether there is enough abroad to need Form 8938.
        // Instructions for Form 8938 (Rev. November 2021): Reporting Thresholds; Joint Interest Valuation;
        // Specified Foreign Financial Assets; Certain Financial Accounts.
        #[ask("Did you have more than $50,000 in accounts and investments abroad at the end of the year, or more than $75,000 at any time in it? If you file jointly, was it more than $100,000 or $150,000 together?", "Count foreign accounts, pensions, and life insurance with a cash value; shares or bonds from a foreign company that you hold yourself; loans you made to someone abroad; and your part of a foreign partnership, trust or estate. Here Puerto Rico and other US territories count as abroad. If you own something with anyone but your spouse, count all of it, not only your part. Don’t count a home or land in your own name, accounts at a US bank’s branch abroad, or accounts that you can only sign for. If you lived abroad the limits are higher: $200,000 and $300,000, or $400,000 and $600,000 if you file jointly.")]
        has_large_foreign_assets: bool,
        /// Whether anyone had a foreign fund, or a large part of a foreign company or partnership.
        // Instructions for Form 8621 (Rev. December 2024), Who Must File; for Form 5471 and Form 8865
        // (2024), Categories of Filers.
        #[ask("Did you have shares in a fund based in another country, or own 10% or more of a company or partnership there?", "Foreign mutual funds, exchange-traded funds and money market funds count, even inside an account, and so does a foreign company that mostly holds investments. A US fund doesn’t count, even if everything it owns is abroad. Also say yes if you were an officer or director of a foreign company that someone in the US owned 10% or more of.")]
        has_foreign_fund_or_company: bool,
    }
}

facts! {
    facts.person, scope = Person {
        /// The state that was home for the whole year. It decides which states’ returns they need, and
        /// no state asks again.
        #[ask("Which state was your permanent home all year?")]
        home_state: HomeState,
        /// The date of birth.
        #[ask("When were you born?")]
        birth_date: Date,
        /// Whether they are blind, as the tax rules define it.
        #[ask("Were you legally blind at the end of the year?")]
        blind: bool,
        /// Whether someone else can claim them as a dependent, even if nobody does.
        // Publication 501, Table 5. The income limit was $4,700 in 2023, $5,050 in 2024 and $5,200 in 2025.
        #[ask("Could someone else, such as a parent, claim you as a dependent, even if they chose not to?", "Say yes even if nobody does. Usually a parent or another close relative could if you lived with them for more than half of the year, didn’t pay more than half of your own living costs, and were under 19, or under 24 and a full-time student during any part of five months. Time away at school counts as living with them, and your age is the one at the end of the year. The age limits don’t apply to someone who is permanently and totally disabled. Someone who paid more than half of your living costs may be able to as well, whatever your age, if your income was under about $5,000.")]
        can_be_claimed: bool,
        /// Whether they have a Social Security number that some credits and deductions need.
        #[ask("Is your Social Security number valid for work?", "It is if it was issued before this return is due (including any extension), on a card that doesn’t say “Not valid for employment” or need a work authorization that has ended.")]
        ssn_valid_for_work: bool,
        /// What they put into traditional IRAs for the year.
        #[ask("How much did you put into traditional IRAs for this year?", "Include money that went in after the year ended, by the April due date, if you told the IRA that it was for this year. Leave out money for the year before, money you took back in time, Roth IRAs, and money moved from another plan. Enter 0 if you put in nothing.")]
        ira_contributions: Money,
        /// What they put into Roth IRAs for the year. It shares a limit with traditional ones, and can
        /// give the credit for saving.
        #[ask("How much did you put into Roth IRAs for this year?", "One yearly limit covers both kinds. Leave out money that you converted, moved from another account, or took back in time. Enter 0 if you put in nothing.")]
        roth_ira_contributions: Money,
        /// Whether they were a student, who can't have the credit for saving. Only matters if they
        /// saved and their income is low enough, as does the next one.
        // Instructions for Form 8880, Who Can Take This Credit.
        #[ask("Were you a full-time student during any part of five months of the year?", "The months don’t have to be in a row. Technical and trade schools count, and so does a full-time farm training course from a school or a government. Training on the job and schools that only teach by mail or online don’t.")]
        was_full_time_student: bool,
        /// What they saved themselves of an amount with code G on a W-2.
        // General Instructions for Forms W-2 and W-3, box 12, code G.
        #[ask("How much of the amount with code G on your W-2 did you save from your own pay, in a plan of a state or local government?", "Code G is a 457(b) plan, and can include what your employer put in. Your last pay stub of the year or your plan’s statement shows what came from you. Enter 0 if your employer isn’t a government, such as a hospital or a charity.")]
        own_457b_savings: Money,
        /// What they, or anyone but an employer, put into their health savings accounts for the year.
        #[ask("How much did you put into your HSA yourself for this year, without counting code W on your W-2?", "Include what anyone but your employer put in for you, money taken from your pay after tax, and money that went in after the year ended, by the April due date, if it was for this year. Leave out money for the year before, money that you took back in time, money moved from another account, and anything that box 12 of your W-2 shows with code W. Enter 0 if there was none.")]
        hsa_contributions: Money,
        /// What kind of high-deductible plan they had. Only matters if money went into an HSA.
        #[ask("Which high-deductible health plan did you have?", "If you or your spouse had one for a family, choose that one. To count for all 12 months, you must have had the plan on the first day of each month, with no Medicare and nothing else that paid for ordinary medical care. An FSA or HRA counts as that, even through your spouse’s job, unless it was only for dental, vision or preventive care, or only paid after the plan’s deductible. Insurance for accidents, disability, dental, vision or long-term care, and telehealth, are fine.")]
        hsa_coverage: HsaCoverage,
        /// What they took out of their health savings accounts.
        #[ask("How much did you take out of your HSA this year?", "Copy box 1 of Form 1099-SA, and add them up if you got several. Enter 0 if you took nothing out.")]
        hsa_withdrawals: Money,
        /// Whether all of it paid for medical care. Only matters if they took some out.
        #[ask("Did you spend all of that on medical expenses that count?", "They count if they were for you, your spouse, your dependents or your child whom the other parent claims because of Form 8332, came after you opened the HSA, and weren’t paid by insurance or anyone else. Doctors, dentists, glasses and medicine count, even without a prescription. Insurance premiums only count for COBRA, long-term care, cover while on unemployment pay, or Medicare from age 65 (but not Medigap).")]
        hsa_only_for_medical: bool,
        /// Whether something about their account needs parts of Form 8889 that we can't fill in.
        #[ask("Does any of these apply to your HSA?", "Money moved into it from an IRA, or you moved money from one HSA to another yourself. You took back money that was put in, or put in too much in an earlier year and left it there. You also had an Archer MSA. You inherited the HSA, or used it as security for a loan. Your employer put money in for a different year than your W-2. You once put in the full amount for a year without having the plan all year, and stopped having it this year.")]
        has_unusual_hsa: bool,
        /// Whether part of their IRA money was already taxed. Only matters if they took some out.
        #[ask("Have you ever put after-tax money into a traditional IRA?", "It counts if you put money into one without deducting it, moved after-tax money into one from a plan at work, or took back a contribution to an IRA this year. Form 8606 keeps track of after-tax money.")]
        has_taxed_ira_money: bool,
        /// Whether they were a nonresident for US tax at any time in the year.
        #[ask("Were you a nonresident alien for US tax at any time in the year?", "Many students, teachers and trainees on F, J, M or Q visas are. It counts even if you chose to be taxed as a resident with your spouse.")]
        nonresident_alien: bool,
        /// Whether they had pay as clergy, or from a church that doesn’t withhold Social Security
        /// and Medicare tax. They may owe self-employment tax on it.
        #[ask("Were you paid as a member of the clergy, or by a church or religious organization that didn’t withhold Social Security and Medicare tax?")]
        had_church_pay: bool,
        /// Whether they were a US citizen working in the United States for a foreign government or
        /// an international organization. They may owe self-employment tax on the pay.
        #[ask("During the year, did you work in the United States, as a US citizen, for a foreign government or something it owns, the United Nations or another international organization?")]
        had_foreign_government_pay: bool,
    }
}

codes! {
    /// The state that was someone’s permanent home all year, or why there isn’t one.
    HomeState {
        AL, AK, AZ, AR, CA, CO, CT, DE, DC, FL, GA, HI, ID, IL, IN, IA, KS, KY, LA, ME, MD, MA, MI, MN, MS, MO, MT, NE, NV, NH, NJ, NM, NY, NC, ND, OH, OK, OR, PA, RI, SC, SD, TN, TX, UT, VT, VA, WA, WV, WI, WY,
        MoreThanOne, NoState,
    }
}

codes! {
    /// The high-deductible health plan that someone had.
    HsaCoverage { JustMe, Family, Other }
}
