// Runs the engine away from the page, so that typing never waits for it.
import { answer, report } from "./connect";
import init, { compare, describe, evaluate, explain, years } from "./generated/henry_tax_wasm.js";
import { SIZE } from "./generated/size";
import { counted } from "./progress";

const calls = {
  years: () => JSON.stringify(Array.from(years())),
  describe,
  evaluate,
  compare,
  explain,
};

export type Call = { [Name in keyof typeof calls]: [Name, ...Parameters<(typeof calls)[Name]>] }[keyof typeof calls];

const file = new URL("./generated/henry_tax_wasm_bg.wasm", import.meta.url);
const ready = init({ module_or_path: fetch(file).then((response) => counted(response, SIZE, report)) });

answer<Call, string>(async ([name, ...inputs]) => {
  await ready;
  const run = calls[name] as (...inputs: unknown[]) => string;
  return run(...inputs);
});
