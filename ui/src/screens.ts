// Which questions go on which screen. The words, boxes and choices come from the engine.
import type { AnswerFact, Codes, Description, FactDescription, ListName, ResultFact } from "./engine/generated/types";
import { answerTo, isSpouse, type Item, type Items, type Saved } from "./saved";
import { SPOUSE_CODES, SPOUSE_QUESTIONS } from "./spouse";
import { HOME_NAMES, type State, STATE_NAMES } from "./states";

export type Screen = {
  id: string;
  title: string;
  intro?: string;
  /** Questions about the return or each person. The compiler checks that each one exists. */
  facts?: readonly AnswerFact[];
  /** Shows the questions as one list to tick, for things that don't apply to most people. */
  tick?: true;
  /** Has questions that everyone must answer, so each is asked on its own. */
  asksEveryone?: true;
  /** Details that no result depends on, which only go on the forms. The engine says which ones someone’s own forms show. */
  details?: true;
  /** What to add to the intro for residents of a state. */
  also?: Partial<Record<State, string>>;
  /** Also shows what only a form needs, such as the name of an insurer. */
  formsNeed?: true;
  /** Only when a return on the screen has a refund. */
  onlyRefund?: true;
  /** Asks which kinds of form there are. */
  forms?: true;
  /** Only for people who were residents of this state. */
  state?: State;
  /** Only when anyone has said yes to this question about the return, or to one of these. */
  onlyIf?: AnswerFact | readonly AnswerFact[];
  /** Questions about each form in a list that has a screen of its own, each only after a yes to `after`. */
  onEach?: { list: ListName; ask: readonly { fact: AnswerFact; after: AnswerFact }[] };
  /** Only when this result is above zero. Its questions then aren’t repeated among the details. */
  onlyAbove?: ResultFact;
  /** Only when one of its questions still matters, or has an answer. */
  onlyIfAsked?: true;
  /** A list in the household. A list of forms only has a screen when there is one of them. The other lists have `onlyIf`. */
  list?: { name: ListName; kind: string; one: string; add: string };
};

/** Federal forms show this from 2025, and in any year it can decide a credit. So it is on two screens, and nobody sees it on both. */
export const ALSO_A_DETAIL = "facts.contact.main_home_in_us";

