// @vitest-environment jsdom
// Fills in whole returns through the real screens and the real engine, then compares the result
// with cases that someone worked out by hand.
import { readFileSync } from "node:fs";
import { cleanup, fireEvent, render, screen, waitFor, within } from "@testing-library/react";
import userEvent, { type UserEvent } from "@testing-library/user-event";
import { afterEach, beforeEach, expect, test, vi } from "vitest";
import { showAmount } from "./amounts";
import { App } from "./App";
import { engine } from "./engine/direct";
import type { Description } from "./engine/generated/types";
import { type Item, type Items, listIn, nameOf, type Saved } from "./saved";
import { SCREENS } from "./screens";

vi.mock("./engine/client", () => import("./engine/direct"));
const kept = vi.hoisted(() => new Map<unknown, unknown>());
vi.mock("./store", () => ({
  store: {
    saved: async (year: number) => kept.get(year),
    save: async (saved: { year: number }) => void kept.set(saved.year, structuredClone(saved)),
    place: async () => kept.get("place"),
    setPlace: async (place: unknown) => void kept.set("place", place),
    states: async (year: number) => kept.get(`states ${year}`),
    setStates: async (year: number, states: unknown) => void kept.set(`states ${year}`, states),
    deleteEverything: async () => kept.clear(),
  },
}));

beforeEach(() => {
  kept.clear();
  window.scrollTo = () => {};
  Element.prototype.scrollIntoView = () => {};
});
afterEach(cleanup);

type Case = Saved & { expect: { fact: string; value?: string | boolean }[] };
const read = (id: string): Case =>
  JSON.parse(readFileSync(`../cases/${id}.json`, "utf8"));

const question = (fact: string, of: string) => {
  const found = document.querySelector<HTMLElement>(`[data-fact="${fact}"][data-of="${of}"]`);
  if (!found) throw new Error(`nothing asks for ${fact} of ${of}`);
  return found;
};

async function put(user: UserEvent, at: HTMLElement, value: unknown) {
  const box = at.querySelector<HTMLInputElement | HTMLSelectElement>("input, select")!;
  if (box instanceof HTMLSelectElement) await user.selectOptions(box, String(value));
  else if (box.type === "radio") await user.click(at.querySelector(`[value="${value}"]`)!);
  else if (box.type === "checkbox") {
    if (Boolean(value) !== box.checked) await user.click(box);
  } else if (box.type === "date") {
    // Pasting into a date box that already has a date does nothing here.
    fireEvent.change(box, { target: { value } });
  } else {
    await user.clear(box);
    await user.click(box);
    await user.paste(String(value));
  }
}

/** Copies one form of the case into the page. `from` and `to` are its names in each. */
async function copyForm(user: UserEvent, description: Description, item: Item, list: string, to: string) {
  for (const fact of description.facts) {
    const value = item[fact.name];
    const owner = description.lists.some((list) => list.owner === fact.fact);
    if (fact.of === list && !owner && value !== undefined && value !== null) await put(user, question(fact.fact, to), value);
  }
  for (const inner of description.lists.filter((inner) => inner.inside === list)) {
    const rows = (item[inner.name] as Items | undefined)?.items ?? [];
    for (const [index, row] of rows.entries()) {
      const box = document.querySelector<HTMLElement>(`[data-item="${to}"] [data-list="${inner.list}"]`)!;
      await user.click(within(box).getByRole("button", { name: /^Add a row/ }));
      await copyForm(user, description, row, inner.list, nameOf(inner, to, `${inner.name[0]}${index + 1}`));
    }
  }
}

/** Waits for the engine to catch up with the last answer. */
const settled = () => waitFor(() => expect(document.querySelector('.summary[aria-busy="false"]')).toBeTruthy());

async function open(year: number) {
  const user = userEvent.setup();
  render(<App />);
  await user.click(await screen.findByRole("button", { name: "Start" }));
  await user.selectOptions(await screen.findByLabelText("Tax year"), String(year));
  await waitFor(() => expect(kept.get("place")).toMatchObject({ year }));
  await settled();
  return user;
}

const go = (user: UserEvent, title: string) =>
  user.click(within(screen.getByRole("navigation")).getByRole("button", { name: title }));

const noneOfTheRest = async (user: UserEvent) => {
  await settled();
  const rest = screen.queryByRole("button", { name: /^None of the/ });
  if (rest) await user.click(rest);
  await settled();
};

