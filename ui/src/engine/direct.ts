// For tests: the real engine, called directly, because Node has no web workers.
import { readFileSync } from "node:fs";
import { describe, evaluate, explain, initSync, years } from "./generated/henry_tax_wasm.js";
import type { engine as Engine } from "./client";

initSync({ module: readFileSync("src/engine/generated/henry_tax_wasm_bg.wasm") });

export const engine: typeof Engine = {
  years: async () => Array.from(years()),
  describe: async (year) => JSON.parse(describe(year)),
  evaluate: async (saved) => JSON.parse(evaluate(saved)),
  explain: async (saved, fact, of) => JSON.parse(explain(saved, fact, of)),
};