export const SCREENS: readonly Screen[] = [
  {
    id: "you",
    title: "About you",
    facts: [
      "facts.filing_status",
      "facts.person.home_state",
      "facts.person.birth_date",
      "facts.person.can_be_claimed",
      "facts.person.ssn_valid_for_work",
      "facts.has_dependents",
      "facts.paid_for_care",
    ],
  },
  {
    id: "children",
    title: "Your dependents",
    intro: "Add each child who might be your dependent, and anyone else you support. So far we can handle your own children, grandchildren, nieces, nephews, brothers and sisters who lived with you for more than half of the year, and parents, grandparents and grown relatives with little income whom you support. We can also handle your own child under 18 who lived with their other parent, if that parent signed Form 8332 so that you can claim them, and a child of yours whom they claim because you signed it. We will say so if someone else changes that. Leave out a grown child who can’t be your dependent, but add any young child of yours who lived with you, even if someone else claims them or they support themselves. Add a young grandchild, niece, nephew, brother or sister too, unless their parent lived with you.",
    formsNeed: true,
    onlyIf: "facts.has_dependents",
    list: { name: "dependent", kind: "", one: "Person", add: "Add a person" },
    facts: ["facts.has_unlisted_child", "facts.paid_over_half_of_home", "facts.married_or_recently_widowed", "facts.person.ssn_valid_for_work", "facts.had_late_number", "facts.lost_child_credits"],
  },
  {
    id: "childcare",
    title: "Childcare",
    intro: "Part of what you paid can come off your tax. Add each daycare, babysitter, camp or other person or business that was paid so that you could work, by you or by an employer’s plan. How much was for each child is asked with your dependents.",
    onlyIf: "facts.paid_for_care",
    list: { name: "care_providers", kind: "", one: "Care provider", add: "Add a care provider" },
    facts: ["facts.has_unusual_care"],
  },
  { id: "forms", title: "Your forms", forms: true },
  {
    id: "w2s",
    title: "Your W-2s",
    intro: "Add a W-2 for each job, and copy each box as it is printed. Leave a box empty if it is blank on the paper.",
    list: { name: "w2s", kind: "W-2, from an employer", one: "W-2", add: "Add a W-2" },
    // Only asked if box 10 has something.
    facts: ["facts.care_costs_incurred", "facts.has_unusual_care_benefits"],
  },
  {
    id: "interest",
    title: "Your 1099-INTs",
    intro: "Add a 1099-INT for each bank or other payer that paid you interest. If one didn’t send you a form, add one anyway and put the interest in box 1, or in box 3 if it came from US savings bonds or Treasury bonds.",
    list: { name: "interest_forms", kind: "1099-INT, or any interest without a form", one: "1099-INT", add: "Add a 1099-INT" },
  },
  {
    id: "dividends",
    title: "Your 1099-DIVs",
    intro: "Add a 1099-DIV for each fund company, broker or other payer that paid you dividends. A broker’s yearly statement has the same boxes, often on a page called 1099-DIV.",
    list: { name: "dividend_forms", kind: "1099-DIV, or any dividends without a form", one: "1099-DIV", add: "Add a 1099-DIV" },
  },
  {
    id: "sales",
    title: "Your 1099-Bs",
    intro: "Add a 1099-B for each broker or fund company you sold investments through. You don’t need to enter each sale, only the totals. A yearly statement usually has them in a summary, with short-term and long-term sales apart. Leave a box empty if you had no sales of that kind.",
    list: { name: "broker_forms", kind: "1099-B, for selling stock, funds or other investments", one: "1099-B", add: "Add a 1099-B" },
  },
  {
    id: "retirement",
    title: "Your 1099-Rs",
    intro: "Add a 1099-R for each payment from a pension, an IRA or another retirement plan, such as a 401(k). Include money you moved straight to another plan. Railroad retirement (Form RRB-1099-R) doesn’t go here.",
    list: { name: "retirement_forms", kind: "1099-R, from a pension, IRA or other retirement plan", one: "1099-R", add: "Add a 1099-R" },
  },
  {
    id: "benefits",
    title: "Your SSA-1099s",
    intro: "Add the SSA-1099 that Social Security sent to you, and one for your spouse if they got one. Leave out benefits that belong to a child. If box 5 is in parentheses, type a minus sign first. Supplemental Security Income (SSI) isn’t taxed and doesn’t go here, and neither does railroad retirement (Form RRB-1099).",
    list: { name: "benefit_forms", kind: "SSA-1099, for Social Security benefits", one: "SSA-1099", add: "Add an SSA-1099" },
  },
  {
    id: "unemployment",
    title: "Your 1099-Gs",
    intro: "Add the 1099-G that your state sent, or put online, for unemployment. If it shows only a state tax refund in box 2, leave it out.",
    list: { name: "unemployment_forms", kind: "1099-G, for unemployment", one: "1099-G", add: "Add a 1099-G" },
  },
  {
    id: "student-loans",
    title: "Your 1098-Es",
    intro: "Add a 1098-E for each lender that you paid interest to on your own or your spouse’s student loan. If one didn’t send you a form, add one anyway with the interest you paid.",
    list: { name: "student_loans", kind: "1098-E, for interest on a student loan", one: "1098-E", add: "Add a 1098-E" },
  },
  {
    id: "mortgages",
    title: "Your 1098s",
    intro: "Add a 1098 for each mortgage on your main home or a second home. A co-op may send you one for your share of its mortgage. If it shows property tax in box 10, add that on the next screen.",
    list: { name: "mortgages", kind: "1098, for interest on a mortgage", one: "1098", add: "Add a 1098" },
  },
  {
    id: "deductions",
    title: "Other deductions",
    intro: "Add what you paid during the year. We’ll use these if they come to more than the standard deduction, and we already count state tax taken from your pay.",
    also: { MA: "Massachusetts takes off gifts to charity either way, so add those even if they are small." },
    list: { name: "deductions", kind: "Property tax, gifts to charity, large medical bills or other things to deduct", one: "deduction", add: "Add another deduction" },
    facts: ["facts.federal_deduction"],
  },
  {
    id: "declarations",
    title: "Questions everyone must answer",
    intro: "Your forms depend on these answers, and you sign that they are true. So there is no button that answers them all at once.",
    asksEveryone: true,
    facts: [
      "facts.person.can_be_claimed",
      "facts.had_digital_assets",
      "facts.had_foreign_account",
      "facts.must_report_foreign_accounts",
      "facts.has_foreign_trust",
      "facts.has_large_foreign_assets",
      "facts.has_foreign_fund_or_company",
      "facts.has_capital_loss_carryover",
      "facts.had_opportunity_fund",
    ],
  },
  {
    id: "else",
    title: "What else applies",
    intro: "Tick anything that applies. Most people tick few of these, or none. We can’t handle many of them yet, and will say what each one means for your return.",
    tick: true,
    facts: [
      "facts.person.nonresident_alien",
      "facts.has_self_employment",
      "facts.has_other_income",
      "facts.person.has_taxed_ira_money",
      "facts.may_avoid_early_withdrawal_tax",
      "facts.has_unusual_benefits",
      "facts.has_adjustments",
      "facts.put_money_in_ira",
      "facts.paid_for_college",
      "facts.had_hsa",
      "facts.had_tips",
      "facts.had_overtime",
      "facts.paid_car_loan_interest",
      "facts.has_other_credits",
      "facts.has_briefly_held_dividends",
      "facts.foreign_tax_may_not_count",
      "facts.has_partnership_loss",
      "facts.had_marketplace_insurance",
      "facts.transferred_vehicle_credit",
      "facts.kept_incentive_stock",
      "facts.person.had_church_pay",
      "facts.person.had_foreign_government_pay",
      "facts.person.blind",
      "facts.owes_other_taxes",
      "facts.made_other_payments",
      "facts.someone_died",
    ],
  },
  {
    id: "businesses",
    title: "Your own work",
    intro: "Add what you do for yourself, such as freelance work or driving for an app. You pay tax on what is left after costs. Two kinds of work are two businesses, but doing the same work for several customers is one.",
    formsNeed: true,
    onlyIf: "facts.has_self_employment",
    list: { name: "businesses", kind: "", one: "Business", add: "Add a business" },
    facts: ["facts.has_self_employed_deductions", "facts.has_business_tips", "facts.has_business_loss_carryover"],
  },
  {
    id: "losses",
    title: "Losses from earlier years",
    intro: "Investment losses that didn’t fit on last year’s return lower this year’s gains, and then up to $3,000 of your other income. You need last year’s return for these.",
    onlyIf: "facts.has_capital_loss_carryover",
    facts: ["facts.short_loss_carryover", "facts.long_loss_carryover"],
  },
  {
    id: "ira",
    title: "Money you put into IRAs",
    intro: "Money in a traditional IRA can come off your income, and either kind can give you a credit if your income is low. We work out how much from your income and from box 13 of your W-2, which shows whether you have a retirement plan at work. Your IRA’s own statement (Form 5498) shows what you put in.",
    onlyIf: "facts.put_money_in_ira",
    facts: ["facts.person.ira_contributions", "facts.person.roth_ira_contributions"],
  },
  {
    id: "hsa",
    title: "Your health savings account",
    intro: "Money that you put in yourself can come off your income. What went in through your job already has. Your HSA’s own statements (Forms 5498-SA and 1099-SA) show what went in and out.",
    onlyIf: "facts.had_hsa",
    facts: [
      "facts.person.hsa_contributions",
      "facts.person.hsa_coverage",
      "facts.person.hsa_withdrawals",
      "facts.person.hsa_only_for_medical",
      "facts.person.has_unusual_hsa",
    ],
  },
  {
    id: "tips",
    title: "Tips and overtime",
    intro: "Part of these can come off the income that the US government taxes. Your W-2 doesn’t show the exact amounts for 2025, so you may need your pay stubs. Keep whatever you use to work them out.",
    onlyIf: ["facts.had_tips", "facts.had_overtime"],
    onEach: {
      list: "w2s",
      ask: [
        { fact: "facts.w2s.qualified_tips", after: "facts.had_tips" },
        { fact: "facts.w2s.qualified_overtime", after: "facts.had_overtime" },
      ],
    },
    facts: ["facts.person.ssn_valid_for_work"],
  },
  {
    id: "car-loans",
    title: "Your car loans",
    intro: "Add each loan for a car, truck, van or motorcycle that you paid interest on. Your lender can tell you how much interest you paid.",
    onlyIf: "facts.paid_car_loan_interest",
    list: { name: "car_loans", kind: "", one: "Car loan", add: "Add a car loan" },
  },
  {
    id: "claimed",
    title: "Whoever could claim you",
    intro: "You said that someone else could claim you as a dependent. What they do decides some of what you can get.",
    onlyIfAsked: true,
    facts: ["facts.is_claimed", "facts.claimer_files"],
  },
  {
    id: "earned-income-credit",
    title: "Earned income credit",
    intro: "Your income is low enough for this credit, which can pay you even if you owe no tax. A few more things decide whether you get it.",
    onlyAbove: "us.possible_earned_income_credit",
    facts: ["facts.person.ssn_valid_for_work", ALSO_A_DETAIL, "facts.is_anothers_qualifying_child", "facts.lost_earned_income_credit"],
  },
  {
    id: "college",
    title: "College and training costs",
    intro: "Part of what was paid can come off your tax, and some of it can be paid to you even if you owe no tax. Add each student, with their Form 1098-T and receipts for books.",
    onlyIf: "facts.paid_for_college",
    list: { name: "students", kind: "", one: "Student", add: "Add a student" },
    // The second is only for a list of several, and the last only for someone under 24.
    facts: ["facts.has_unusual_education", "facts.lists_student_twice", "facts.little_own_support"],
  },
  {
    id: "savings-credit",
    title: "Credit for saving",
    intro: "You saved for retirement and your income is low enough for a credit of up to $1,000 for each of you (the saver’s credit). Your answers here decide how much you get.",
    onlyAbove: "us.savings_credit_rate",
    facts: ["facts.person.was_full_time_student", "facts.person.own_457b_savings", "facts.savings_withdrawals", "facts.filed_jointly_when_withdrawn"],
  },
  {
    id: "payments",
    title: "Tax you paid yourself",
    intro: "Enter 0 for anything that you didn’t pay. Tax taken from your pay or on a 1099 is already counted. If you itemize, also add the state tax that you paid during the year under “Other deductions”.",
    onlyIf: "facts.made_other_payments",
    facts: ["facts.estimated_payments", "facts.paid_under_another_name", "facts.extension_payment"],
  },
  {
    id: "other-state",
    title: "Work in another state",
    intro: "One of your W-2s shows another state. If that state taxed your pay, your home state usually takes some or all of that tax off its own, so the same pay isn’t taxed twice.",
    onlyIfAsked: true,
    facts: ["facts.had_other_state_tax"],
  },
  {
    id: "other-states",
    title: "Tax in other states",
    intro: "Add each state that charged you income tax on your pay, other than your home state. If you file jointly, and a state taxed both of you, add it once with both of your amounts.",
    onlyIf: "facts.had_other_state_tax",
    list: { name: "other_states", kind: "", one: "State", add: "Add a state" },
  },
  {
    id: "new-york",
    title: "New York",
    state: "NY",
    facts: [
      "facts.new_york_person.city_residence",
      "facts.new_york_person.has_city_living_quarters",
      "facts.new_york_person.days_in_city",
      "facts.new_york_person.had_yonkers_ties",
      "facts.new_york_person.self_employed_near_city",
      "facts.new_york.has_bond_fund_dividends",
      "facts.new_york.bond_fund_dividends",
      "facts.new_york.has_other_changes",
      // Whether it matters depends on the answers before it.
      "facts.new_york.has_build_america_interest",
      "facts.new_york.has_other_credits",
      "facts.new_york.owes_use_tax",
      "facts.new_york.payments",
    ],
  },
  {
    id: "massachusetts",
    title: "Massachusetts",
    state: "MA",
    formsNeed: true,
    facts: [
      "facts.massachusetts_person.health_insurance",
      "facts.massachusetts_person.insurer",
      "facts.massachusetts_person.insurer_id",
      "facts.massachusetts_person.subscriber_number",
      "facts.massachusetts_person.second_insurer",
      "facts.massachusetts_person.second_insurer_id",
      "facts.massachusetts_person.second_subscriber_number",
      "facts.massachusetts.rent",
      "facts.massachusetts.shared_rent",
      "facts.massachusetts.gave_other_things",
      "facts.massachusetts.has_bond_fund_dividends",
      "facts.massachusetts.bond_fund_dividends",
      "facts.massachusetts.has_unusual_business",
      "facts.massachusetts.has_other_deductions",
      "facts.massachusetts.has_other_credits",
      "facts.massachusetts.kept_up_own_household",
      "facts.massachusetts.dependent_died",
      "facts.massachusetts.has_high_housing_costs",
      "facts.massachusetts.owes_use_tax",
      "facts.massachusetts.refund_applied",
      "facts.massachusetts.estimated_payments",
      "facts.massachusetts.extension_payment",
    ],
  },
  {
    id: "details",
    title: "Details for your forms",
    intro: "These only go on your forms, and don’t change your result. Without them the forms have blanks. Like all your answers, they are kept in this browser, unencrypted, and never sent anywhere. Don’t enter them on a computer that others use.",
    details: true,
    facts: [
      "facts.identity.first_name",
      "facts.identity.middle_initial",
      "facts.identity.last_name",
      "facts.identity.social_security_number",
      "facts.identity.occupation",
      "facts.identity.protection_pin",
      "facts.identity.gives_to_campaign_fund",
      "facts.contact.street",
      "facts.contact.apartment",
      "facts.contact.zip_code",
      "facts.contact.city",
      "facts.contact.state",
      "facts.contact.phone",
      "facts.contact.email",
      "facts.contact.main_home_in_us",
      "facts.foreign_account_countries",
      "facts.new_york.lived_elsewhere",
      "facts.new_york.home_street",
      "facts.new_york.home_apartment",
      "facts.new_york.home_zip_code",
      "facts.new_york.home_city",
      "facts.new_york.county",
      "facts.new_york.school_district",
      "facts.new_york.school_district_code",
      "facts.massachusetts_person.changed_name",
      "facts.massachusetts.has_noncustodial_parent",
      "facts.massachusetts_person.recent_veteran",
      "facts.massachusetts_person.gives_to_campaign_fund",
      "facts.massachusetts.got_digital_asset_form",
      "facts.designee.allowed",
      "facts.designee.name",
      "facts.designee.phone",
      "facts.designee.email",
      "facts.designee.pin",
    ],
  },
  {
    id: "refund",
    title: "Your refund",
    intro: "An account must be a personal one, in your own name and in the United States. Otherwise choose a check. Check each number with your bank. New York mails checks, but since October 2025 the IRS mostly doesn’t. These are kept in this browser, unencrypted.",
    details: true,
    onlyRefund: true,
    facts: ["facts.refund.account_kind", "facts.refund.routing_number", "facts.refund.account_number"],
  },
];

