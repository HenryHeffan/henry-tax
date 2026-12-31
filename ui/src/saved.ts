// Changes a saved return. Its format belongs to the engine, which checks it every time. This file
// only knows how things are nested, and learns every name from the engine's description.
import type { Description, FactDescription, ListDescription } from "./engine/generated/types";

export type Value = string | number | boolean | null;
/** A return, a person or an item in a list: its id, its answers and the lists inside it. */
export type Holder = { [name: string]: unknown };
export type Item = Holder & { id: string };
export type Items = { complete?: boolean; items: Item[] };
export type Saved = { format: number; year: number; household: Holder };

/** One person filing one return, with nothing answered. */
export function empty(year: number, format: number): Saved {
  return {
    format,
    year,
    household: {
      returns: [{ id: "r1", people: ["p1"], dependents: [] }],
      people: [{ id: "p1" }],
    },
  };
}

const SPOUSE = "p2";

/** The people on the return, the filer first. */
export function peopleOn(saved: Saved): string[] {
  return (saved.household.returns as { people: string[] }[])[0]?.people ?? [];
}

/** Whether a question is about the spouse, so that it can't call them “you”. */
export const isSpouse = (of: string) => of === `person/${SPOUSE}`;

export const nameOfPerson = (id: string) => (id === SPOUSE ? "Your spouse" : "You");

/**
 * Puts a spouse on the return, or takes them off. Their answers are kept in case it was a slip. But
 * nobody is left out quietly: a form that was theirs goes back to asking whose it is.
 */
export function withSpouse(description: Description, saved: Saved, joint: boolean): Saved {
  if (peopleOn(saved).includes(SPOUSE) === joint) return saved;
  return changed(saved, (copy) => {
    const [filer] = copy.household.returns as { people: string[] }[];
    const people = copy.household.people as Item[];
    if (filer) filer.people = joint ? ["p1", SPOUSE] : ["p1"];
    if (joint) {
      if (!people.some((person) => person.id === SPOUSE)) people.push({ id: SPOUSE });
      return;
    }
    for (const list of description.lists.filter((list) => list.inside === "household")) {
      const owner = description.facts.find((fact) => fact.fact === list.owner);
      const items = (copy.household[list.name] as Items | undefined)?.items ?? [];
      if (owner) for (const item of items) if (item[owner.name] === SPOUSE) delete item[owner.name];
    }
  });
}

function descend(description: Description, holder: Holder, list: string, ids: string[]): Item | undefined {
  const about = description.lists.find((found) => found.list === list);
  if (!about) return undefined;
  const outer = about.inside === "household" ? holder : descend(description, holder, about.inside, ids.slice(0, -1));
  const items = outer?.[about.name] as Items | undefined;
  return items?.items.find((item) => item.id === ids.at(-1));
}

/** What `of` names, such as `person/p1` or `w2s.states/w1/s1`. */
export function find(description: Description, saved: Saved, of: string): Holder | undefined {
  const [kind = "", ...ids] = of.split("/");
  const { household } = saved;
  if (kind === "household") return household;
  if (kind === "return" || kind === "person") {
    const all = household[kind === "return" ? "returns" : "people"] as Item[];
    return all.find((item) => item.id === ids[0]);
  }
  return descend(description, household, kind, ids);
}

export function answerTo(description: Description, saved: Saved, fact: FactDescription, of: string): Value | undefined {
  return find(description, saved, of)?.[fact.name] as Value | undefined;
}

type Change = (saved: Saved) => void;

function changed(saved: Saved, change: Change): Saved {
  const copy = structuredClone(saved);
  change(copy);
  return copy;
}

function held(description: Description, saved: Saved, of: string): Holder {
  const holder = find(description, saved, of);
  if (!holder) throw new Error(`there is no ${of}`);
  return holder;
}

/** `undefined` means nobody has answered it, which is never the same as zero or no. */
export function answer(
  description: Description,
  saved: Saved,
  fact: FactDescription,
  of: string,
  value: Value | undefined,
): Saved {
  return changed(saved, (copy) => {
    const holder = held(description, copy, of);
    if (value === undefined) delete holder[fact.name];
    else holder[fact.name] = value;
  });
}

