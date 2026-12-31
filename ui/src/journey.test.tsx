// @vitest-environment jsdom
// What the screens ask, and what they do with the answers.
import { cleanup, screen, waitFor, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { expect, test, vi } from "vitest";
import { card, fillIn, go, kept, open, put, question, read, show } from "./journey";
import type { Items, Saved } from "./saved";

test("nothing is assumed, and the review page leads to each question", async () => {
  const user = await open(2025);
  await waitFor(() => expect(card("Federal")).toMatch(/answers still needed$/));
  await go(user, "Review");
  await user.click(await screen.findByRole("button", { name: "When were you born?" }));
  expect(document.activeElement).toBe(question("facts.person.birth_date", "person/p1"));
  await go(user, "Review");
  await user.click(await screen.findByRole("button", { name: "Have you listed every W-2?" }));
  expect(screen.getByRole("heading", { level: 1, name: "Your forms" })).toBeTruthy();
});

test("nobody is asked about what doesn't apply to them", { timeout: 60_000 }, async () => {
  const wanted = read("us-ny-2025-city-two-jobs");
  const user = await open(wanted.year);
  expect(screen.queryByRole("button", { name: "New York" })).toBeNull();
  expect(screen.queryByRole("button", { name: "Your W-2s" })).toBeNull();
  // Only people who are 65 are asked what kind of Social Security number they have.
  expect(await fillIn(user, wanted, null)).toEqual(["facts.person.ssn_valid_for_work of person/p1"]);
  // Without New York its questions, its screen and its result aren't there.
  expect(card("New York State and City")).toBeUndefined();
  expect(screen.queryByRole("button", { name: "New York" })).toBeNull();
  await go(user, "Review");
  expect(screen.queryByRole("heading", { name: "Still needed" })).toBeNull();
  // They live in New Jersey and work in New York, and we can't do either return.
  expect(screen.getByText(/return for New Jersey yet/)).toBeTruthy();
  expect(screen.getByText(/also show New York, where you say you weren’t a resident/)).toBeTruthy();
  await go(user, "About you");
  await put(user, question("facts.person.birth_date", "person/p1"), "1950-02-03");
  await waitFor(() => expect(question("facts.person.ssn_valid_for_work", "person/p1")).toBeTruthy());
});

test("a spouse can come and go", async () => {
  const user = await open(2025);
  const status = (value: string) => put(user, question("facts.filing_status", "return/r1"), value);
  const born = () => document.querySelector<HTMLInputElement>('[data-fact="facts.person.birth_date"][data-of="person/p2"] input');
  await status("married_joint");
  await waitFor(() => expect(born()).toBeTruthy());
  await put(user, question("facts.person.birth_date", "person/p2"), "1980-01-02");
  await go(user, "Your forms");
  await user.click(screen.getByLabelText(/^W-2/));
  await go(user, "Your W-2s");
  await user.click(within(question("facts.w2s.owner", "w2s/w1")).getByLabelText("Your spouse"));
  // Nobody's form is left out quietly: it asks whose it is again.
  await go(user, "About you");
  await status("single");
  await waitFor(() => expect(born()).toBeNull());
  await go(user, "Your W-2s");
  expect(question("facts.w2s.owner", "w2s/w1").querySelector(":checked")).toBeNull();
  await go(user, "About you");
  await status("married_joint");
  await waitFor(() => expect(born()?.value).toBe("1980-01-02"));
});

test("what we can't handle says why", async () => {
  const user = await open(2025);
  await put(user, question("facts.filing_status", "return/r1"), "married_separate");
  await waitFor(() => expect(card("Federal")).toContain("So far we handle single filers, couples who file jointly, and heads of household who were unmarried, list a child or relative who lived with them and paid more than half the cost of their home, or did that for a parent who lived somewhere else."));
});

test("an amount that can't be read is an unanswered question, not the last good amount", async () => {
  const user = await open(2025);
  await go(user, "Your forms");
  await user.click(screen.getByLabelText(/^W-2/));
  await go(user, "Your W-2s");
  const wages = () => question("facts.w2s.wages", "w2s/w1").querySelector("input")!;
  const saved = () => ((kept.get(2025) as Saved).household.w2s as Items).items[0]!.wages;
  await user.type(wages(), "60,000");
  expect(saved()).toBe("60000");
  await user.type(wages(), "x");
  await user.tab();
  expect(saved()).toBeUndefined();
  expect(screen.getByText("Enter an amount such as 1,234.56.")).toBeTruthy();

  // Saying the form is copied makes empty boxes blank. Before that they are unanswered.
  await user.clear(wages());
  expect(saved()).toBeUndefined();
  await user.click(screen.getByRole("button", { name: "That’s everything on W-2 1" }));
  expect(saved()).toBeNull();
});

test("each year keeps its own answers", async () => {
  const user = await open(2025);
  await put(user, question("facts.has_dependents", "return/r1"), false);
  await user.selectOptions(screen.getByLabelText("Tax year"), "2024");
  await waitFor(() => expect(question("facts.has_dependents", "return/r1").querySelector(":checked")).toBeNull());
  await user.selectOptions(screen.getByLabelText("Tax year"), "2025");
  await waitFor(() => expect(question("facts.has_dependents", "return/r1").querySelector(":checked")).toBeTruthy());
});

test("someone who paid tax directly is asked how much, and nobody else is", async () => {
  const user = await open(2025);
  const steps = () => within(screen.getByRole("navigation")).queryByRole("button", { name: "Tax you paid yourself" });
  await go(user, "What else applies");
  expect(steps()).toBeNull();
  const paid = () => question("facts.made_other_payments", "return/r1");
  await user.click(paid().querySelector("input")!);
  await waitFor(() => expect(steps()).toBeTruthy());
  await go(user, "Tax you paid yourself");
  const amount = question("facts.estimated_payments", "return/r1").querySelector("input")!;
  expect(amount.type).not.toBe("checkbox");
  await user.type(amount, "1,000");
  await waitFor(() => expect((kept.get(2025) as Saved).household.returns).toMatchObject([{ estimated_payments: "1000" }]));
});

test("someone new chooses a year before anything else", async () => {
  const user = userEvent.setup();
  show();
  const start = async () => (await screen.findByRole("button", { name: "Start" })) as HTMLButtonElement;
  expect((await start()).disabled).toBe(true);
  expect(screen.getAllByRole("radio").filter((year) => (year as HTMLInputElement).checked)).toEqual([]);
  await user.click(screen.getByLabelText("2023"));
  await user.click(await start());
  expect(await screen.findByLabelText("Which state was your permanent home all year?")).toBeTruthy();
});

test("the state someone lived in decides whose returns they get", async () => {
  const user = await open(2025);
  const words = "Which state was your permanent home all year?";
  const state = (person = "p1") => question("facts.person.home_state", `person/${person}`);
  await go(user, "Review");
  await user.click(await screen.findByRole("button", { name: words }));
  expect(document.activeElement?.id).toBe("facts.person.home_state:person/p1");

  await put(user, state(), "NJ");
  expect(screen.getByText(/return for New Jersey yet/)).toBeTruthy();
  expect(card("New York State and City")).toBeUndefined();
  await put(user, question("facts.filing_status", "return/r1"), "married_joint");
  await waitFor(() => expect(state("p2")).toBeTruthy());
  await put(user, state("p2"), "NY");
  await waitFor(() => expect(card("New York State and City")).toBeTruthy());

  // Nothing is answered until they say what else it was.
  await put(user, state("p2"), "other");
  await waitFor(() => expect((kept.get(2025) as Saved).household.people).not.toMatchObject([{}, { home_state: "NY" }]));
  await user.click(within(state("p2")).getByLabelText(/^They moved/));
  expect(screen.getByText(/homes in more than one state/)).toBeTruthy();
  expect(card("New York State and City")).toBeUndefined();
  await put(user, state("p2"), "NJ");
  expect(within(state("p2")).queryByText("What fits you best?")).toBeNull();
  await put(user, state(), "other");
  await user.click(within(state()).getByLabelText(/wasn’t in any state/));
  expect(screen.queryByText(/homes in more than one state/)).toBeNull();

  // Going back to no answer is asked about again.
  await put(user, state(), "");
  await go(user, "Review");
  expect(await screen.findByRole("button", { name: words })).toBeTruthy();
});

test("New York doesn't ask again where someone lived", async () => {
  const user = await open(2025);
  await waitFor(() => expect(question("facts.person.home_state", "person/p1")).toBeTruthy());
  await put(user, question("facts.person.home_state", "person/p1"), "NY");
  await go(user, "New York");
  const asked = () => [...document.querySelectorAll<HTMLElement>("main [data-fact]")].map((one) => one.dataset.fact);
  await waitFor(() => expect(asked()).toContain("facts.new_york_person.city_residence"));
  expect(asked()).not.toContain("facts.person.home_state");
  // Someone who lived there all year isn't asked about a second home in it.
  await put(user, question("facts.new_york_person.city_residence", "person/p1"), "AllYear");
  await waitFor(() => expect(asked()).not.toContain("facts.new_york_person.has_city_living_quarters"));
  await put(user, question("facts.new_york_person.city_residence", "person/p1"), "No");
  await waitFor(() => expect(asked()).toContain("facts.new_york_person.has_city_living_quarters"));
  expect(asked()).not.toContain("facts.new_york_person.days_in_city");
  await put(user, question("facts.new_york_person.has_city_living_quarters", "person/p1"), true);
  await waitFor(() => expect(asked()).toContain("facts.new_york_person.days_in_city"));
});

test("a Massachusetts resident gets its questions, and nobody else does", async () => {
  const user = await open(2025);
  const asked = (fact: string, of: string) => document.querySelector(`[data-fact="${fact}"][data-of="${of}"]`);
  await go(user, "Your forms");
  await user.click(screen.getByLabelText(/^1099-INT/));
  await go(user, "Your 1099-INTs");
  const bank = () => asked("facts.interest_forms.massachusetts_bank", "interest_forms/i1");
  expect(bank()).toBeNull();
  expect(screen.queryByRole("button", { name: "Massachusetts" })).toBeNull();

  await go(user, "About you");
  await put(user, question("facts.person.home_state", "person/p1"), "MA");
  await waitFor(() => expect(card("Massachusetts")).toBeTruthy());
  expect(card("New York State and City")).toBeUndefined();
  await go(user, "Massachusetts");
  await waitFor(() => expect(asked("facts.massachusetts.rent", "return/r1")).toBeTruthy());
  // These wait until something shows that they matter.
  expect(asked("facts.massachusetts.has_high_housing_costs", "return/r1")).toBeNull();
  expect(asked("facts.massachusetts.has_bond_fund_dividends", "return/r1")).toBeNull();
  expect(asked("facts.massachusetts.refund_applied", "return/r1")).toBeNull();
  await go(user, "Your 1099-INTs");
  await waitFor(() => expect(bank()).toBeTruthy());
  // The state and the payer's number only matter if tax was withheld.
  const state = () => asked("facts.interest_forms.withheld_state", "interest_forms/i1");
  const number = () => asked("facts.interest_forms.payer_id", "interest_forms/i1");
  expect(state()).toBeNull();
  expect(number()).toBeNull();
  await put(user, question("facts.interest_forms.state_withheld", "interest_forms/i1"), "12.40");
  await waitFor(() => expect(state()).toBeTruthy());
  await put(user, question("facts.interest_forms.withheld_state", "interest_forms/i1"), "MA");
  await waitFor(() => expect(number()).toBeTruthy());
});

test("foreign accounts and digital assets each need their own answer", async () => {
  const user = await open(2025);
  const asked = (fact: string) => document.querySelector(`[data-fact="facts.${fact}"]`) !== null;
  const report = () => document.querySelector('[data-foreign="report"]');
  await go(user, "Questions everyone must answer");
  for (const fact of ["had_digital_assets", "had_foreign_account", "has_foreign_trust", "has_large_foreign_assets", "has_foreign_fund_or_company"]) {
    expect(within(question(`facts.${fact}`, "return/r1")).getAllByRole("radio")).toHaveLength(2);
  }
  // Nothing on this screen answers them all at once.
  expect(screen.queryByRole("button", { name: /^None of the/ })).toBeNull();
  expect(asked("must_report_foreign_accounts")).toBe(false);
  await put(user, question("facts.had_foreign_account", "return/r1"), true);
  await waitFor(() => expect(asked("must_report_foreign_accounts")).toBe(true));
  expect(report()).toBeNull();
  await put(user, question("facts.must_report_foreign_accounts", "return/r1"), true);
  expect(report()?.textContent).toMatch(/FinCEN Form 114/);
  await go(user, "Review");
  expect(report()).toBeTruthy();
});

test("both kinds of IRA are asked about, but only for someone who put money in", async () => {
  const user = await open(2025);
  const nav = () => within(screen.getByRole("navigation"));
  expect(nav().queryByRole("button", { name: "Money you put into IRAs" })).toBeNull();
  await go(user, "What else applies");
  await put(user, question("facts.put_money_in_ira", "return/r1"), true);
  await go(user, "Money you put into IRAs");
  await waitFor(() => question("facts.person.ira_contributions", "person/p1"));
  await waitFor(() => question("facts.person.roth_ira_contributions", "person/p1"));
});

test("the IRA screen says what can't be deducted", async () => {
  const user = await open(2025);
  await fillIn(user, read("us-ny-2025-ira-and-student-loan-both-reduced"));
  await go(user, "Money you put into IRAs");
  await waitFor(() => expect(document.querySelector('[data-ira="p1"]')?.textContent).toMatch(/we deduct \$750\b.*other \$3,551\b/));
});

test("only what applies to an HSA is asked", async () => {
  const user = await open(2025);
  await fillIn(user, read("us-ny-2025-ira-and-student-loan-both-reduced"));
  await go(user, "What else applies");
  await put(user, question("facts.had_hsa", "return/r1"), true);
  await go(user, "Your health savings account");
  const asked = (fact: string) => document.querySelector(`[data-fact="facts.person.${fact}"]`) !== null;
  await waitFor(() => question("facts.person.hsa_contributions", "person/p1"));
  expect(asked("hsa_coverage") || asked("hsa_only_for_medical")).toBe(false);
  await put(user, question("facts.person.hsa_contributions", "person/p1"), "0");
  await put(user, question("facts.person.hsa_withdrawals", "person/p1"), "500");
  await waitFor(() => expect(asked("hsa_only_for_medical")).toBe(true));
  expect(asked("hsa_coverage")).toBe(false);
  await put(user, question("facts.person.hsa_contributions", "person/p1"), "1000");
  await waitFor(() => expect(asked("hsa_coverage")).toBe(true));
});

test("tips and overtime are asked about on each W-2, and only what someone had", async () => {
  const user = await open(2025);
  await go(user, "Your forms");
  await user.click(screen.getByLabelText(/^W-2/));
  await go(user, "Your W-2s");
  expect(document.querySelector('[data-fact="facts.w2s.qualified_tips"]')).toBeNull();
  await put(user, question("facts.w2s.complete", "household"), true);
  await go(user, "What else applies");
  await put(user, question("facts.had_tips", "return/r1"), true);
  await go(user, "Tips and overtime");
  await put(user, question("facts.w2s.qualified_tips", "w2s/w1"), "1000");
  expect(document.querySelector('[data-fact="facts.w2s.qualified_overtime"]')).toBeNull();
  // Whether their number is valid for work now matters, for someone who is young and has no children.
  await waitFor(() => question("facts.person.ssn_valid_for_work", "person/p1"));
  await go(user, "Your W-2s");
  expect(document.querySelector('[data-fact="facts.w2s.qualified_tips"]')).toBeNull();
  // The review leads to the screen that asks.
  await go(user, "What else applies");
  await put(user, question("facts.had_overtime", "return/r1"), true);
  await go(user, "Review");
  await user.click(await screen.findByRole("button", { name: /^W-2 1: How much qualified overtime/ }));
  expect(screen.getByRole("heading", { level: 1, name: "Tips and overtime" })).toBeTruthy();
});

test("only a year with a list of tax withheld asks for the payer’s number", async () => {
  for (const [year, asks] of [[2024, false], [2025, true]] as const) {
    const user = await open(year);
    await put(user, question("facts.person.home_state", "person/p1"), "MA");
    await go(user, "Your forms");
    await user.click(screen.getByLabelText(/^1099-DIV/));
    await go(user, "Your 1099-DIVs");
    await put(user, question("facts.dividend_forms.state_withheld", "dividend_forms/d1"), "7.20");
    await waitFor(() => question("facts.dividend_forms.withheld_state", "dividend_forms/d1"));
    await put(user, question("facts.dividend_forms.withheld_state", "dividend_forms/d1"), "MA");
    await waitFor(() => expect(document.querySelector('[data-fact="facts.dividend_forms.payer_id"]') !== null).toBe(asks));
    cleanup();
    kept.clear();
  }
});

test("removing a form only asks first when something would be lost", async () => {
  const confirm = vi.spyOn(window, "confirm").mockReturnValue(false);
  const user = await open(2025);
  const w2 = () => screen.getByLabelText<HTMLInputElement>(/^W-2/);
  await go(user, "Your forms");
  await user.click(w2());
  await user.click(w2());
  expect(w2().checked).toBe(false);

  await user.click(w2());
  await go(user, "Your W-2s");
  await user.click(screen.getByRole("button", { name: "Add a W-2" }));
  await user.click(screen.getByRole("button", { name: "Remove W-2 2" }));
  expect(screen.queryByRole("button", { name: "Remove W-2 2" })).toBeNull();
  // An empty row is nothing to lose, but an amount in one is.
  await user.click(screen.getAllByRole("button", { name: /^Add a row/ })[0]!);
  await go(user, "Your forms");
  await user.click(w2());
  expect(w2().checked).toBe(false);
  expect(confirm).not.toHaveBeenCalled();

  await user.click(w2());
  await go(user, "Your W-2s");
  await user.type(question("facts.w2s.wages", "w2s/w1").querySelector("input")!, "5");
  await user.click(screen.getByRole("button", { name: "Remove W-2 1" }));
  expect(confirm).toHaveBeenCalledTimes(1);
  expect(screen.getByRole("button", { name: "Remove W-2 1" })).toBeTruthy();
  confirm.mockRestore();
});

test("a spouse is asked about as someone else, and about the filer's state first", async () => {
  const user = await open(2025);
  await put(user, question("facts.filing_status", "return/r1"), "married_joint");
  const state = (person: string) => question("facts.person.home_state", `person/${person}`);
  await waitFor(() => expect(within(state("p2")).getByLabelText("Which state was your spouse’s permanent home all year?")).toBeTruthy());
  await put(user, state("p1"), "NY");
  const same = "Was New York also your spouse’s permanent home all year?";
  await user.click(within(within(state("p2")).getByRole("group", { name: same })).getByLabelText("Yes"));
  await waitFor(() => expect((kept.get(2025) as Saved).household.people).toMatchObject([{ home_state: "NY" }, { home_state: "NY" }]));
  expect(state("p2").querySelector("select")).toBeNull();
  // Saying no isn't an answer until they say where.
  await user.click(within(state("p2")).getByLabelText("No"));
  expect((kept.get(2025) as Saved).household.people).not.toMatchObject([{}, { home_state: "NY" }]);
  await user.selectOptions(state("p2").querySelector("select")!, "NJ");
  await waitFor(() => expect((kept.get(2025) as Saved).household.people).toMatchObject([{ home_state: "NY" }, { home_state: "NJ" }]));
  expect(screen.getByLabelText("When was your spouse born?")).toBeTruthy();
});

test("only someone young is asked early whether they could be a dependent", async () => {
  const user = await open(2025);
  const asked = () => document.querySelector('[data-fact="facts.person.can_be_claimed"]');
  const born = (date: string) => put(user, question("facts.person.birth_date", "person/p1"), date);
  // 24 at the end of the year, and then 23.
  await born("2001-12-31");
  expect(asked()).toBeNull();
  await born("2002-01-01");
  await waitFor(() => expect(asked()).toBeTruthy());
  await go(user, "Questions everyone must answer");
  expect(asked()).toBeNull();
  expect(document.querySelector('[data-fact="facts.had_digital_assets"]')).toBeTruthy();
  await go(user, "About you");
  await born("1980-01-01");
  await go(user, "Questions everyone must answer");
  await waitFor(() => expect(asked()).toBeTruthy());
  // A link from the review goes to the screen that asks it.
  await go(user, "Review");
  await user.click(await screen.findByRole("button", { name: /claim you as a dependent/ }));
  expect(document.activeElement?.id).toBe("facts.person.can_be_claimed:person/p1");
});