/** What identifies someone or their bank account. It stays out of files that aren't encrypted. */
export const PRIVATE: ReadonlySet<string> = new Set([
  ...SCREENS.flatMap(({ details, facts }) => (details && facts) || []).filter((fact) => fact !== ALSO_A_DETAIL),
  "facts.retirement_forms.account_number",
  "facts.car_loans.vin",
  // It can name a doctor.
  "facts.deductions.paid_to",
  // Dependents' details and who looked after them are asked on their own screens, not with the other details.
  "facts.dependent.first_name",
  "facts.dependent.last_name",
  "facts.dependent.social_security_number",
  "facts.care_providers.name",
  "facts.care_providers.street",
  "facts.care_providers.city",
  "facts.care_providers.number",
  "facts.businesses.name",
  "facts.businesses.ein",
  "facts.businesses.street",
  "facts.businesses.city",
  // The school's name, address and number identify a business.
  "facts.students.name",
  "facts.students.number",
  "facts.massachusetts_person.subscriber_number",
  "facts.massachusetts_person.second_subscriber_number",
]);

/** Details that can only be written one way, and what to say about any other. */
export const PATTERNS: { readonly [fact: string]: readonly [RegExp, string] } = {
  "facts.identity.middle_initial": [/^\p{L}$/u, "Enter one letter."],
  "facts.identity.social_security_number": [/^\d{3}[- ]?\d{2}[- ]?\d{4}$/, "Enter all 9 digits, such as 123-45-6789."],
  "facts.contact.zip_code": [/^\d{5}(-\d{4})?$/, "Enter 5 digits, or 9 such as 12345-6789."],
  "facts.contact.phone": [/^\(?\d{3}\)?[-. ]?\d{3}[-. ]?\d{4}$/, "Enter 10 digits, such as 212-555-0100."],
  "facts.contact.email": [/^[^\s@]+@[^\s@]+\.[^\s@]+$/, "Enter an address such as name@example.com."],
  "facts.identity.protection_pin": [/^\d{6}$/, "Enter all 6 digits."],
  "facts.new_york.home_zip_code": [/^\d{5}(-\d{4})?$/, "Enter 5 digits, or 9 such as 12345-6789."],
  "facts.designee.phone": [/^\(?\d{3}\)?[-. ]?\d{3}[-. ]?\d{4}$/, "Enter 10 digits, such as 212-555-0100."],
  "facts.designee.pin": [/^\d{5}$/, "Enter 5 digits."],
  // Who withheld too much Social Security tax depends on it.
  "facts.w2s.employer_ein": [/^\d{2}-?\d{7}$/, "Enter 9 digits, such as 12-3456789."],
  "facts.w2s.employer_state": [/^[A-Za-z]{2}$/, "Enter two letters, such as NY."],
  "facts.w2s.employer_zip_code": [/^\d{5}(-\d{4})?$/, "Enter 5 digits, or 9 such as 12345-6789."],
  "facts.retirement_forms.payer_id": [/^\d{2}-?\d{7}$/, "Enter 9 digits, such as 12-3456789."],
  "facts.interest_forms.payer_id": [/^\d{2}-?\d{7}$/, "Enter 9 digits, such as 12-3456789."],
  "facts.dividend_forms.payer_id": [/^\d{2}-?\d{7}$/, "Enter 9 digits, such as 12-3456789."],
  "facts.care_providers.number": [/^(\d{3}-?\d{2}-?\d{4}|\d{2}-?\d{7}|Tax-Exempt)$/i, "Enter all 9 digits, or Tax-Exempt."],
  "facts.students.number": [/^\d{3}[- ]?\d{2}[- ]?\d{4}$/, "Enter all 9 digits, such as 123-45-6789."],
  "facts.students.school_number": [/^\d{2}-?\d{7}$/, "Enter all 9 digits, such as 12-3456789."],
  "facts.businesses.code": [/^\d{6}$/, "Enter all 6 digits."],
  "facts.businesses.ein": [/^\d{2}-?\d{7}$/, "Enter 9 digits, such as 12-3456789."],
  "facts.businesses.city": [/^.*[^\s,].*,\s*[A-Za-z]{2}\s+\d{5}(-\d{4})?$/, "Enter it like Albany, NY 12207."],
  "facts.students.city": [/^.*[^\s,].*,\s*[A-Za-z]{2}\s+\d{5}(-\d{4})?$/, "Enter it like Albany, NY 12207."],
  // New York’s form has a box for each part.
  "facts.care_providers.city": [/^.*[^\s,].*,\s*[A-Za-z]{2}\s+\d{5}(-\d{4})?$/, "Enter it like Albany, NY 12207."],
  "facts.car_loans.vin": [/^[A-Za-z0-9]{17}$/, "Enter all 17 letters and numbers, without spaces."],
  "facts.retirement_forms.percentage": [/^\d{1,3}$/, "Enter a whole number, without the % sign."],
  "facts.retirement_forms.roth_year": [/^\d{4}$/, "Enter a year, such as 2015."],
  "facts.new_york.school_district_code": [/^\d{3}$/, "Enter 3 digits."],
  // The first two digits are in the instructions for line 35b of Form 1040.
  "facts.refund.routing_number": [/^(0[1-9]|1[0-2]|2[1-9]|3[0-2])\d{7}$/, "Enter 9 digits. The first two are 01 to 12, or 21 to 32."],
  "facts.refund.account_number": [/^[A-Za-z0-9-]{1,17}$/, "Enter up to 17 letters, digits and hyphens, without spaces."],
};

