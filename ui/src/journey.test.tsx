// @vitest-environment jsdom
// Fills in whole returns through the real screens and the real engine, then compares the result
// with cases that someone worked out by hand.
import { readFileSync } from "node:fs";
import { cleanup, render, screen, waitFor, within } from "@testing-library/react";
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
    if (value) await user.click(box);
  } else {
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

async function open(year: number) {
  const user = userEvent.setup();
  render(<App />);
  await user.selectOptions(await screen.findByLabelText("Tax year"), String(year));
  await waitFor(() => expect(kept.get("place")).toMatchObject({ year }));
  return user;
}

const go = (user: UserEvent, title: string) =>
  user.click(within(screen.getByRole("navigation")).getByRole("button", { name: title }));

async function fillIn(user: UserEvent, wanted: Case) {
  const description = await engine.describe(wanted.year);
  const { household } = wanted;
  const holders = { return: (household.returns as Item[])[0]!, person: (household.people as Item[])[0]! };
  for (const { title, facts = [], list } of SCREENS) {
    await go(user, title);
    for (const name of facts) {
      const fact = description.facts.find((fact) => fact.fact === name)!;
      const holder = fact.of as keyof typeof holders;
      const value = holders[holder][fact.name];
      if (value !== undefined) await put(user, question(name, `${holder}/${holder === "person" ? "p1" : "r1"}`), value);
    }
    if (!list) continue;
    const about = description.lists.find((found) => found.list === list.name)!;
    for (const [index, item] of listIn(description, wanted, about, "household").items.entries()) {
      await user.click(screen.getByRole("button", { name: list.add }));
      await copyForm(user, description, item, list.name, `${list.name}/${about.name[0]}${index + 1}`);
      await user.click(screen.getByRole("button", { name: `That’s everything on ${list.one} ${index + 1}` }));
    }
    await put(user, question(about.complete, "household"), true);
  }
}

const card = (name: string) => document.querySelector(`[data-return="${name}"]`)?.textContent;

function finalLine(wanted: Case, about: { refund: string; owed: string }) {
  const value = (fact: string) => String(wanted.expect.find((expected) => expected.fact === fact)?.value);
  const [refund, owed] = [value(about.refund), value(about.owed)];
  return refund === "0" ? `You owe ${showAmount(owed)}` : `Refund ${showAmount(refund)}`;
}

for (const id of [
  "us-ny-2023-city-two-jobs",
  "us-ny-2023-upstate-us-bonds-owes",
  "us-ny-2024-upstate-us-bonds",
  "us-ny-2025-city-two-jobs",
  "us-ny-2025-city-agi-157650",
]) {
  test(`${id}, entered on the screens`, { timeout: 60_000 }, async () => {
    const wanted = read(id);
    const user = await open(wanted.year);
    await fillIn(user, wanted);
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
    expect(await screen.findByText(/^Form 1040, lines 16 to 24/)).toBeTruthy();
  });
}

test("nothing is assumed, and the review page leads to each question", async () => {
  const user = await open(2025);
  await waitFor(() => expect(card("Federal")).toMatch(/answers still needed$/));
  await go(user, "Review");
  await user.click(await screen.findByRole("button", { name: "When were you born?" }));
  expect(document.activeElement).toBe(question("facts.person.birth_date", "person/p1"));
});

test("what we can't handle says why", async () => {
  const user = await open(2025);
  await put(user, question("facts.filing_status", "return/r1"), "married_joint");
  await waitFor(() => expect(card("Federal")).toContain("We only handle single filers so far."));
});

test("an amount that can't be read is an unanswered question, not the last good amount", async () => {
  const user = await open(2025);
  await go(user, "Your W-2s");
  await user.click(screen.getByRole("button", { name: "Add a W-2" }));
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
