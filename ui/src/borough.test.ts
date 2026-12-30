import { expect, test } from "vitest";
import { BOROUGHS, boroughOf, isElsewhere } from "./Borough";

test("the three answers for a borough are read back as that borough", () => {
  for (const [name, answers] of Object.entries(BOROUGHS)) {
    expect(boroughOf(answers)).toBe(name);
    // The form has room for 25 letters.
    for (const answer of answers) expect(answer.length).toBeLessThanOrEqual(25);
  }
  expect(boroughOf([undefined, undefined, undefined])).toBeUndefined();
});

test("anything else is shown as it was typed", () => {
  expect(isElsewhere(["Albany", undefined, undefined])).toBe(true);
  // Brooklyn with the code for the Bronx.
  expect(isElsewhere(["Kings", "Brooklyn", "068"])).toBe(true);
});