/** What a browser can fill in, if it knows it. Never a number that identifies someone, and only for the person who is typing. */
export const AUTOFILL: { readonly [fact: string]: string } = {
  "facts.identity.first_name": "given-name",
  "facts.identity.last_name": "family-name",
  "facts.contact.street": "address-line1",
  "facts.contact.apartment": "address-line2",
  "facts.contact.zip_code": "postal-code",
  "facts.contact.city": "address-level2",
  "facts.contact.state": "address-level1",
  "facts.contact.phone": "tel-national",
  "facts.contact.email": "email",
};

/** Short answers that are asked together, each with a short label. */
export type Group = { title: string; hint?: string; labels: Partial<Record<AnswerFact, string>> };

export const GROUPS: readonly Group[] = [
  {
    title: "Full name",
    hint: "As on the Social Security card. Skip the middle initial if there isn’t one.",
    labels: {
      "facts.identity.first_name": "First",
      "facts.identity.middle_initial": "Middle initial",
      "facts.identity.last_name": "Last",
    },
  },
  {
    title: "Mailing address",
    hint: "Use a PO box only if the post office doesn’t deliver to your home. The ZIP code fills in the state.",
    labels: {
      "facts.contact.street": "Street address",
      "facts.contact.apartment": "Apartment (optional)",
      "facts.contact.zip_code": "ZIP code",
      "facts.contact.city": "City or town",
      "facts.contact.state": "State",
    },
  },
  {
    title: "Phone and email",
    hint: "You can skip both. They let a tax agency reach you if it has a question about your return.",
    labels: { "facts.contact.phone": "Daytime phone (optional)", "facts.contact.email": "Email (optional)" },
  },
  {
    title: "Your New York home on December 31",
    labels: {
      "facts.new_york.home_street": "Street address",
      "facts.new_york.home_apartment": "Apartment (optional)",
      "facts.new_york.home_zip_code": "ZIP code",
      "facts.new_york.home_city": "City, village or post office",
    },
  },
  {
    title: "The person who can discuss your return",
    hint: "They choose the PIN, to show who they are.",
    labels: {
      "facts.designee.name": "Name",
      "facts.designee.phone": "Phone",
      "facts.designee.email": "Email",
      "facts.designee.pin": "5-digit PIN",
    },
  },
  {
    title: "Bank account",
    hint: "Include any hyphens in the account number, but not spaces or the check number.",
    labels: { "facts.refund.routing_number": "Routing number (9 digits)", "facts.refund.account_number": "Account number" },
  },
];

