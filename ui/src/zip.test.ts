import { expect, test } from "vitest";
import { STATE_NAMES } from "./states";
import { PREFIX_RANGES, stateOfZip } from "./zip";

test("a ZIP code gives its state", () => {
  const known = { "11201": "NY", "00501": "NY", "02204-7000": "MA", "06103": "CT", "73301": "TX", "20001": "DC", "20166": "VA", "99950": "AK" };
  for (const [zip, state] of Object.entries(known)) expect(stateOfZip(zip)).toBe(state);
  // Not in the state of the ZIP codes around them.
  const exceptions = { "06390": "NY", "06390-0001": "NY", "20588": "MD", "20598": "VA", "73960": "TX", "83414": "WY", "96799": undefined };
  for (const [zip, state] of Object.entries(exceptions)) expect(stateOfZip(zip)).toBe(state);
  // Puerto Rico, the military, an unused one and half a ZIP code.
  for (const zip of ["00901", "09001", "00001", "112", undefined]) expect(stateOfZip(zip)).toBeUndefined();
});

test("no ZIP code is in two states, and every state has some", () => {
  const sorted = [...PREFIX_RANGES].sort((a, b) => a.from.localeCompare(b.from));
  sorted.forEach(({ from, to }, index) => {
    expect(from <= to).toBe(true);
    if (index > 0) expect(sorted[index - 1]!.to < from).toBe(true);
  });
  expect(new Set(PREFIX_RANGES.map(({ state }) => state))).toEqual(new Set(Object.keys(STATE_NAMES)));
});
