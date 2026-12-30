// The official forms. Nothing here is downloaded until someone opens their forms.
import { connect } from "./connect";
import type { Failed, Filing, FormStatus, Forms } from "./generated/types";
import type { Call } from "./pdf-worker";
import { counted, formsDownload, type Loaded } from "./progress";

/** Where the build puts each blank form, by its path inside `forms-src`. This is only the addresses: `eager` saves a file for each. */
const BLANKS = import.meta.glob<string>("../../../forms-src/**/*.pdf", { query: "?url", import: "default", eager: true });

let call: ((call: Call) => Promise<string | Uint8Array>) | undefined;
const ask = (what: Call) => {
  call ??= connect(new Worker(new URL("./pdf-worker.ts", import.meta.url), { type: "module" }), formsDownload.set);
  return call(what);
};

export const pdfs = {
  list: async (saved: string): Promise<Forms | Failed> =>
    JSON.parse((await ask({ make: "list", saved })) as string),
  /** Everything for one agency in one file. `forms` are the ones to put in it. */
  make: async (
    saved: string,
    { agency, of }: Filing,
    forms: readonly FormStatus[],
    draft: boolean,
    report: (now: Loaded) => void,
  ): Promise<Uint8Array> => {
    const responses = await Promise.all(
      forms.map(async ({ form, pdf }) => {
        const find = pdf === null ? undefined : BLANKS[`../../../forms-src/${pdf}`];
        if (!find) throw new Error(`the app doesn't have the blank ${form}`);
        return fetch(find);
      }),
    );
    // A compressed file's length isn't the number of bytes that we'll count.
    const lengths = responses.map(({ headers }) =>
      headers.has("content-encoding") || !headers.has("content-length") ? Number.NaN : Number(headers.get("content-length")),
    );
    const sum = (numbers: readonly number[]) => numbers.reduce((sum, number) => sum + number, 0);
    const total = Number.isNaN(sum(lengths)) ? undefined : sum(lengths);
    const loaded = responses.map(() => 0);
    const blanks = await Promise.all(
      responses.map(async (response, at) => {
        const whole = counted(response, undefined, (now) => {
          loaded[at] = now.loaded;
          report({ loaded: sum(loaded), total });
        });
        return new Uint8Array(await whole.arrayBuffer());
      }),
    );
    const all = new Uint8Array(sum(blanks.map((blank) => blank.length)));
    let start = 0;
    for (const blank of blanks) {
      all.set(blank, start);
      start += blank.length;
    }
    const names = forms.map(({ form }) => form);
    const sizes = Uint32Array.from(blanks, (blank) => blank.length);
    return (await ask({ make: "package", saved, agency, of, draft, names, sizes, blanks: all })) as Uint8Array;
  },
};
