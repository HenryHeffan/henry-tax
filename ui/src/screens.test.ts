import { expect, test } from "vitest";
import { engine } from "./engine/direct";
import { SCREENS, screensFor, unplaced } from "./screens";

test("every question has a screen, once, in every year", async () => {
  const placed = SCREENS.flatMap((screen) => screen.facts ?? []);
  expect(new Set(placed).size).toBe(placed.length);
  for (const year of await engine.years()) {
    const description = await engine.describe(year);
    expect(unplaced(description), "add these to a screen").toEqual([]);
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
