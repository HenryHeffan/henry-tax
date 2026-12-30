// Asks the engine questions. Every type here is generated from the Rust code.
import type { Description, Evaluated, Explained, Failed } from "./generated/types";
import type { Call, Reply, Request } from "./worker";

const worker = new Worker(new URL("./worker.ts", import.meta.url), { type: "module" });
const waiting = new Map<number, { resolve: (json: string) => void; reject: (error: Error) => void }>();
let last = 0;

worker.onmessage = ({ data }: MessageEvent<Reply>) => {
  const call = waiting.get(data.id);
  waiting.delete(data.id);
  if ("error" in data) call?.reject(new Error(data.error));
  else call?.resolve(data.json);
};
worker.onerror = () => {
  for (const { reject } of waiting.values()) reject(new Error("the tax engine couldn't start"));
  waiting.clear();
};

async function ask<Answer>(...call: Call): Promise<Answer> {
  const id = ++last;
  const json = await new Promise<string>((resolve, reject) => {
    waiting.set(id, { resolve, reject });
    worker.postMessage({ id, call } satisfies Request);
  });
  return JSON.parse(json);
}

export const engine = {
  years: () => ask<number[]>("years"),
  describe: (year: number) => ask<Description>("describe", year),
  evaluate: (saved: string) => ask<Evaluated | Failed>("evaluate", saved),
  explain: (saved: string, fact: string, of: string) =>
    ask<Explained | Failed>("explain", saved, fact, of),
};