/** Labels of what is copied from a form. The engine’s questions are about one box on its own. */
export const LABELS: Partial<Record<AnswerFact, string>> = {
  "facts.w2s.employer_name": "Box c: Employer’s name",
  "facts.w2s.employer_street": "Box c: Street address or PO box",
  "facts.w2s.employer_city": "Box c: City",
  "facts.w2s.employer_state": "Box c: State, in two letters",
  "facts.w2s.employer_zip_code": "Box c: ZIP code",
  "facts.w2s.corrected": "This is a corrected form, with W-2c at the bottom",
  "facts.w2s.statutory_employee": "Box 13: Statutory employee",
  "facts.w2s.retirement_plan": "Box 13: Retirement plan",
  "facts.w2s.third_party_sick_pay": "Box 13: Third-party sick pay",
  "facts.w2s.coded.code": "Code",
  "facts.w2s.coded.amount": "Amount",
  "facts.w2s.other.label": "Label printed beside the amount",
  "facts.w2s.other.amount": "Amount",
  "facts.retirement_forms.payer_address": "Payer’s address, all on one line",
  "facts.retirement_forms.payer_id": "Payer’s TIN, on the left of the form",
  "facts.retirement_forms.account_number": "Account number, near the bottom of the form",
  "facts.retirement_forms.corrected": "“CORRECTED” is checked at the top",
  "facts.retirement_forms.taxable_not_determined": "Box 2b: Taxable amount not determined",
  "facts.retirement_forms.total_distribution": "Box 2b: Total distribution",
  "facts.retirement_forms.code": "Box 7: Distribution code",
  "facts.retirement_forms.ira": "Box 7: IRA/SEP/SIMPLE",
  "facts.retirement_forms.percentage": "Box 9a: Your percentage of total distribution",
  "facts.retirement_forms.employee_contributions": "Box 9b: Total employee contributions",
  "facts.retirement_forms.roth_year": "Box 11: First year of designated Roth contributions",
};

