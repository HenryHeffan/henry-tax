// @vitest-environment jsdom
// Families, entered through the real screens and compared with the cases that someone worked out by hand.
import { screen, waitFor, within } from "@testing-library/react";
import { expect, test } from "vitest";
import { showAmount } from "./amounts";
import { card, fillIn, go, kept, open, put, question, read } from "./journey";
import type { Item, Items, Saved } from "./saved";
import { HOME } from "./states";

const FAMILIES = [
  "us-2023-couple-refund-from-payroll-tax",
  "us-2024-couple-child-credits-phase-out",
  "us-2025-couple-child-without-work-ssn-and-student",
  "us-2025-couple-seven-children-refund",
  "us-2023-head-of-household-new-baby",
  "us-2024-single-parent-paid-half-or-less",
  "us-2024-head-of-household-grown-student-and-disabled-child",
  "us-2025-couple-under-25-only-child-without-work-ssn",
  "us-2025-couple-parent-and-child",
  "us-2025-couple-childcare-two-children",
  "us-2023-couple-savers-credit-after-withdrawals",
  "us-2024-couple-savers-credit-limited-by-tax",
  "us-2025-couple-savers-credit-one-student",
  "us-2025-couple-childcare-benefits-two-children",
  "us-2023-couple-childcare-benefits-no-credit",
  "us-2024-couple-childcare-child-turns-13",
  "us-2023-head-of-household-childcare-limited-by-tax",
  "us-2025-couple-childcare-lower-earner",
  "us-2024-couple-childcare-two-providers-exact",
  "us-2024-single-parent-childcare-top-of-bracket",
  "us-2023-couple-two-students-one-for-each-credit",
  "us-2024-head-of-household-four-credits-in-order",
  "us-2023-head-of-household-parent-in-own-home",
  "us-2024-head-of-household-grandparent",
  "us-2025-single-brother-and-parent-in-law-elsewhere",
  "us-2023-single-parent-elsewhere-earned-income-credit",
  "us-ny-2023-head-of-household-grandchild-earned-income-credit",
  "us-ma-2024-head-of-household-niece-and-nephew",
  "us-ny-2025-couple-brother-and-grandchild",
  "us-ny-2024-head-of-household-sister-in-college-earned-income-credit",
  "us-ny-2024-head-of-household-daughter-there-8-months",
  "us-ma-2023-head-of-household-child-there-over-half-with-childcare",
  "us-ny-2025-head-of-household-nephew-moved-in",
  "us-ny-2023-single-son-of-17-released-on-form-8332",
  "us-2025-single-daughter-released-low-wages",
  "us-ma-2024-single-son-who-needs-care-released-by-other-parent",
  "us-ma-2024-head-of-household-daughter-claimed-by-other-parent",
  "us-ny-2025-head-of-household-daughter-who-died-in-march",
  "us-ny-2025-head-of-household-childcare-son-claimed-by-other-parent",
];

for (const id of FAMILIES) {
  test(`${id}, entered on the screens`, { timeout: 60_000 }, async () => {
    const wanted = read(id);
    const user = await open(wanted.year);
    // There is no state return for them, so that only the federal one is compared.
    await fillIn(user, wanted, null);
    const value = (fact: string) => String(wanted.expect.find((expected) => expected.fact === fact)?.value);
    const [refund, owed] = [value("us.refund"), value("us.amount_owed")];
    const line = refund === "0" ? `You owe ${showAmount(owed)}` : `Refund ${showAmount(refund)}`;
    await waitFor(() => expect(card("Federal")).toBe(`Federal${line}`));
  });
}

const asks = (name: string) => document.querySelector(`[data-fact="facts.dependent.${name}"]`) !== null;
const child = (saved: Saved) => (saved.household.dependents as Items).items;
const claimed = (saved: Saved) => (saved.household.returns as Item[])[0]?.dependents;
const saved = () => kept.get(2025) as Saved;

