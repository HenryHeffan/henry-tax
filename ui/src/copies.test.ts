import { readFileSync } from "node:fs";
import { expect, test } from "vitest";
import { isLocked, lock, plain, unlock } from "./copies";
import { empty } from "./saved";

const copy = { saved: empty(2025, 1), states: ["NY", "NJ"] as const };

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
  expect(JSON.parse(plain(copy))).toEqual(copy.saved);
  expect(await unlock(plain(copy), "")).toEqual({ saved: copy.saved, states: undefined });
});

// Every version must open the files of earlier ones, so this file must never be made again.
test("the first kind of encrypted file still opens", async () => {
  const text = readFileSync("src/copies-version-1.example.json", "utf8");
  const { saved, states } = await unlock(text, "invented example words");
  expect(saved.year).toBe(2025);
  // It only knew whether someone wanted a New York return.
  expect(states).toEqual(["NY"]);
});
