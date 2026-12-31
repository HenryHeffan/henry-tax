import { readFileSync } from "node:fs";
import { expect, test } from "vitest";
import { isLocked, lock, plain, unlock } from "./copies";
import { engine } from "./engine/direct";
import { empty, type Holder, type Items } from "./saved";
import { PRIVATE } from "./screens";

const copy = empty(2025, 1);

test("what was locked comes back", async () => {
  // Accents can be stored in two ways.
  const text = await lock(copy, "caf\u00e9 invented words");
  expect(isLocked(text)).toBe(true);
  expect(text).not.toContain("household");
  expect(await unlock(text, "cafe\u0301 invented words")).toEqual(copy);
  await expect(unlock(text, "other invented words")).rejects.toThrow("doesn’t open this file");
  expect(await lock(copy, "caf\u00e9 invented words")).not.toBe(text);
});

test("a changed file is refused", async () => {
  const file = JSON.parse(await lock(copy, "invented words"));
  const flipped = { ...file, data: (file.data[0] === "A" ? "B" : "A") + file.data.slice(1) };
  await expect(unlock(JSON.stringify(flipped), "invented words")).rejects.toThrow("damaged");
  await expect(unlock(JSON.stringify({ ...file, rounds: 1e12 }), "invented words")).rejects.toThrow("isn’t a file");
  await expect(unlock(JSON.stringify({ ...file, version: 2 }), "invented words")).rejects.toThrow("newer version");
});

test("a file without encryption is what the engine reads", async () => {
  const description = await engine.describe(2025);
  expect(JSON.parse(plain(copy, description))).toEqual(copy);
  expect(await unlock(plain(copy, description), "")).toEqual(copy);
});

test("a file without encryption leaves out who it is about", async () => {
  const description = await engine.describe(2025);
  const saved = structuredClone(copy);
  const [filer] = saved.household.returns as Holder[];
  const [person] = saved.household.people as Holder[];
  const inList = (of: string): Holder => {
    const { name } = description.lists.find(({ list }) => list === of)!;
    const { items } = (saved.household[name] ??= { items: [{ id: "x1" }] }) as Items;
    return items[0]!;
  };
  for (const { fact, name, of } of description.facts) {
    if (PRIVATE.has(fact)) ({ person, return: filer }[of as string] ?? inList(of))[name] = "an invented secret";
  }
  person!.blind = false;
  const text = plain(saved, description);
  expect(JSON.stringify(saved).match(/secret/g)).toHaveLength(PRIVATE.size);
  expect(text).not.toContain("secret");
  expect(text).toContain('"blind": false');
});

test("no name, address or number of a person is left in a file without encryption", async () => {
  const description = await engine.describe(2025);
  const identifies = /\.(first_name|last_name|middle_initial|social_security_number|street|account_number|vin)$|\.care_providers\.(name|city|number)$|\.students\.(name|number)$|\.paid_to$/;
  // An employer's name and address identify a business, and so do a school's.
  const open = description.facts.map(({ fact }) => fact).filter((fact) => identifies.test(fact) && !PRIVATE.has(fact) && fact !== "facts.students.street");
  expect(open).toEqual([]);
});

// Every version must open the files of earlier ones, so this file must never be made again.
test("the first kind of encrypted file still opens", async () => {
  const text = readFileSync("src/copies-version-1.example.json", "utf8");
  const saved = await unlock(text, "invented example words");
  expect(saved.year).toBe(2025);
  // It asked about New York in another way. The engine still takes what comes out.
  expect(await engine.evaluate(JSON.stringify(saved))).not.toHaveProperty("problems");
});