/** The order of boxes that share a number or have none, as on the paper. The engine’s is alphabetical. */
export const IN_ORDER: readonly AnswerFact[] = [
  "facts.dependent.first_name",
  "facts.dependent.last_name",
  "facts.dependent.social_security_number",
  "facts.dependent.birth_date",
  "facts.dependent.relationship",
  "facts.dependent.lived_with_you_all_year",
  "facts.dependent.lived_with_you_most_of_year",
  "facts.dependent.months_lived_with_you",
  "facts.dependent.other_parent_released",
  "facts.dependent.special_released",
  "facts.dependent.special",
  "facts.dependent.only_signed_release",
  "facts.dependent.relative_with_more_income",
  "facts.dependent.ssn_valid_for_work",
  "facts.dependent.full_time_student",
  "facts.dependent.disabled",
  "facts.dependent.care_costs",
  "facts.dependent.gross_income",
  "facts.dependent.over_half_of_support",
  "facts.dependent.special_relative",
  "facts.dependent.kept_up_their_home",
  "facts.dependent.cannot_care_for_self",
  "facts.dependent.citizen_or_national",
  "facts.w2s.employer_name",
  "facts.w2s.employer_street",
  "facts.w2s.employer_city",
  "facts.w2s.employer_state",
  "facts.w2s.employer_zip_code",
  "facts.w2s.statutory_employee",
  "facts.w2s.retirement_plan",
  "facts.w2s.third_party_sick_pay",
  "facts.w2s.coded.code",
  "facts.w2s.coded.amount",
  "facts.w2s.other.label",
  "facts.w2s.other.amount",
  "facts.w2s.other.kind",
  "facts.interest_forms.state_withheld",
  "facts.interest_forms.withheld_state",
  "facts.interest_forms.payer_id",
  "facts.broker_forms.needs_form_8949",
  "facts.broker_forms.has_special_sales",
  "facts.broker_forms.short_proceeds",
  "facts.broker_forms.short_cost",
  "facts.broker_forms.long_proceeds",
  "facts.broker_forms.long_cost",
  "facts.broker_forms.federal_withheld",
  "facts.broker_forms.state_withheld",
  "facts.dividend_forms.state_withheld",
  "facts.dividend_forms.withheld_state",
  "facts.dividend_forms.payer_id",
  "facts.care_providers.name",
  "facts.care_providers.employee",
  "facts.care_providers.street",
  "facts.care_providers.city",
  "facts.care_providers.number",
  "facts.care_providers.amount",
  "facts.students.name",
  "facts.students.number",
  "facts.students.school",
  "facts.students.school_number",
  "facts.students.street",
  "facts.students.city",
  "facts.students.paid_ahead_last_year",
  "facts.students.claimed_four_times",
  "facts.students.half_time_for_degree",
  "facts.students.finished_four_years",
  "facts.students.drug_felony",
  "facts.students.tuition",
  "facts.students.books",
  "facts.students.help",
  "facts.students.unusual",
  "facts.car_loans.qualifies",
  "facts.car_loans.vin",
  "facts.car_loans.interest",
  "facts.other_states.owner",
  "facts.other_states.state",
  "facts.other_states.is_unusual",
  "facts.other_states.pay",
  "facts.other_states.adjustments",
  "facts.other_states.tax",
  "facts.other_states.tax_before_credits",
  "facts.other_states.already_paid",
  "facts.businesses.owner",
  "facts.businesses.work",
  "facts.businesses.is_unusual",
  "facts.businesses.receipts",
  "facts.businesses.costs.kind",
  "facts.businesses.costs.what",
  "facts.businesses.costs.amount",
  "facts.businesses.uses_home_office",
  "facts.businesses.has_unusual_home_office",
  "facts.businesses.office_square_feet",
  "facts.businesses.home_square_feet",
  "facts.businesses.has_car_costs",
  "facts.businesses.has_unusual_car",
  "facts.businesses.business_miles",
  "facts.businesses.commuting_miles",
  "facts.businesses.other_miles",
  "facts.businesses.parking_and_tolls",
  "facts.businesses.car_first_used",
  "facts.businesses.car_used_privately",
  "facts.businesses.has_another_car",
  "facts.businesses.has_mileage_records",
  "facts.businesses.mileage_records_are_written",
  "facts.businesses.code",
  "facts.businesses.name",
  "facts.businesses.ein",
  "facts.businesses.street",
  "facts.businesses.city",
  "facts.businesses.started_this_year",
  "facts.businesses.must_send_1099s",
  "facts.businesses.sends_1099s",
];

/** Questions that only matter to one state's return, on a screen that others see. */
export const STATE_FACTS: { readonly [fact: string]: readonly State[] } = {
  "facts.dependent.cannot_care_for_self": ["MA"],
  "facts.dependent.citizen_or_national": ["NY"],
  "facts.retirement_forms.source": ["NY"],
  "facts.w2s.employer_name": ["NY"],
  "facts.w2s.employer_street": ["NY"],
  "facts.w2s.employer_city": ["NY"],
  "facts.w2s.employer_state": ["NY"],
  "facts.w2s.employer_zip_code": ["NY"],
  "facts.w2s.corrected": ["NY"],
  "facts.retirement_forms.payer_address": ["NY"],
  "facts.retirement_forms.payer_id": ["NY", "MA"],
  "facts.retirement_forms.account_number": ["NY"],
  "facts.retirement_forms.corrected": ["NY"],
  "facts.retirement_forms.total_distribution": ["NY"],
  "facts.retirement_forms.percentage": ["NY"],
  "facts.retirement_forms.employee_contributions": ["NY"],
  "facts.retirement_forms.roth_year": ["NY"],
  "facts.retirement_forms.names_locality": ["NY"],
  "facts.retirement_forms.states.distribution": ["NY"],
  "facts.retirement_forms.massachusetts_source": ["MA"],
  "facts.other_states.adjustments": ["NY"],
  "facts.other_states.tax": ["NY"],
  "facts.other_states.already_paid": ["NY"],
  "facts.other_states.tax_before_credits": ["MA"],
  "facts.unemployment_forms.payer": ["MA"],
  "facts.unemployment_forms.payer_id": ["MA"],
  "facts.interest_forms.massachusetts_bank": ["MA"],
  "facts.interest_forms.withheld_state": ["MA"],
  "facts.interest_forms.payer_id": ["MA"],
  "facts.dividend_forms.withheld_state": ["MA"],
  "facts.dividend_forms.payer_id": ["MA"],
};

/** What a state only wants to see of a 1099-R that has its row in boxes 14 to 16. */
export const ON_STATE_FORM: ReadonlySet<string> = new Set(
  Object.keys(STATE_FACTS).filter((fact) => fact.startsWith("facts.retirement_forms.") && !/source$/.test(fact)),
);

/** What is asked on a later screen than the rest of its form. */
export const ASKED_LATER: ReadonlySet<string> = new Set(SCREENS.flatMap(({ onEach }) => onEach?.ask.map(({ fact }) => fact) ?? []));

/** The questions that bring up a screen. */
export const asList = (onlyIf: Screen["onlyIf"]): readonly AnswerFact[] => (typeof onlyIf === "string" ? [onlyIf] : (onlyIf ?? []));

/** Whether a screen is for a kind of paper form. The children aren’t one. */
export const isPaper = ({ list, onlyIf }: Screen) => list !== undefined && onlyIf === undefined;

/** Questions that no screen above has, so that a new one in the engine is asked straight away. */
export function unplaced(description: Description): FactDescription[] {
  const placed = new Set<string>(SCREENS.flatMap((screen) => screen.facts ?? []));
  return description.facts.filter(
    (fact) => ["household", "return", "person"].includes(fact.of) && !placed.has(fact.fact),
  );
}

export function screensFor(description: Description): readonly Screen[] {
  const facts = unplaced(description).map((fact) => fact.fact);
  return facts.length ? [...SCREENS, { id: "more", title: "More questions", facts }] : SCREENS;
}