test("only people with dependents see the screen, and only what matters is asked about a child", { timeout: 30_000 }, async () => {
  const user = await open(2025);
  const nav = () => within(screen.getByRole("navigation"));
  expect(nav().queryByRole("button", { name: "Your dependents" })).toBeNull();
  await put(user, question("facts.has_dependents", "return/r1"), true);
  await put(user, question("facts.filing_status", "return/r1"), "married_joint");
  await go(user, "Your dependents");
  await user.click(screen.getByRole("button", { name: "Add a person" }));
  await waitFor(() => expect(claimed(saved())).toEqual(["d1"]));
  await waitFor(() => expect(asks("birth_date")).toBe(true));
  expect(asks("full_time_student")).toBe(false);
  expect(asks("disabled")).toBe(false);

  await put(user, question("facts.dependent.birth_date", "dependent/d1"), "2005-05-05");
  await waitFor(() => expect(asks("full_time_student")).toBe(true));
  await put(user, question("facts.dependent.full_time_student", "dependent/d1"), false);
  await waitFor(() => expect(asks("disabled")).toBe(true));

  // The return and the list never disagree about who the children are.
  await user.click(screen.getByRole("button", { name: "Add a person" }));
  await waitFor(() => expect(claimed(saved())).toEqual(["d1", "d2"]));
  await user.click(screen.getByRole("button", { name: "Remove Person 2" }));
  await waitFor(() => expect(claimed(saved())).toEqual(["d1"]));
  expect(child(saved()).map(({ id }) => id)).toEqual(["d1"]);

  // It isn't one of the paper forms.
  await go(user, "Your forms");
  expect(document.querySelector('label[data-list="dependent"]')).toBeNull();
});

test("each state only asks its own questions about a child", { timeout: 30_000 }, async () => {
  const user = await open(2025);
  await put(user, question(HOME, "person/p1"), "NY");
  await put(user, question("facts.has_dependents", "return/r1"), true);
  await put(user, question("facts.filing_status", "return/r1"), "married_joint");
  await go(user, "Your dependents");
  await user.click(screen.getByRole("button", { name: "Add a person" }));
  await waitFor(() => expect(asks("birth_date")).toBe(true));
  await put(user, question("facts.dependent.birth_date", "dependent/d1"), "2010-05-05");
  // The engine works out every state, so it needs the answer even here.
  await waitFor(() => expect(document.querySelector('.summary[aria-busy="false"]')).toBeTruthy());
  expect(asks("cannot_care_for_self")).toBe(false);
  // It comes up as soon as the child is known to count, before any income is.
  await put(user, question("facts.dependent.relationship", "dependent/d1"), "daughter");
  await put(user, question("facts.dependent.lived_with_you_all_year", "dependent/d1"), true);
  await put(user, question("facts.dependent.special", "dependent/d1"), false);
  await waitFor(() => expect(asks("citizen_or_national")).toBe(true));
  await put(user, question("facts.dependent.birth_date", "dependent/d1"), "2008-12-31");
  await waitFor(() => expect(asks("citizen_or_national")).toBe(false));
  await put(user, question("facts.dependent.birth_date", "dependent/d1"), "2010-05-05");

  await go(user, "About you");
  await put(user, question(HOME, "person/p1"), "MA");
  await go(user, "Your dependents");
  await waitFor(() => expect(asks("cannot_care_for_self")).toBe(true));
  expect(asks("citizen_or_national")).toBe(false);
  await put(user, question("facts.dependent.birth_date", "dependent/d1"), "2013-01-01");
  await waitFor(() => expect(asks("cannot_care_for_self")).toBe(false));
});

test("a parent brings up the questions for a relative, not the ones for a child", { timeout: 30_000 }, async () => {
  const user = await open(2025);
  await put(user, question("facts.has_dependents", "return/r1"), true);
  await put(user, question("facts.filing_status", "return/r1"), "single");
  await go(user, "Your dependents");
  await user.click(screen.getByRole("button", { name: "Add a person" }));
  await waitFor(() => expect(asks("relationship")).toBe(true));
  await put(user, question("facts.dependent.relationship", "dependent/d1"), "parent");
  await waitFor(() => expect(asks("special")).toBe(false));
  await put(user, question("facts.dependent.birth_date", "dependent/d1"), "1950-05-05");
  await waitFor(() => expect(asks("gross_income")).toBe(true));
  for (const name of ["over_half_of_support", "special_relative", "lived_with_you_most_of_year"]) expect(asks(name)).toBe(true);
  for (const name of ["special", "lived_with_you_all_year", "full_time_student", "kept_up_their_home"]) expect(asks(name)).toBe(false);

  // Only a parent who lives somewhere else can have a home that the filer keeps up.
  await put(user, question("facts.dependent.lived_with_you_most_of_year", "dependent/d1"), false);
  await put(user, question("facts.dependents.complete", "household"), true);
  await waitFor(() => expect(asks("kept_up_their_home")).toBe(true));

  await put(user, question("facts.dependent.relationship", "dependent/d1"), "daughter");
  await put(user, question("facts.dependent.birth_date", "dependent/d1"), "2015-05-05");
  await waitFor(() => expect(asks("special")).toBe(true));
});

