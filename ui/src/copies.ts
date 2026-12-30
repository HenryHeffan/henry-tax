// A return as one file, to keep or to move to another browser. The browser's own cryptography
// does the work, and nothing leaves the device.
import type { Description } from "./engine/generated/types";
import type { Holder, Saved } from "./saved";
import { PRIVATE } from "./screens";
import { type Residency, residencyFrom } from "./states";

/** What a file holds. `states` are the ones that someone was a resident of, if they have said. */
export type Copy = { saved: Saved; states: Residency | undefined };

/** An encrypted file. Everything needed to open it is here but the passphrase. */
type Locked = { henry_tax: "encrypted"; version: 1; rounds: number; salt: string; nonce: string; data: string };

/** Each guess at the passphrase takes this much work. OWASP recommends it for this method. */
const ROUNDS = 600_000;
/** More than this is a file made to freeze the page. */
const MOST_ROUNDS = 10_000_000;

const toText = (bytes: Uint8Array<ArrayBuffer>) => btoa(Array.from(bytes, (byte) => String.fromCharCode(byte)).join(""));
const toBytes = (text: string) => Uint8Array.from(atob(text), (letter) => letter.charCodeAt(0));

async function keyFrom(passphrase: string, salt: BufferSource, rounds: number): Promise<CryptoKey> {
  // The same words typed on another device can have their accents stored in another way.
  const words = new TextEncoder().encode(passphrase.normalize("NFKC"));
  const base = await crypto.subtle.importKey("raw", words, "PBKDF2", false, ["deriveKey"]);
  const how = { name: "PBKDF2", hash: "SHA-256", salt, iterations: rounds };
  return crypto.subtle.deriveKey(how, base, { name: "AES-GCM", length: 256 }, false, ["encrypt", "decrypt"]);
}

export async function lock(copy: Copy, passphrase: string): Promise<string> {
  const salt = crypto.getRandomValues(new Uint8Array(16));
  const nonce = crypto.getRandomValues(new Uint8Array(12));
  const key = await keyFrom(passphrase, salt, ROUNDS);
  const data = await crypto.subtle.encrypt({ name: "AES-GCM", iv: nonce }, key, new TextEncoder().encode(JSON.stringify(copy)));
  const file: Locked = {
    henry_tax: "encrypted",
    version: 1,
    rounds: ROUNDS,
    salt: toText(salt),
    nonce: toText(nonce),
    data: toText(new Uint8Array(data)),
  };
  return JSON.stringify(file, undefined, 2);
}

/**
 * The same JSON that the engine reads, for scripts and assistants. It leaves out names, addresses and
 * the numbers of people and bank accounts, which nobody needs to work out a tax.
 */
export function plain({ saved }: Copy, description: Description): string {
  const copy = structuredClone(saved);
  for (const { fact, name, of } of description.facts) {
    if (!PRIVATE.has(fact)) continue;
    for (const holder of copy.household[of === "return" ? "returns" : "people"] as Holder[]) delete holder[name];
  }
  return JSON.stringify(copy, undefined, 2);
}

const NOT_OURS = "This isn’t a file that henry-tax made.";

function parse(text: string): Record<string, unknown> {
  let file: unknown;
  try {
    file = JSON.parse(text);
  } catch {
    throw new Error(NOT_OURS);
  }
  if (typeof file !== "object" || file === null || Array.isArray(file)) throw new Error(NOT_OURS);
  return file as Record<string, unknown>;
}

export const isLocked = (text: string) => parse(text).henry_tax === "encrypted";

/** Opens either kind of file. The engine still has to check what is in it. */
export async function unlock(text: string, passphrase: string): Promise<Copy> {
  const file = parse(text);
  if (file.henry_tax !== "encrypted") return { saved: savedFrom(file), states: undefined };
  const { version, rounds, salt, nonce, data } = file as unknown as Locked;
  if (version !== 1) throw new Error("A newer version of henry-tax made this file. Reload the page and try again.");
  if (!Number.isInteger(rounds) || rounds < 1 || rounds > MOST_ROUNDS) throw new Error(NOT_OURS);
  let opened: ArrayBuffer;
  try {
    const key = await keyFrom(passphrase, toBytes(salt), rounds);
    opened = await crypto.subtle.decrypt({ name: "AES-GCM", iv: toBytes(nonce) }, key, toBytes(data));
  } catch {
    throw new Error("That passphrase doesn’t open this file, or the file is damaged.");
  }
  const copy = parse(new TextDecoder().decode(opened));
  return { saved: savedFrom(copy.saved), states: residencyFrom(copy.states) };
}

function savedFrom(value: unknown): Saved {
  const { format, year, household } = (value ?? {}) as Partial<Saved>;
  if (typeof format !== "number" || typeof year !== "number" || typeof household !== "object") throw new Error(NOT_OURS);
  // A test case holds more than this, such as the answers it expects.
  return { format, year, household };
}
