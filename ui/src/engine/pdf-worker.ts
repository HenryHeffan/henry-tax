// The larger engine, which also fills in the official PDFs.
import { answer } from "./connect";
import init, { forms, pdf } from "./generated/pdf/henry_tax_wasm.js";

export type Call =
  | { make: "list"; saved: string }
  | { make: "pdf"; saved: string; form: string; of: string; draft: boolean; blank: Uint8Array };

const ready = init();

answer<Call, string | Uint8Array>(async (call) => {
  await ready;
  if (call.make === "list") return forms(call.saved);
  return pdf(call.saved, call.form, call.of, call.draft, call.blank);
});
