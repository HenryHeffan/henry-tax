// Fills in whole returns through the real screens and the real engine, then compares the result
// with cases that someone worked out by hand. Each year is in a file of its own, because only files
// can run at the same time.
import { readFileSync } from "node:fs";
import { cleanup, fireEvent, render, screen, waitFor, within } from "@testing-library/react";
import userEvent, { type UserEvent } from "@testing-library/user-event";
import { afterEach, beforeEach, expect, test, vi } from "vitest";
import { showAmount } from "./amounts";
import { App } from "./App";
import { engine } from "./engine/direct";
import type { Description } from "./engine/generated/types";
import { type Item, type Items, listIn, nameOf, type Saved } from "./saved";
import { ASKED_LATER, asList, IN_ORDER, isPaper, SCREENS } from "./screens";
import { HOME, type State } from "./states";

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

export { kept };

beforeEach(() => {
  kept.clear();
  window.scrollTo = () => {};
  Element.prototype.scrollIntoView = () => {};
});
afterEach(cleanup);

type Case = Saved & { expect: { fact: string; value?: string | boolean }[] };
export const read = (id: string): Case =>
  JSON.parse(readFileSync(`../cases/${id}.json`, "utf8"));

export const question = (fact: string, of: string) => {
  const found = document.querySelector<HTMLElement>(`[data-fact="${fact}"][data-of="${of}"]`);
  if (!found) throw new Error(`nothing asks for ${fact} of ${of}`);
  return found;
};

export async function put(user: UserEvent, at: HTMLElement, value: unknown) {
  const box = at.querySelector<HTMLInputElement | HTMLSelectElement>("input, select")!;
  if (box instanceof HTMLSelectElement) await user.selectOptions(box, String(value));
  else if (box.type === "radio") {
    const choice = at.querySelector(`input[value="${value}"]`);
    if (choice) return user.click(choice);
    // The spouse lived somewhere else than the filer, so there is a list after a "No".
    await user.click(at.querySelector('[value="no"]')!);
    await user.selectOptions(at.querySelector("select")!, String(value));
  }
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
  const place = (fact: string) => IN_ORDER.findIndex((known) => known === fact);
  for (const fact of [...description.facts].sort((a, b) => place(a.fact) - place(b.fact))) {
    const value = item[fact.name];
    const owner = description.lists.some((list) => list.owner === fact.fact);
    if (fact.of !== list || owner || ASKED_LATER.has(fact.fact) || value === undefined || value === null) continue;
    if (list === "car_loans" && item.qualifies === false && !fact.fact.endsWith(".qualifies")) continue;
    // Each question about the first four years of college is only asked after the right answer to the one before.
    if (list === "students") {
      await settled();
      const before = [item.claimed_four_times === false, item.half_time_for_degree === true, item.finished_four_years === false, item.drug_felony === false];
      const needs = ["half_time_for_degree", "finished_four_years", "drug_felony", "books"].indexOf(fact.name) + 1;
      if (!before.slice(0, needs).every(Boolean)) {
        await waitFor(() => expect(document.querySelector(`[data-fact="${fact.fact}"][data-of="${to}"]`)).toBeNull());
        continue;
      }
      await waitFor(() => question(fact.fact, to));
    }
    // A question about a child can wait for an earlier answer.
    if (list === "dependent") {
      await settled();
      // From 17, their number only matters once the income is known to be low. `goBackToChildren` answers it then.
      // Nobody is asked whether they are a citizen at that age.
      const asked = document.querySelector(`[data-fact="${fact.fact}"][data-of="${to}"]`);
      if (!asked && ["facts.dependent.ssn_valid_for_work", "facts.dependent.citizen_or_national", "facts.dependent.lived_with_you_most_of_year", "facts.dependent.months_lived_with_you", "facts.dependent.other_parent_released", "facts.dependent.special_released", "facts.dependent.only_signed_release", "facts.dependent.kept_up_their_home", "facts.dependent.cannot_care_for_self"].includes(fact.fact)) continue;
      await waitFor(() => question(fact.fact, to));
    }
    // Only asked if the federal return has adjustments, which the engine has to work out first.
    if (fact.fact === "facts.other_states.adjustments") await waitFor(() => question(fact.fact, to));
    await put(user, question(fact.fact, to), value);
  }
  for (const inner of description.lists.filter((inner) => inner.inside === list)) {
    const rows = (item[inner.name] as Items | undefined)?.items ?? [];
    for (const [index, row] of rows.entries()) {
      const box = document.querySelector<HTMLElement>(`[data-item="${to}"] [data-list="${inner.list}"]`)!;
      await user.click(within(box).getByRole("button", { name: /^Add a (row|cost)/ }));
      await copyForm(user, description, row, inner.list, nameOf(inner, to, `${inner.name[0]}${index + 1}`));
    }
    if (list === "businesses" && item.is_unusual !== true) await put(user, question(inner.complete, to), true);
  }
}

