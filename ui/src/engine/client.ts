// Asks the engine questions. Every type here is generated from the Rust code.
import type { Description, Evaluated, Explained, Failed } from "./generated/types";
import { connect } from "./connect";
import { engineDownload } from "./progress";
import type { Call } from "./worker";

const call = connect<Call, string>(new Worker(new URL("./worker.ts", import.meta.url), { type: "module" }), engineDownload.set);
const ask = async <Answer>(...inputs: Call): Promise<Answer> => JSON.parse(await call(inputs));

export const engine = {
  years: () => ask<number[]>("years"),
  describe: (year: number) => ask<Description>("describe", year),
  evaluate: (saved: string) => ask<Evaluated | Failed>("evaluate", saved),
  explain: (saved: string, fact: string, of: string) =>
    ask<Explained | Failed>("explain", saved, fact, of),
};
