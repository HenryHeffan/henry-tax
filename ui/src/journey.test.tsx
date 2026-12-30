// @vitest-environment jsdom
// What the screens ask, and what they do with the answers.
import { screen, waitFor, within } from "@testing-library/react";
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
  expect(await fillIn(user, wanted, false)).toEqual(["facts.person.ssn_valid_for_work of person/p1"]);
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
  await waitFor(() => expect(card("Federal")).toContain("We only handle single filers and couples who file jointly so far."));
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
  await put(user, question("facts.person.blind", "person/p1"), false);
  await user.selectOptions(screen.getByLabelText("Tax year"), "2024");
  await waitFor(() => expect(question("facts.person.blind", "person/p1").querySelector(":checked")).toBeNull());
  await user.selectOptions(screen.getByLabelText("Tax year"), "2025");
  await waitFor(() => expect(question("facts.person.blind", "person/p1").querySelector(":checked")).toBeTruthy());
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
  expect(await screen.findByRole("group", { name: "Which states were you a resident of during 2023?" })).toBeTruthy();
});

test("the states someone lived in decide whose returns they get", async () => {
  const user = await open(2025);
  const state = (name: string) => screen.getByLabelText<HTMLSelectElement>(name);
  await go(user, "Review");
  await user.click(await screen.findByRole("button", { name: "Which states were you a resident of during 2025?" }));
  expect(document.activeElement?.id).toBe("residency");

  await user.selectOptions(state("State"), "New Jersey");
  expect(screen.getByText(/return for New Jersey yet/)).toBeTruthy();
  expect(card("New York State and City")).toBeUndefined();
  await user.click(screen.getByRole("button", { name: "Add another state" }));
  await user.selectOptions(state("State 2"), "New York");
  await waitFor(() => expect(card("New York State and City")).toBeTruthy());
  expect(kept.get("states 2025")).toEqual(["NJ", "NY"]);

  await user.click(screen.getByRole("button", { name: "Remove New Jersey" }));
  expect(screen.queryByText(/return for New Jersey yet/)).toBeNull();
  expect(state("State").value).toBe("NY");

  // Nowhere is an answer, and going back to no answer is asked about again.
  await user.selectOptions(state("State"), "");
  expect(kept.get("states 2025")).toBeUndefined();
  await user.selectOptions(state("State"), "none");
  expect(kept.get("states 2025")).toEqual([]);
  expect(state("State").value).toBe("none");
  expect(card("New York State and City")).toBeUndefined();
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
  await user.selectOptions(screen.getByLabelText("State"), "Massachusetts");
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