/** Words for codes that can't be read as they are. The compiler checks that none is missing. */
const CODES: Pick<
  { [Fact in keyof Codes]: Record<Codes[Fact], string> },
  "facts.filing_status" | "facts.federal_deduction" | "facts.person.home_state" | "facts.person.hsa_coverage" | "facts.new_york_person.city_residence" | "facts.businesses.costs.kind" | "facts.w2s.other.kind" | "facts.w2s.localities.place" | "facts.retirement_forms.code" | "facts.retirement_forms.source" | "facts.deductions.kind" | "facts.contact.state" | "facts.dependent.relationship" | "facts.refund.account_kind" | "facts.massachusetts_person.health_insurance" | "facts.retirement_forms.massachusetts_source"
> = {
  "facts.filing_status": {
    single: "Single",
    married_joint: "Married filing jointly",
    married_separate: "Married filing separately",
    head_of_household: "Head of household",
    surviving_spouse: "Qualifying surviving spouse",
  },
  "facts.federal_deduction": { standard: "The standard deduction", itemized: "My itemized deductions" },
  "facts.person.home_state": HOME_NAMES,
  "facts.new_york_person.city_residence": {
    AllYear: "Yes, for the whole year",
    PartOfYear: "For only part of the year, or I was away from the city nearly all year and kept no home there",
    No: "No",
  },
  "facts.w2s.other.kind": {
    PublicPension414h: "Public employee pension, 414(h)",
    FlexibleBenefits125: "Flexible benefits, IRC 125",
    DisabilityInsurance: "Disability insurance (such as SDI)",
    FamilyLeaveInsurance: "Paid family or medical leave insurance",
    UnionDues: "Union dues",
    TipsOrOvertime: "Tips or overtime pay",
    SomethingElse: "Something else, or I don’t know",
  },
  "facts.retirement_forms.code": {
    Early1: "1",
    EarlyWithException2: "2",
    Normal7: "7",
    DirectRolloverG: "G",
    RothQ: "Q",
    SomethingElse: "Another code, or more than one",
  },
  "facts.retirement_forms.source": {
    GovernmentPension:
      "A pension from New York State, a local government in it, or the federal government or military, including as a former spouse or survivor. Not an IRA, or a 403(b), annuity or 457 plan that you paid into from your salary",
    IraOrRegularPayments:
      "An IRA of your own, or regular payments from any other pension, 401(k), 403(b) or 457 plan, even if you worked for a government",
    SomethingElse:
      "Something else, such as a one-time payment from a plan at work, an annuity you bought, an inherited account, a former spouse’s private plan, the Thrift Savings Plan, or money you put in after retiring",
  },
  "facts.retirement_forms.massachusetts_source": {
    GovernmentPension:
      "A pension from the US government or military, or one that you paid into from Massachusetts or a city, town or county in it, including as a survivor. Not an IRA, the Thrift Savings Plan, or a 403(b) or 457 plan",
    NeverTaxed:
      "An IRA, 401(k) or other pension or plan, if everything paid into it was left out of your Massachusetts income. Massachusetts doesn’t leave out what you pay into an IRA yourself, even if your federal return did",
    SomethingElse:
      "Something else, such as a plan with money that Massachusetts already taxed, a pension from another state, the Thrift Savings Plan, or I don’t know",
  },
  "facts.massachusetts_person.health_insurance": {
    Private: "Private insurance from one company, such as through a job or ConnectorCare, even if the employer is a government",
    TwoPrivate: "Private insurance from two companies, one after the other",
    MassHealth: "MassHealth, but not MassHealth Limited",
    Medicare: "Medicare, with or without a plan that replaces or adds to it",
    Military: "Military insurance, including Tricare and the VA",
    OtherProgram: "Another government program, such as the Indian Health Service (but not the Health Safety Net, which isn’t insurance)",
    Several: "More than one of these kinds, or more than two companies",
    NotAllYear: "I didn’t have insurance that meets the standard for the whole year",
  },
  "facts.person.hsa_coverage": {
    JustMe: "A plan for only me, and my spouse had no family plan, for all 12 months",
    Family: "A family plan, mine or my spouse’s, for all 12 months",
    Other: "None, not for all 12 months, or it changed from one kind to the other",
  },
  "facts.deductions.kind": {
    PropertyTax: "Property tax on a home in the United States, or your share of a co-op’s, which the co-op tells you. If your lender pays it, use what the lender paid in the year (often in box 10 of a 1098). Take off any refund or rebate of this year’s tax, any STAR credit, and charges for services such as trash or water",
    GiftOfMoney: "Money given to a charity in the United States, not to a person or a political group. Take off the value of anything you got for it",
    GiftOfThings: "Things given to a charity, such as used clothes. Enter what they were worth, if that isn’t more than you paid for them",
    Medical: "Medical or dental costs that you paid yourself for you, your spouse if you file jointly, your dependents, or your child whom the other parent claims because of Form 8332, including Medicare premiums taken from Social Security. Leave out anything paid from an HSA or FSA, insurance taken from your pay before tax, long-term care insurance, medicine without a prescription, cosmetic surgery and funerals",
    StateTaxPaidDirectly: "State or city income tax that you paid yourself during the year, whichever year it was for: with a return, when you asked for more time to file, as estimated tax, or with a refund that you applied. Don’t take off any state refund. Leave out penalties and interest",
    UnionDues: "Union dues that aren’t on a W-2, which only New York counts",
    SomethingElse:
      "Something else, such as sales tax instead of state income tax, tax based on a car’s value, property tax in another country, points or mortgage interest not on a 1098, long-term care insurance, interest on money borrowed to invest, a disaster loss, gambling losses, other costs of your job, or gifts that were carried over, that grew in value, to a private foundation, or to a state fund such as New York’s Charitable Gifts Trust Fund",
  },
  "facts.businesses.costs.kind": {
    Advertising: "Advertising, including a website",
    Commissions: "Commissions and fees, such as what an app kept",
    ContractLabor: "People you paid who aren’t your employees",
    Insurance: "Insurance for the business, but not health or car insurance",
    Professional: "Lawyers, accountants and tax preparation for the business",
    Office: "Office costs and postage",
    Supplies: "Supplies",
    Taxes: "Business licenses and taxes, but not income tax",
    Travel: "Travel away from home overnight, but not meals",
    Meals: "Meals on a business trip or with a customer",
    Utilities: "Utilities and phone, for the part that is for business",
    EquipmentRent: "Renting equipment, but not a car",
    Rent: "Renting an office, a studio or other space, but not your home",
    Repairs: "Repairs and maintenance, but not of a car",
    Interest: "Interest on a business loan or card, but not on a car or a mortgage",
    SomethingElse: "Something else, such as software, bank fees or training",
  },
  "facts.contact.state": STATE_NAMES,
  "facts.dependent.relationship": {
    son: "Son",
    daughter: "Daughter",
    stepson: "Stepson",
    stepdaughter: "Stepdaughter",
    foster_child: "Foster child",
    parent: "Parent, but not a stepparent or foster parent",
    parent_in_law: "Mother-in-law or father-in-law",
    grandparent: "Grandparent",
    brother: "Brother or half brother",
    sister: "Sister or half sister",
    grandchild: "Grandchild",
    niece: "Niece",
    nephew: "Nephew",
    other: "Someone else, such as a stepparent, stepbrother, aunt, uncle, foster parent or friend",
  },
  "facts.refund.account_kind": { personal_checking: "My personal checking account", personal_savings: "My personal savings account", paper_check: "A check by mail" },
  "facts.w2s.localities.place": {
    NewYorkCity: "New York City",
    Yonkers: "Yonkers",
    SomewhereElse: "Somewhere else",
  },
};