/** Waits for the engine to catch up with the last answer. */
const settled = () => waitFor(() => expect(document.querySelector('.summary[aria-busy="false"]')).toBeTruthy());

export const show = () => render(<App />);

export async function open(year: number) {
  const user = userEvent.setup();
  render(<App />);
  await user.click(await screen.findByLabelText(String(year)));
  await user.click(screen.getByRole("button", { name: "Start" }));
  await waitFor(() => expect(kept.get("place")).toMatchObject({ year }));
  await settled();
  return user;
}

export const go = (user: UserEvent, title: string) =>
  user.click(within(screen.getByRole("navigation")).getByRole("button", { name: title }));

const noneOfTheRest = async (user: UserEvent) => {
  await settled();
  // An answer can bring up one more question on the same screen, but not without end.
  for (let times = 0; times < 3; times++) {
    const rest = screen.queryByRole("button", { name: /^None of the/ });
    if (!rest) return;
    await user.click(rest);
    await settled();
  }
};

const STATE_RETURNS: Readonly<Record<State, { card: string; screen: string }>> = {
  NY: { card: "New York State and City", screen: "New York" },
  MA: { card: "Massachusetts", screen: "Massachusetts" },
};

/** Answers what is asked for the federal return and this state's, and returns the questions that never came up. */
/** Some questions about children only come up once their parents' income is known. The review links to them. */
async function goBackToChildren(user: UserEvent, description: Description, household: Case["household"]) {
  const children = (household.dependents as { items: Item[] } | undefined)?.items ?? [];
  const { title, facts = [] } = SCREENS.find(({ id }) => id === "children")!;
  if (children.length === 0) return;
  await go(user, title);
  await settled();
  const holders: [string, string, Item][] = [
    ["return", "return/r1", (household.returns as Item[])[0]!],
    ...(household.people as Item[]).map((person): [string, string, Item] => ["person", `person/${person.id}`, person]),
    ...children.map((child, index): [string, string, Item] => ["dependent", `dependent/d${index + 1}`, child]),
  ];
  // An answer can bring up the next question, but not without end.
  for (let more = true, times = 0; more && times < 4; times++) {
    more = false;
    for (const [kind, of, holder] of holders) {
      for (const fact of description.facts.filter((fact) => fact.of === kind && (kind === "dependent" || facts.some((name) => name === fact.fact)))) {
        const place = document.querySelector(`[data-fact="${fact.fact}"][data-of="${of}"]`);
        const typed = place?.querySelector<HTMLInputElement>('input:not([type="radio"])');
        const open = typed ? typed.value === "" : place?.querySelector('input[type="radio"]') && !place.querySelector("input:checked");
        if (!open || holder[fact.name] === undefined) continue;
        await put(user, question(fact.fact, of), holder[fact.name]);
        await settled();
        more = true;
      }
    }
  }
  await settled();
}

