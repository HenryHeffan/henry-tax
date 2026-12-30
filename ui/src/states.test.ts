import { expect, test } from "vitest";
import { residencyFrom } from "./states";

test("what was kept before still means the same", () => {
  expect(residencyFrom(["NJ", "NY"])).toEqual(["NJ", "NY"]);
  expect(residencyFrom([])).toEqual([]);
  expect(residencyFrom(["XX", 5, "toString", "NY"])).toEqual(["NY"]);
  // Not wanting a New York return said nothing about where someone lived.
  expect(residencyFrom({ "New York": true })).toEqual(["NY"]);
  expect(residencyFrom({ "New York": false })).toBeUndefined();
  expect(residencyFrom({})).toBeUndefined();
  expect(residencyFrom(undefined)).toBeUndefined();
});
