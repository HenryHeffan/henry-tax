// The official forms. Nothing here is downloaded until someone opens their forms.
import { connect } from "./connect";
import type { Failed, FormStatus, Forms } from "./generated/types";
import type { Call } from "./pdf-worker";

/** Where the build puts each blank form, by its path inside `forms-src`. */
const BLANKS = import.meta.glob<string>("../../../forms-src/**/*.pdf", { query: "?url", import: "default" });

let call: ((call: Call) => Promise<string | Uint8Array>) | undefined;
const ask = (what: Call) => {
  call ??= connect(new Worker(new URL("./pdf-worker.ts", import.meta.url), { type: "module" }));
  return call(what);
};

export const pdfs = {
  list: async (saved: string): Promise<Forms | Failed> =>
    JSON.parse((await ask({ make: "list", saved })) as string),
  make: async (saved: string, { form, of, pdf }: FormStatus, draft: boolean): Promise<Uint8Array> => {
    const find = pdf === null ? undefined : BLANKS[`../../../forms-src/${pdf}`];
    if (!find) throw new Error(`the app doesn't have the blank ${form}`);
    const response = await fetch(await find());
    if (!response.ok) throw new Error("the blank form couldn't be downloaded");
    const blank = new Uint8Array(await response.arrayBuffer());
    return (await ask({ make: "pdf", saved, form, of, draft, blank })) as Uint8Array;
  },
};
