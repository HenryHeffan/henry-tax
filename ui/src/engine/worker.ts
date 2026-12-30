// Runs the engine away from the page, so that typing never waits for it.
import init, { describe, evaluate, explain, years } from "./generated/henry_tax_wasm.js";

const calls = {
  years: () => JSON.stringify(Array.from(years())),
  describe,
  evaluate,
  explain,
};

export type Call = { [Name in keyof typeof calls]: [Name, ...Parameters<(typeof calls)[Name]>] }[keyof typeof calls];
export type Request = { id: number; call: Call };
export type Reply = { id: number; json: string } | { id: number; error: string };

const ready = init();

self.onmessage = async ({ data: { id, call } }: MessageEvent<Request>) => {
  const [name, ...inputs] = call;
  let reply: Reply;
  try {
    await ready;
    const run = calls[name] as (...inputs: unknown[]) => string;
    reply = { id, json: run(...inputs) };
  } catch (error) {
    reply = { id, error: String(error) };
  }
  self.postMessage(reply);
};