export async function fillIn(user: UserEvent, wanted: Case, resident: State | null = "NY"): Promise<string[]> {
  const description = await engine.describe(wanted.year);
  const { household } = wanted;
  const people = household.people as Item[];
  const notAsked: string[] = [];
  const answered = new Set<string>();
  for (const [index, now] of SCREENS.entries()) {
    const { title, facts = [], list, tick, forms, state, onlyIf, onlyAbove, onlyIfAsked, onEach, details } = now;
    // No case has these, because they only go on the forms and change no result.
    if (details) continue;
    const about = description.lists.find((found) => found.list === list?.name);
    const items = about ? listIn(description, wanted, about, "household").items : [];
    if ((list && items.length === 0) || (state && state !== resident)) continue;
    const answers = (household.returns as Item[])[0]!;
    const saidYes = (name: string) => answers[description.facts.find(({ fact }) => fact === name)!.name] === true;
    if (onlyIf && !asList(onlyIf).some(saidYes)) continue;
    await settled();
    if (onlyAbove) await goBackToChildren(user, description, household);
    // This screen only appears once a result, or a question on it that matters, says so. Until then nothing on it is asked.
    const hidden = (onlyAbove !== undefined || onlyIfAsked === true) && !within(screen.getByRole("navigation")).queryByRole("button", { name: title });
    if (!hidden) await go(user, title);
    const answerFacts = async () => {
      for (const name of facts) {
        const fact = description.facts.find((fact) => fact.fact === name)!;
        const holders: [string, Item][] =
          fact.of === "return"
            ? [["return/r1", (household.returns as Item[])[0]!]]
            : people.map((person) => [`person/${person.id}`, person]);
        for (const [of, holder] of holders) {
          const value = name === HOME && !resident ? "NJ" : holder[fact.name];
          if (value === undefined || (tick && value === false)) continue;
          await settled();
          if (answered.has(`${name} of ${of}`)) continue;
          if (!hidden && document.querySelector(`[data-fact="${name}"][data-of="${of}"]`)) {
            await put(user, question(name, of), value);
            answered.add(`${name} of ${of}`);
          }
          // A later screen can ask it instead, depending on their age.
          else if (!SCREENS.slice(index + 1).some((later) => later.facts?.some((fact) => fact === name))) notAsked.push(`${name} of ${of}`);
        }
      }
    };
    if (onEach) {
      const forms = description.lists.find((found) => found.list === onEach.list)!;
      for (const [index, item] of listIn(description, wanted, forms, "household").items.entries()) {
        for (const { fact, after } of onEach.ask) {
          const { name } = description.facts.find((found) => found.fact === fact)!;
          if (saidYes(after)) await put(user, question(fact, `${onEach.list}/${forms.name[0]}${index + 1}`), item[name]!);
        }
      }
    }
    // What someone lists can raise the questions under it.
    if (!list) await answerFacts();
    if (forms) {
      for (const kind of description.lists.filter((kind) => kind.inside === "household")) {
        if (!SCREENS.some((screen) => isPaper(screen) && screen.list?.name === kind.list)) continue;
        const some = listIn(description, wanted, kind, "household").items.length > 0;
        if (some) await user.click(document.querySelector(`label[data-list="${kind.list}"] input`)!);
      }
    }
    if (tick || forms) await noneOfTheRest(user);
    if (!list || !about) continue;
    for (const [index, item] of items.entries()) {
      // Saying that there is one already added the first.
      if (index > 0 || !isPaper(now)) await user.click(screen.getByRole("button", { name: list.add }));
      const to = `${list.name}/${about.name[0]}${index + 1}`;
      const owner = description.facts.find((fact) => fact.fact === about.owner);
      if (owner && people.length > 1) await user.click(question(owner.fact, to).querySelector(`[value="${item[owner.name]}"]`)!);
      await copyForm(user, description, item, list.name, to);
      const boxes = description.facts.some((fact) => fact.of === list.name && fact.paper);
      if (boxes) {
        // A form with something in every box is already copied, so there is nothing to click.
        const done = screen.queryByRole("button", { name: `That’s everything on ${list.one} ${index + 1}` });
        if (done) await user.click(done);
        const form = document.querySelector<HTMLElement>(`[data-item="${to}"]`)!;
        await waitFor(() => expect(within(form).getByText(/^Copied\./)).toBeTruthy());
      }
    }
    await put(user, question(about.complete, "household"), true);
    await answerFacts();
  }
  await settled();
  return notAsked;
}

export const card = (name: string) => document.querySelector(`[data-return="${name}"]`)?.textContent;

function finalLine(wanted: Case, about: { refund: string; owed: string }) {
  const value = (fact: string) => String(wanted.expect.find((expected) => expected.fact === fact)?.value);
  const [refund, owed] = [value(about.refund), value(about.owed)];
  if (refund === "0" && owed === "0") return "Nothing owed or refunded ";
  return refund === "0" ? `You owe ${showAmount(owed)}` : `Refund ${showAmount(refund)}`;
}

/** One test for each case. */
export function testReturns(ids: readonly string[], state: State = "NY") {
  // The Massachusetts cases have no federal answers, which the New York ones already check.
  const names = state === "MA" ? [STATE_RETURNS.MA.card] : ["Federal", STATE_RETURNS[state].card];
  for (const id of ids) {
    test(`${id}, entered on the screens`, { timeout: 60_000 }, async () => {
      const wanted = read(id);
      const user = await open(wanted.year);
      await fillIn(user, wanted, state);
      await go(user, STATE_RETURNS[state].screen);
      const returns = (await engine.describe(wanted.year)).returns.filter(({ name }) => names.includes(name));
      expect(returns.length).toBe(names.length);
      for (const about of returns) {
        await waitFor(() => expect(card(about.name)).toBe(about.name + finalLine(wanted, about)));
      }

      // Reloading the page gives back the same answers and screen.
      cleanup();
      render(<App />);
      expect(await screen.findByRole("heading", { level: 1, name: STATE_RETURNS[state].screen })).toBeTruthy();
      for (const about of returns) {
        await waitFor(() => expect(card(about.name)).toBe(about.name + finalLine(wanted, about)));
      }

      await go(user, "Review");
      await user.click(await screen.findByText("Federal: how we worked it out"));
      expect(await screen.findByText("Form 1040, line 24")).toBeTruthy();
    });
  }
}
