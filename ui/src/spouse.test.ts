import { expect, test } from "vitest";
import { engine } from "./engine/direct";
import { codeName, questionFor } from "./screens";

test.each([2023, 2024, 2025])("no question or choice about a spouse in %i calls them you", async (year) => {
  const { facts } = await engine.describe(year);
  const about = facts.filter(({ of }) => of === "person");
  expect(about.length).toBeGreaterThan(20);
  for (const fact of about) {
    const words = [questionFor(fact, "person/p2") ?? "", ...fact.codes.map((code) => codeName(fact.fact, code, "person/p2"))];
    expect(words[0]).not.toBe(fact.question);
    for (const text of words) expect(text.replaceAll("your spouse", "")).not.toMatch(/\b(you|your|I|my)\b/i);
    expect(questionFor(fact, "person/p1")).toBe([fact.question, fact.hint].filter(Boolean).join(" "));
  }
});
