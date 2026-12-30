import { expect, test } from "vitest";
import { upToDate } from "./older";
import { empty, type Holder } from "./saved";

const NY = "new_york_person.";

function after(states: unknown, ...people: Holder[]): Holder[] {
  const saved = empty(2025, 1);
  saved.household.people = people.map((person, index) => ({ id: `p${index + 1}`, ...person }));
  return (upToDate(saved, states).household.people as Holder[]).map(({ id: _, ...person }) => person);
}

test("answers from now are left alone", () => {
  const saved = empty(2025, 1);
  expect(upToDate(saved, undefined)).toBe(saved);
});

test("the old list of states becomes where each person lived", () => {
  expect(after(["NJ"], {})).toEqual([{ home_state: "NJ" }]);
  expect(after([], {})).toEqual([{ home_state: "NoState" }]);
  expect(after(["NJ", "NY"], {})).toEqual([{ home_state: "MoreThanOne" }]);
  expect(after(["NJ"], {}, {})).toEqual([{ home_state: "NJ" }, { home_state: "NJ" }]);
  // Nobody said whose state each one was.
  expect(after(["NJ", "NY"], {}, { [`${NY}state_resident_all_year`]: true })).toEqual([{}, { home_state: "NY" }]);
  // Not wanting a New York return said nothing about where someone lived.
  expect(after({ "New York": false }, {})).toEqual([{}]);
  expect(after({ "New York": true }, {})).toEqual([{ home_state: "NY" }]);
  // An answer that is already there stays.
  expect(after(["NJ"], { home_state: "MA" })).toEqual([{ home_state: "MA" }]);
});

test("New York's old questions become one", () => {
  const old = (all: boolean, part: boolean, home: boolean) => ({
    [`${NY}state_resident_all_year`]: true,
    [`${NY}city_resident_all_year`]: all,
    [`${NY}city_resident_part_of_year`]: part,
    [`${NY}city_home_for_184_days`]: home,
  });
  const quarters = { [`${NY}has_city_living_quarters`]: true };
  expect(after(undefined, old(true, false, true))).toEqual([{ home_state: "NY", [`${NY}city_residence`]: "AllYear", ...quarters }]);
  expect(after(["NY"], old(false, true, false))).toEqual([{ home_state: "NY", [`${NY}city_residence`]: "PartOfYear" }]);
  expect(after(["NY"], old(false, false, false))).toEqual([{ home_state: "NY", [`${NY}city_residence`]: "No" }]);
  expect(after(["NY"], { [`${NY}state_resident_all_year`]: false })).toEqual([{ home_state: "MoreThanOne" }]);
});