test("only a child who isn’t someone’s own brings up the income of other relatives", { timeout: 30_000 }, async () => {
  const user = await open(2025);
  await put(user, question("facts.has_dependents", "return/r1"), true);
  await put(user, question("facts.filing_status", "return/r1"), "married_joint");
  await go(user, "Your dependents");
  await user.click(screen.getByRole("button", { name: "Add a person" }));
  await waitFor(() => expect(asks("relationship")).toBe(true));
  await put(user, question("facts.dependent.relationship", "dependent/d1"), "daughter");
  await put(user, question("facts.dependent.birth_date", "dependent/d1"), "2015-05-05");
  await waitFor(() => expect(asks("special")).toBe(true));
  await waitFor(() => expect(document.querySelector('.summary[aria-busy="false"]')).toBeTruthy());
  expect(asks("relative_with_more_income")).toBe(false);

  await put(user, question("facts.dependent.relationship", "dependent/d1"), "grandchild");
  await waitFor(() => expect(asks("relative_with_more_income")).toBe(true));
  expect(asks("gross_income")).toBe(false);

  // A grown one is a relative instead.
  await put(user, question("facts.dependent.birth_date", "dependent/d1"), "1990-05-05");
  await waitFor(() => expect(asks("disabled")).toBe(true));
  await put(user, question("facts.dependent.disabled", "dependent/d1"), false);
  await waitFor(() => expect(asks("gross_income")).toBe(true));
  expect(asks("relative_with_more_income")).toBe(false);
});

test("a child who wasn’t there all year brings up half of the year", { timeout: 30_000 }, async () => {
  const user = await open(2024);
  await put(user, question("facts.has_dependents", "return/r1"), true);
  await put(user, question("facts.filing_status", "return/r1"), "married_joint");
  await go(user, "Your dependents");
  await user.click(screen.getByRole("button", { name: "Add a person" }));
  await waitFor(() => expect(asks("relationship")).toBe(true));
  await put(user, question("facts.dependent.relationship", "dependent/d1"), "son");
  await put(user, question("facts.dependent.birth_date", "dependent/d1"), "2015-05-05");
  await put(user, question("facts.dependent.lived_with_you_all_year", "dependent/d1"), true);
  await waitFor(() => expect(document.querySelector('.summary[aria-busy="false"]')).toBeTruthy());
  expect(asks("lived_with_you_most_of_year")).toBe(false);
  await put(user, question("facts.dependent.lived_with_you_all_year", "dependent/d1"), false);
  await waitFor(() => expect(asks("lived_with_you_most_of_year")).toBe(true));
  // Form 8332 only matters for a parent who had their child for half of the year or less.
  expect(asks("other_parent_released")).toBe(false);
  await put(user, question("facts.dependent.lived_with_you_most_of_year", "dependent/d1"), false);
  await waitFor(() => expect(asks("other_parent_released")).toBe(true));
  expect(asks("special_released")).toBe(false);
  await put(user, question("facts.dependent.other_parent_released", "dependent/d1"), true);
  await waitFor(() => expect(asks("special_released")).toBe(true));
  // Only the forms need the months.
  expect(asks("months_lived_with_you")).toBe(false);
});

test("someone is told why childcare lowers no tax", { timeout: 60_000 }, async () => {
  const wanted = read("us-2025-couple-childcare-two-children");
  const user = await open(2025);
  await fillIn(user, wanted, null);
  const note = () => document.querySelector('[data-care="none"]')?.textContent ?? "";
  await go(user, "Childcare");
  expect(note()).toBe("");
  await go(user, "Your dependents");
  for (const id of ["d1", "d2"]) await put(user, question("facts.dependent.care_costs", `dependent/${id}`), "0");
  await go(user, "Childcare");
  await waitFor(() => expect(note()).toContain("while they were under 13"));
});

test("someone whose employer paid for childcare is told why there is no credit", { timeout: 60_000 }, async () => {
  const user = await open(2023);
  await fillIn(user, read("us-2023-couple-childcare-benefits-no-credit"), null);
  await go(user, "Childcare");
  await waitFor(() => expect(document.querySelector('[data-care="none"]')?.textContent).toContain("as much as the credit allows"));
});
