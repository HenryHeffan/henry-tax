// The states that someone was a resident of, which decide whose returns they need.
import type { Codes, Description } from "./engine/generated/types";
import { type Holder, type Item, type Items, listIn, peopleOn, type Saved } from "./saved";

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
export type State = "NY" | "MA";
export const STATES: readonly State[] = ["NY", "MA"];

/** What each person said about where they lived. */
type Home = Codes["facts.person.home_state"];
export const HOME = "facts.person.home_state";

export const HOME_NAMES: Readonly<Record<Home, string>> = {
  ...STATE_NAMES,
  MoreThanOne: "I moved, or I had a home in another state too and was there for about half of the year or more, or I was away nearly all year and kept no home in my own state",
  NoState: "My permanent home wasn’t in any state. Working or studying abroad for a time doesn’t change it.",
};

export const isState = (code: unknown): code is StateCode => typeof code === "string" && Object.hasOwn(STATE_NAMES, code);

/** Where the people on the return were residents. Everything about residency comes from here. */
export type Residency = {
  /** The states that someone was a resident of all year, once each. */
  states: readonly StateCode[];
  /** Whether someone was a resident of more than one. */
  moved: boolean;
  /** Whether someone's home was outside every state. */
  abroad: boolean;
  /** The people who haven't said. */
  unknown: readonly string[];
};

export function residencyOf(saved: Saved): Residency {
  const people = saved.household.people as Item[];
  const homes = peopleOn(saved).map((id) => [id, people.find((person) => person.id === id)?.home_state] as const);
  return {
    states: [...new Set(homes.map(([, home]) => home).filter(isState))],
    moved: homes.some(([, home]) => home === "MoreThanOne"),
    abroad: homes.some(([, home]) => home === "NoState"),
    unknown: homes.filter(([, home]) => home === undefined).map(([id]) => id),
  };
}

export const inWords = (states: readonly StateCode[], last: "and" | "or") =>
  new Intl.ListFormat("en-US", { type: last === "and" ? "conjunction" : "disjunction" }).format(states.map((state) => STATE_NAMES[state]));

/** Questions on a form whose answer is a state that taxed it. */
const ON_FORMS: readonly (keyof Codes)[] = [
  "facts.w2s.states.state",
  "facts.retirement_forms.states.state",
  "facts.unemployment_forms.state",
  "facts.interest_forms.withheld_state",
  "facts.dividend_forms.withheld_state",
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
