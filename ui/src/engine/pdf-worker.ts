// The larger engine, which also fills in the official PDFs.
import { answer, report } from "./connect";
import init, { forms, pdf } from "./generated/pdf/henry_tax_wasm.js";
import { SIZE } from "./generated/pdf/size";
import { counted } from "./progress";

export type Call =
  | { make: "list"; saved: string }
  | { make: "pdf"; saved: string; form: string; of: string; draft: boolean; blank: Uint8Array };

const file = new URL("./generated/pdf/henry_tax_wasm_bg.wasm", import.meta.url);
const ready = init({ module_or_path: fetch(file).then((response) => counted(response, SIZE, report)) });

answer<Call, string | Uint8Array>(async (call) => {
  await ready;
  if (call.make === "list") return forms(call.saved);
  return pdf(call.saved, call.form, call.of, call.draft, call.blank);
});
