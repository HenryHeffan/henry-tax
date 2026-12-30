// Saving a return to a file, and opening one.
import { type FormEvent, useRef, useState } from "react";
import { isLocked, lock, plain, unlock } from "./copies";
import type { Saved } from "./saved";
import { download } from "./download";
import type { Description } from "./engine/generated/types";

type Props = {
  saved: Saved;
  description: Description;
  /** Checks a return from a file and puts it on the screen. It throws if it can't be used. */
  onOpen: (saved: Saved) => Promise<void>;
};

const words = (error: unknown) => (error instanceof Error ? error.message : String(error));

export function Copies({ saved, description, onOpen }: Props) {
  const [first, setFirst] = useState("");
  const [second, setSecond] = useState("");
  const [chosen, setChosen] = useState<string>();
  const [passphrase, setPassphrase] = useState("");
  const [busy, setBusy] = useState(false);
  const [problem, setProblem] = useState<string>();
  const [done, setDone] = useState<string>();
  const picker = useRef<HTMLInputElement>(null);
  const { year } = saved;

  const attempt = async (work: () => Promise<string | undefined>) => {
    setBusy(true);
    setProblem(undefined);
    setDone(undefined);
    try {
      setDone(await work());
    } catch (error) {
      setProblem(words(error));
    }
    setBusy(false);
  };

  const save = (event: FormEvent) => {
    event.preventDefault();
    void attempt(async () => {
      if (first !== second) throw new Error("The two passphrases are different.");
      download(`henry-tax-${year}.henrytax`, await lock(saved, first), "application/json");
      setFirst("");
      setSecond("");
      return "Saved. Keep the passphrase somewhere safe: nobody can open the file without it.";
    });
  };

  const open = async (text: string, passphrase: string) => {
    await onOpen(await unlock(text, passphrase));
    setChosen(undefined);
    setPassphrase("");
    if (picker.current) picker.current.value = "";
    return "Opened. Your answers from the file are here now.";
  };

  return (
    <details className="copies">
      <summary>Save or open a file</summary>
      <form onSubmit={save}>
        <h3>Save this return</h3>
        <p>
          Your browser can clear what it stores, so keep a copy. It is encrypted with a passphrase that you choose. We can’t recover it if you
          forget it.
        </p>
        <label>
          Passphrase
          <input type="password" autoComplete="new-password" minLength={12} required aria-describedby="passphrase-hint" value={first} onChange={(event) => setFirst(event.target.value)} />
        </label>
        <p id="passphrase-hint" className="hint">
          At least 12 characters. A few unrelated words work well.
        </p>
        <label>
          Passphrase again
          <input type="password" autoComplete="new-password" required value={second} onChange={(event) => setSecond(event.target.value)} />
        </label>
        <button type="submit" className="small" disabled={busy}>
          Save an encrypted file
        </button>
        <button
          type="button"
          className="quiet"
          disabled={busy}
          onClick={() => {
            if (!window.confirm("Anyone who gets this file can read every answer in it. It leaves out names, addresses, Social Security numbers and bank details. Save it without encryption?")) return;
            download(`henry-tax-${year}.json`, plain(saved, description), "application/json");
          }}
        >
          Save without encryption, for a script or an assistant
        </button>
      </form>
      <form
        onSubmit={(event) => {
          event.preventDefault();
          if (chosen !== undefined) void attempt(() => open(chosen, passphrase));
        }}
      >
        <h3>Open a file</h3>
        <label>
          File
          <input
            ref={picker}
            type="file"
            accept=".henrytax,.json"
            disabled={busy}
            onChange={(event) => {
              const file = event.target.files?.[0];
              setChosen(undefined);
              if (!file) return;
              void attempt(async () => {
                const text = await file.text();
                if (!isLocked(text)) return open(text, "");
                setChosen(text);
                return undefined;
              });
            }}
          />
        </label>
        {chosen !== undefined && (
          <>
            <label>
              Its passphrase
              <input type="password" autoComplete="off" required value={passphrase} onChange={(event) => setPassphrase(event.target.value)} />
            </label>
            <button type="submit" className="small" disabled={busy}>
              Open it
            </button>
          </>
        )}
      </form>
      {problem && <p className="mistake" role="alert">{problem}</p>}
      {done && <p className="done" role="status">{done}</p>}
    </details>
  );
}
