// The larger engine, which also fills in the official PDFs.
import { answer, report } from "./connect";
import init, { forms, bind } from "./generated/pdf/henry_tax_wasm.js";
import { SIZE } from "./generated/pdf/size";
import { counted } from "./progress";

export type Call =
  | { make: "list"; saved: string }
  | {
      make: "package";
      saved: string;
      agency: string;
      of: string;
      draft: boolean;
      names: string[];
      sizes: Uint32Array;
      /** Each form's official PDF, one after another. */
      blanks: Uint8Array;
    };

const file = new URL("./generated/pdf/henry_tax_wasm_bg.wasm", import.meta.url);
const ready = init({ module_or_path: fetch(file).then((response) => counted(response, SIZE, report)) });

answer<Call, string | Uint8Array>(async (call) => {
  await ready;
  if (call.make === "list") return forms(call.saved);
  return bind(call.saved, call.agency, call.of, call.draft, call.names, call.sizes, call.blanks);
});
