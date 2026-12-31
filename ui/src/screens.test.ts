import { expect, test } from "vitest";
import { engine } from "./engine/direct";
import { empty } from "./saved";
import { ALSO_A_DETAIL, belongs, SCREENS, screensFor, unplaced } from "./screens";

test("every question has a screen, once, in every year", async () => {
  const placed = SCREENS.flatMap((screen) => screen.facts ?? []);
  // The page leaves this one out of the details when it is on the other screen. A browser test checks that.
  expect(placed.filter((fact) => fact === ALSO_A_DETAIL)).toHaveLength(2);
  for (const year of await engine.years()) {
    const description = await engine.describe(year);
    expect(unplaced(description), "add these to a screen").toEqual([]);
    // Two questions' screens depend on someone's age, so each is on two. Nobody sees it on both, or on neither.
    // The one about their number can also be with a credit, or with the children if there are any.
    for (const had_overtime of [undefined, true])
    for (const has_dependents of [undefined, false, true])
    for (const birth_date of [undefined, `${year - 23}-01-01`, `${year - 24}-12-31`, `${year - 64}-01-01`, `${year - 64}-01-02`]) {
      const saved = empty(year, description.format);
      if (has_dependents !== undefined) Object.assign((saved.household.returns as object[])[0]!, { has_dependents });
      if (had_overtime) Object.assign((saved.household.returns as object[])[0]!, { had_overtime });
      if (birth_date) Object.assign((saved.household.people as object[])[0]!, { birth_date });
      const shown = SCREENS.flatMap(({ facts = [], details, ...screen }) => facts.filter((fact) => !details || fact !== ALSO_A_DETAIL).filter((fact) => belongs(description, saved, { fact, of: "person/p1" }, screen)));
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
