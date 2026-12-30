// The states that someone was a resident of, which decide whose returns they need.
import type { Codes, Description } from "./engine/generated/types";
import { type Holder, type Items, listIn, type Saved } from "./saved";

export type StateCode = Codes["facts.w2s.states.state"];

/** Every state in the order people look for them. The compiler checks that none is missing. */
export const STATE_NAMES: Readonly<Record<StateCode, string>> = {
  AL: "Alabama",
  AK: "Alaska",
  AZ: "Arizona",
  AR: "Arkansas",
  CA: "California",
  CO: "Colorado",
  CT: "Connecticut",
  DE: "Delaware",
  DC: "District of Columbia",
  FL: "Florida",
  GA: "Georgia",
  HI: "Hawaii",
  ID: "Idaho",
  IL: "Illinois",
  IN: "Indiana",
  IA: "Iowa",
  KS: "Kansas",
  KY: "Kentucky",
  LA: "Louisiana",
  ME: "Maine",
  MD: "Maryland",
  MA: "Massachusetts",
  MI: "Michigan",
  MN: "Minnesota",
  MS: "Mississippi",
  MO: "Missouri",
  MT: "Montana",
  NE: "Nebraska",
  NV: "Nevada",
  NH: "New Hampshire",
  NJ: "New Jersey",
  NM: "New Mexico",
  NY: "New York",
  NC: "North Carolina",
  ND: "North Dakota",
  OH: "Ohio",
  OK: "Oklahoma",
  OR: "Oregon",
  PA: "Pennsylvania",
  RI: "Rhode Island",
  SC: "South Carolina",
  SD: "South Dakota",
  TN: "Tennessee",
  TX: "Texas",
  UT: "Utah",
  VT: "Vermont",
  VA: "Virginia",
  WA: "Washington",
  WV: "West Virginia",
  WI: "Wisconsin",
  WY: "Wyoming",
};

/** The states that we can prepare a return for. */
export type State = "NY";
export const STATES: readonly State[] = ["NY"];

/** Empty for someone who wasn't a resident of any state. */
export type Residency = readonly StateCode[];

const isState = (code: unknown): code is StateCode => typeof code === "string" && Object.hasOwn(STATE_NAMES, code);

/**
 * What an earlier visit or a file kept. `undefined` means that nobody has answered. The app used to
 * ask only whether someone wanted a New York return, and a no said nothing about where they lived.
 */
export function residencyFrom(kept: unknown): Residency | undefined {
  if (Array.isArray(kept)) return kept.filter(isState);
  return (kept as { "New York"?: unknown } | undefined)?.["New York"] === true ? ["NY"] : undefined;
}

export const inWords = (states: Residency, last: "and" | "or") =>
  new Intl.ListFormat("en-US", { type: last === "and" ? "conjunction" : "disjunction" }).format(states.map((state) => STATE_NAMES[state]));

/** Questions on a form whose answer is a state that taxed it. */
const ON_FORMS: readonly (keyof Codes)[] = [
  "facts.w2s.states.state",
  "facts.retirement_forms.states.state",
  "facts.unemployment_forms.state",
];

/** Every state on a form, once. */
export function statesOnForms(description: Description, saved: Saved): StateCode[] {
  const found = new Set<StateCode>();
  const look = (list: string, items: readonly Holder[]) => {
    const facts = description.facts.filter(({ fact, of }) => of === list && ON_FORMS.some((name) => name === fact));
    const inside = description.lists.filter((inner) => inner.inside === list);
    for (const item of items) {
      for (const { name } of facts) if (isState(item[name])) found.add(item[name]);
      for (const inner of inside) look(inner.list, (item[inner.name] as Items | undefined)?.items ?? []);
    }
  };
  for (const list of description.lists.filter(({ inside }) => inside === "household")) {
    look(list.list, listIn(description, saved, list, "household").items);
  }
  return [...found];
}

/** The state in someone's address, if they gave it. */
export function homeState(saved: Saved): StateCode | undefined {
  const state = (saved.household.returns as Holder[])[0]?.["contact.state"];
  return isState(state) ? state : undefined;
}
