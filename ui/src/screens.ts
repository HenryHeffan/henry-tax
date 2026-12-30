// Which questions go on which screen. The words, boxes and choices come from the engine.
import type { AnswerFact, Codes, Description, FactDescription, ListName } from "./engine/generated/types";

export type Screen = {
  id: string;
  title: string;
  intro?: string;
  /** Questions about the return or the person. The compiler checks that each one exists. */
  facts?: readonly AnswerFact[];
  /** A list of forms in the household. */
  list?: { name: ListName; one: string; add: string };
};

export const SCREENS: readonly Screen[] = [
  {
    id: "you",
    title: "About you",
    facts: [
      "facts.filing_status",
      "facts.person.birth_date",
      "facts.person.blind",
      "facts.person.can_be_claimed",
      "facts.person.nonresident_alien",
      "facts.has_dependents",
    ],
  },
  {
    id: "w2s",
    title: "Your W-2s",
    intro: "Add a W-2 for each job, and copy each box as it is printed. Leave a box empty if it is blank on the paper.",
    list: { name: "w2s", one: "W-2", add: "Add a W-2" },
  },
  {
    id: "interest",
    title: "Your 1099-INTs",
    intro: "Add a 1099-INT for each bank or other payer that paid you interest. If one didn’t send you a form, add one anyway and put the interest in box 1, or in box 3 if it came from US savings bonds or Treasury bonds.",
    list: { name: "interest_forms", one: "1099-INT", add: "Add a 1099-INT" },
  },
  {
    id: "else",
    title: "What else applies",
    intro: "We can’t handle most of these yet. If you answer yes, we’ll say what it means for your return.",
    facts: [
      "facts.has_other_income",
      "facts.has_adjustments",
      "facts.itemizes",
      "facts.has_tips_overtime_or_car_loan",
      "facts.has_other_credits",
      "facts.had_marketplace_insurance",
      "facts.transferred_vehicle_credit",
      "facts.kept_incentive_stock",
      "facts.has_foreign_accounts",
      "facts.person.had_church_pay",
      "facts.person.had_foreign_government_pay",
      "facts.owes_other_taxes",
      "facts.made_other_payments",
    ],
  },
  {
    id: "new-york",
    title: "New York",
    facts: [
      "facts.new_york_person.state_resident_all_year",
      "facts.new_york_person.city_resident_all_year",
      "facts.new_york_person.city_resident_part_of_year",
      "facts.new_york_person.city_home_for_184_days",
      "facts.new_york_person.lived_or_worked_in_yonkers",
      "facts.new_york.has_other_changes",
      "facts.new_york.has_other_credits",
      "facts.new_york.owes_use_tax",
    ],
  },
];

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
  "facts.filing_status" | "facts.w2s.other.kind" | "facts.w2s.localities.place"
> = {
  "facts.filing_status": {
    single: "Single",
    married_joint: "Married filing jointly",
    married_separate: "Married filing separately",
    head_of_household: "Head of household",
    surviving_spouse: "Qualifying surviving spouse",
  },
  "facts.w2s.other.kind": {
    PublicPension414h: "Public employee pension, 414(h)",
    FlexibleBenefits125: "Flexible benefits, IRC 125",
    DisabilityInsurance: "Disability insurance (such as SDI)",
    FamilyLeaveInsurance: "Paid family leave insurance",
    UnionDues: "Union dues",
    SomethingElse: "Something else, or I don’t know",
  },
  "facts.w2s.localities.place": {
    NewYorkCity: "New York City",
    Yonkers: "Yonkers",
    SomewhereElse: "Somewhere else",
  },
};

export function codeName(fact: string, code: string): string {
  const names: Record<string, Record<string, string>> = CODES;
  return names[fact]?.[code] ?? code;
}