export function codeName(fact: string, code: string, of = ""): string {
  const names: Record<string, Record<string, string>> = CODES;
  return (isSpouse(of) ? SPOUSE_CODES[fact]?.[code] : undefined) ?? names[fact]?.[code] ?? code;
}

/** The question, with any hint after it, as it is put to the person who is typing, who isn't always who it is about. */
export function questionFor(fact: FactDescription, of: string): string | undefined {
  const spouse: { readonly [fact: string]: string } = SPOUSE_QUESTIONS;
  return (isSpouse(of) ? spouse[fact.fact] : undefined) ?? (fact.hint ? `${fact.question} ${fact.hint}` : (fact.question ?? undefined));
}

/** A question, and what helps to answer it, which comes after the question mark. */
export function inParts(words: string): readonly [question: string, hint: string | undefined] {
  const end = words.indexOf("? ");
  return end < 0 ? [words, undefined] : [words.slice(0, end + 1), words.slice(end + 2)];
}

/** The label of a fact that is copied from a box, or its question. */
export function wording(fact: FactDescription, of: string): string {
  const about = fact.about.replace(/\.$/, "");
  return LABELS[fact.fact as AnswerFact] ?? questionFor(fact, of) ?? (fact.paper ? `Box ${fact.paper}: ${about}` : about);
}

const CLAIMED = "facts.person.can_be_claimed";
const NUMBER_IS_VALID = "facts.person.ssn_valid_for_work";

/** Whether anyone has said yes to this question about the return. */
export function saidYes(description: Description, saved: Saved, name: AnswerFact): boolean {
  const asked = description.facts.find((found) => found.fact === name);
  return asked !== undefined && answerTo(description, saved, asked, "return/r1") === true;
}

const saysDependents = (description: Description, saved: Saved) => saidYes(description, saved, "facts.has_dependents");

/** The relationships that the tests for a child can’t matter for. */
export const NEVER_A_CHILD: ReadonlySet<unknown> = new Set(["parent", "parent_in_law", "grandparent"]);

/**
 * Whether the tests for a child apply, as in the engine’s `us.found.listed_children`: not from 19, unless they are a student under 24 or
 * disabled, and not if they lived with their other parent, who released them with Form 8332.
 */
function isChild({ relationship, birth_date, full_time_student, disabled, ...home }: Item, year: number): boolean {
  if (NEVER_A_CHILD.has(relationship)) return false;
  if (home.lived_with_you_all_year === false && home.lived_with_you_most_of_year === false && home.other_parent_released === true) return false;
  const turned = year - Number(String(birth_date ?? year).slice(0, 4));
  return turned < 19 || disabled !== false || (turned < 24 && full_time_student === true);
}

/** Someone can say yes at first, and then list nobody, or only relatives. */
const hasChildren = (description: Description, saved: Saved) =>
  saysDependents(description, saved) && ((saved.household.dependents as Items | undefined)?.items ?? []).some((item) => isChild(item, saved.year));

/**
 * Whether a question belongs on this screen for this person. Being claimed as a dependent is common only
 * before 24, the latest age for a student (section 152(c)(3) of the Internal Revenue Code). It can happen
 * at any age, so everyone else is still asked, with the other questions that everyone must answer.
 *
 * From 2025, everyone who is 65 needs to say whether their number is valid, and is asked with their
 * birth date. For anyone else, only credits and the deductions for tips and overtime depend on it. People
 * with dependents are asked with their children, those with tips or overtime with those, and the others
 * after their income is known, for the earned income credit.
 */
export function belongs(description: Description, saved: Saved, { fact, of }: { fact: string; of: string }, { asksEveryone, onlyAbove, onlyIf, onEach }: Pick<Screen, "asksEveryone" | "onlyAbove" | "onlyIf" | "onEach">): boolean {
  // It can only decide the credit for someone without children. For a parent, it is just a detail.
  if (fact === ALSO_A_DETAIL) return onlyAbove === undefined || !hasChildren(description, saved);
  if (fact !== CLAIMED && fact !== NUMBER_IS_VALID) return true;
  const birth = description.facts.find((found) => found.fact === "facts.person.birth_date");
  const born = birth && answerTo(description, saved, birth, of);
  if (fact === NUMBER_IS_VALID) {
    const is65 = typeof born === "string" && born < `${saved.year - 64}-01-02`;
    if (saved.year >= 2025 && is65) return onlyAbove === undefined && onlyIf === undefined;
    if (saysDependents(description, saved)) return onlyIf !== undefined && !onEach;
    const later = saidYes(description, saved, "facts.had_tips") || saidYes(description, saved, "facts.had_overtime");
    return later ? onEach !== undefined : onlyAbove !== undefined;
  }
  const young = typeof born === "string" && saved.year - Number(born.slice(0, 4)) < 24;
  return (asksEveryone === true) !== young;
}
