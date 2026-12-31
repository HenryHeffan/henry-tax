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

test("the old list of states is asked about again", () => {
  // It was for any part of the year, and didn't say whose state each one was.
  for (const states of [["NJ"], ["NY"], [], ["NJ", "NY"], { "New York": true }]) expect(after(states, {})).toEqual([{}]);
  // An answer that is already there stays.
  expect(after(["NJ"], { home_state: "MA" })).toEqual([{ home_state: "MA" }]);
});

test("New York's old questions only carry over when they mean the same", () => {
  const old = (state: boolean, all: boolean, part: boolean, more: boolean) => ({
    [`${NY}state_resident_all_year`]: state,
    [`${NY}city_resident_all_year`]: all,
    [`${NY}city_resident_part_of_year`]: part,
    [`${NY}city_home_for_184_days`]: more,
    [`${NY}lived_or_worked_in_yonkers`]: more,
  });
  const home_state = "NY";
  const more = { [`${NY}has_city_living_quarters`]: true, [`${NY}had_yonkers_ties`]: true };
  expect(after(undefined, old(true, true, false, true))).toEqual([{ home_state, [`${NY}city_residence`]: "AllYear", ...more }]);
  expect(after(["NY"], old(true, false, true, false))).toEqual([{ home_state, [`${NY}city_residence`]: "PartOfYear" }]);
  // The question about the city now says what a permanent home is, so a no is asked again.
  expect(after(["NY"], old(true, false, false, false))).toEqual([{ home_state }]);
  expect(after(["NY"], old(true, true, true, false))).toEqual([{ home_state }]);
  expect(after(["NY", "NJ"], old(true, true, false, false))).toEqual([{ [`${NY}city_residence`]: "AllYear" }]);
  expect(after(["NY"], old(false, false, true, false))).toEqual([{ [`${NY}city_residence`]: "PartOfYear" }]);
});

test("one question about tips, overtime and car loans became three", () => {
  const answers = (old: Holder) => {
    const saved = empty(2025, 1);
    saved.household.returns = [{ id: "r1", ...old }];
    return (upToDate(saved, undefined).household.returns as Holder[])[0];
  };
  // The question about loans now names trucks and motorcycles too.
  const none = { had_tips: false, had_overtime: false };
  expect(answers({ has_tips_overtime_or_car_loan: false })).toEqual({ id: "r1", ...none });
  // A yes doesn't say which one it was for.
  expect(answers({ has_tips_overtime_or_car_loan: true })).toEqual({ id: "r1" });
  expect(answers({ has_tips_overtime_or_car_loan: null, had_tips: true })).toEqual({ id: "r1", had_tips: true });
});

test("one question about foreign accounts and trusts is now two, and both are asked", () => {
  for (const has_foreign_accounts of [false, true]) {
    const saved = empty(2025, 1);
    saved.household.returns = [{ id: "r1", has_foreign_accounts, had_tips: true }];
    expect(upToDate(saved, undefined).household.returns).toEqual([{ id: "r1", had_tips: true }]);
  }
});
