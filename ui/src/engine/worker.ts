// Runs the engine away from the page, so that typing never waits for it.
import { answer } from "./connect";
import init, { describe, evaluate, explain, years } from "./generated/henry_tax_wasm.js";

const calls = {
  years: () => JSON.stringify(Array.from(years())),
  describe,
  evaluate,
  explain,
};

export type Call = { [Name in keyof typeof calls]: [Name, ...Parameters<(typeof calls)[Name]>] }[keyof typeof calls];

const ready = init();

answer<Call, string>(async ([name, ...inputs]) => {
  await ready;
  const run = calls[name] as (...inputs: unknown[]) => string;
  return run(...inputs);
});
