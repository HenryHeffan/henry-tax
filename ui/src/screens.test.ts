import { expect, test } from "vitest";
import { engine } from "./engine/direct";
import { empty } from "./saved";
import { belongs, SCREENS, screensFor, unplaced } from "./screens";

test("every question has a screen, once, in every year", async () => {
  const placed = SCREENS.flatMap((screen) => screen.facts ?? []);
  for (const year of await engine.years()) {
    const description = await engine.describe(year);
    expect(unplaced(description), "add these to a screen").toEqual([]);
    // One question's screen depends on someone's age, so it is on two. Nobody sees it on both, or on neither.
    for (const birth_date of [undefined, `${year - 23}-01-01`, `${year - 24}-12-31`]) {
      const saved = empty(year, description.format);
      if (birth_date) Object.assign((saved.household.people as object[])[0]!, { birth_date });
      const shown = SCREENS.flatMap(({ facts = [], tick }) => facts.filter((fact) => belongs(description, saved, { fact, of: "person/p1" }, tick === true)));
      expect(shown.length).toBe(new Set(shown).size);
      expect(new Set(shown)).toEqual(new Set(placed));
    }
    const asked = description.facts.map((fact) => fact.fact);
    expect(placed.filter((fact) => !asked.includes(fact))).toEqual([]);
    const lists = description.lists.filter((list) => list.inside === "household").map((list) => list.list);
    expect(SCREENS.flatMap((screen) => screen.list?.name ?? []).sort()).toEqual(lists.sort());
  }
});

test("a new question is asked even before it has a screen", async () => {
  const description = await engine.describe(2025);
  const fact = { ...description.facts.find((fact) => fact.of === "return")!, fact: "facts.new" as never };
  const screens = screensFor({ ...description, facts: [...description.facts, fact] });
  expect(screens.at(-1)).toMatchObject({ title: "More questions", facts: ["facts.new"] });
});