export function listIn(description: Description, saved: Saved, list: ListDescription, of: string): Items {
  return (find(description, saved, of)?.[list.name] as Items | undefined) ?? { items: [] };
}

/** The name of an item: `w2s/w1` in the household, or `w2s.states/w1/s1` in that W-2. */
export function nameOf(list: ListDescription, of: string, id: string): string {
  const [, ...ids] = of === "household" ? [] : of.split("/");
  return [list.list, ...ids, id].join("/");
}

const DEPENDENT = "dependent";
/** A return names its dependents, besides the list of them in the household. */
const dependentsOn = (saved: Saved) => (saved.household.returns as { dependents: string[] }[])[0]?.dependents;

export function addItem(description: Description, saved: Saved, list: ListDescription, of: string): Saved {
  return changed(saved, (copy) => {
    const holder = held(description, copy, of);
    const items = (holder[list.name] ??= { items: [] }) as Items;
    const used = items.items.map((item) => Number(item.id.slice(1)));
    const item: Item = { id: `${list.name[0]}${Math.max(0, ...used) + 1}` };
    // With one person there is nobody else it could belong to. With more, it is a question.
    const owner = description.facts.find((fact) => fact.fact === list.owner);
    const people = peopleOn(copy);
    if (owner && people.length === 1) item[owner.name] = people[0];
    items.items.push(item);
    const returned = list.list === DEPENDENT && dependentsOn(copy);
    if (returned) returned.push(item.id);
  });
}

export function removeItem(description: Description, saved: Saved, list: ListDescription, of: string, id: string): Saved {
  return changed(saved, (copy) => {
    const items = held(description, copy, of)[list.name] as Items;
    items.items = items.items.filter((item) => item.id !== id);
    const returned = list.list === DEPENDENT && dependentsOn(copy);
    if (returned) returned.splice(0, returned.length, ...returned.filter((known) => known !== id));
  });
}

export function setComplete(
  description: Description,
  saved: Saved,
  list: ListDescription,
  of: string,
  complete: boolean | undefined,
): Saved {
  return changed(saved, (copy) => {
    const holder = held(description, copy, of);
    const items = (holder[list.name] ??= { items: [] }) as Items;
    if (complete === undefined) delete items.complete;
    else items.complete = complete;
  });
}

/** Whether removing an item loses anything. Whose it is doesn't count, and neither do blank boxes. */
export function hasAnswers(description: Description, item: Holder, list: string): boolean {
  const owner = description.lists.find((found) => found.list === list)?.owner;
  const facts = description.facts.filter((fact) => fact.of === list && fact.fact !== owner);
  const lists = description.lists.filter((inner) => inner.inside === list);
  return (
    facts.some((fact) => (item[fact.name] ?? null) !== null) ||
    lists.some((inner) => ((item[inner.name] as Items | undefined)?.items ?? []).some((row) => hasAnswers(description, row, inner.list)))
  );
}

/** Everything directly in an item that the paper could still show: its boxes and its lists. */
export function isCopied(description: Description, item: Holder, list: string): boolean {
  const boxes = description.facts.filter((fact) => fact.of === list && fact.can_be_blank);
  const lists = description.lists.filter((inner) => inner.inside === list);
  return (
    boxes.every((box) => item[box.name] !== undefined) &&
    lists.every((inner) => {
      const items = item[inner.name] as Items | undefined;
      return items?.complete === true && items.items.every((row) => isCopied(description, row, inner.list));
    })
  );
}

/** The user says that a form is copied in full, so what is still empty is blank on the paper. */
export function copied(description: Description, saved: Saved, list: ListDescription, of: string): Saved {
  const fill = (item: Holder, name: string) => {
    for (const fact of description.facts) {
      if (fact.of === name && fact.can_be_blank) item[fact.name] ??= null;
    }
    for (const inner of description.lists) {
      if (inner.inside !== name) continue;
      const items = (item[inner.name] ??= { items: [] }) as Items;
      items.complete = true;
      for (const row of items.items) fill(row, inner.list);
    }
  };
  return changed(saved, (copy) => fill(held(description, copy, of), list.list));
}