/** Answers what is asked, and returns the questions that never came up. */
async function fillIn(user: UserEvent, wanted: Case, newYork = true): Promise<string[]> {
  const description = await engine.describe(wanted.year);
  const { household } = wanted;
  const people = household.people as Item[];
  const notAsked: string[] = [];
  for (const { title, facts = [], list, tick, forms, state, onlyIf } of SCREENS) {
    const about = description.lists.find((found) => found.list === list?.name);
    const items = about ? listIn(description, wanted, about, "household").items : [];
    if ((list && items.length === 0) || (state && !newYork)) continue;
    const answers = (household.returns as Item[])[0]!;
    if (onlyIf && !answers[description.facts.find(({ fact }) => fact === onlyIf)!.name]) continue;
    await go(user, title);
    for (const name of facts) {
      const fact = description.facts.find((fact) => fact.fact === name)!;
      const holders: [string, Item][] =
        fact.of === "return"
          ? [["return/r1", (household.returns as Item[])[0]!]]
          : people.map((person) => [`person/${person.id}`, person]);
      for (const [of, holder] of holders) {
        const value = holder[fact.name];
        if (value === undefined || (tick && value === false)) continue;
        await settled();
        if (document.querySelector(`[data-fact="${name}"][data-of="${of}"]`)) await put(user, question(name, of), value);
        else notAsked.push(`${name} of ${of}`);
      }
    }
    if (title === "About you") {
      const wants = document.querySelector<HTMLElement>('[data-state="New York"]')!;
      await user.click(within(wants).getByLabelText(newYork ? "Yes" : "No"));
    }
    if (forms) {
      for (const kind of description.lists.filter((kind) => kind.inside === "household")) {
        const some = listIn(description, wanted, kind, "household").items.length > 0;
        if (some) await user.click(document.querySelector(`label[data-list="${kind.list}"] input`)!);
      }
    }
    if (tick || forms) await noneOfTheRest(user);
    if (!list || !about) continue;
    for (const [index, item] of items.entries()) {
      // Saying that there is one already added the first.
      if (index > 0) await user.click(screen.getByRole("button", { name: list.add }));
      const to = `${list.name}/${about.name[0]}${index + 1}`;
      const owner = description.facts.find((fact) => fact.fact === about.owner)!;
      if (people.length > 1) await user.click(question(owner.fact, to).querySelector(`[value="${item[owner.name]}"]`)!);
      await copyForm(user, description, item, list.name, to);
      const boxes = description.facts.some((fact) => fact.of === list.name && fact.paper);
      if (boxes) await user.click(screen.getByRole("button", { name: `That’s everything on ${list.one} ${index + 1}` }));
    }
    await put(user, question(about.complete, "household"), true);
  }
  await settled();
  return notAsked;
}

const card = (name: string) => document.querySelector(`[data-return="${name}"]`)?.textContent;

function finalLine(wanted: Case, about: { refund: string; owed: string }) {
  const value = (fact: string) => String(wanted.expect.find((expected) => expected.fact === fact)?.value);
  const [refund, owed] = [value(about.refund), value(about.owed)];
  if (refund === "0" && owed === "0") return "Nothing owed or refunded ";
  return refund === "0" ? `You owe ${showAmount(owed)}` : `Refund ${showAmount(refund)}`;
}

for (const id of [
  "us-ny-2023-city-two-jobs",
  "us-ny-2023-upstate-us-bonds-owes",
  "us-ny-2024-upstate-us-bonds",
  "us-ny-2025-city-two-jobs",
  "us-ny-2025-city-agi-157650",
  "us-ny-2023-couple-city-both-65-one-blind",
  "us-ny-2025-couple-one-without-work-ssn",
  "us-ny-2024-couple-index-funds",
  "us-ny-2025-retired-couple-dividends",
  "us-ny-2024-early-withdrawal",
  "us-ny-2023-retired-couple-iras-and-pensions",
  "us-ny-2023-couple-homeowners",
  "us-ny-2025-city-all-direct-payments",
]) {
  test(`${id}, entered on the screens`, { timeout: 60_000 }, async () => {
    const wanted = read(id);
    const user = await open(wanted.year);
    await fillIn(user, wanted);
    await go(user, "New York");
    const { returns } = await engine.describe(wanted.year);
    for (const about of returns) {
      await waitFor(() => expect(card(about.name)).toBe(about.name + finalLine(wanted, about)));
    }

    // Reloading the page gives back the same answers and screen.
    cleanup();
    render(<App />);
    expect(await screen.findByRole("heading", { level: 1, name: "New York" })).toBeTruthy();
    for (const about of returns) {
      await waitFor(() => expect(card(about.name)).toBe(about.name + finalLine(wanted, about)));
    }

    await go(user, "Review");
    await user.click(await screen.findByText("Federal: how we worked it out"));
    expect(await screen.findByText("Form 1040, line 24")).toBeTruthy();
  });
}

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
