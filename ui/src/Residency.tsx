// Asks which states someone lived in, and says what we can't do for them.
import { useState } from "react";
import { inWords, type Residency, STATE_NAMES, STATES, type StateCode } from "./states";

export const RESIDENCY = "residency";
export const residencyQuestion = (year: number) => `Which states were you a resident of during ${year}?`;

type AskProps = {
  year: number;
  couple: boolean;
  states: Residency | undefined;
  onChange: (states: Residency | undefined) => void;
};

export function AskResidency({ year, couple, states, onChange }: AskProps) {
  const [adding, setAdding] = useState(false);
  const chosen = states ?? [];
  const rows = [...chosen, ...(adding || chosen.length === 0 ? [undefined] : [])];
  const choose = (at: number, value: string) => {
    setAdding(false);
    if (value === "none") return onChange([]);
    const next = chosen.toSpliced(at, 1, ...(value === "" ? [] : [value as StateCode]));
    onChange(next.length ? next : undefined);
  };
  return (
    <fieldset className="question residency" id={RESIDENCY} tabIndex={-1}>
      <legend>{residencyQuestion(year)}</legend>
      <p className="hint">
        Add each state that was your home, even for part of the year.
        {couple && " Include your spouse’s."}
      </p>
      {rows.map((state, at) => (
        <div className="state" key={state ?? "new"}>
          <select
            aria-label={at === 0 ? "State" : `State ${at + 1}`}
            value={state ?? (states && !adding ? "none" : "")}
            onChange={(event) => choose(at, event.target.value)}
          >
            <option value="">Choose a state</option>
            {chosen.length === 0 && <option value="none">I wasn’t a resident of any state</option>}
            {Object.entries(STATE_NAMES).map(([code, name]) => (
              <option key={code} value={code} disabled={code !== state && chosen.some((other) => other === code)}>
                {name}
              </option>
            ))}
          </select>
          {rows.length > 1 && (
            <button type="button" className="quiet" onClick={() => choose(at, "")}>
              Remove {state ? STATE_NAMES[state] : "this one"}
            </button>
          )}
        </div>
      ))}
      {chosen.length > 0 && !adding && (
        <button type="button" className="secondary small" onClick={() => setAdding(true)}>
          Add another state
        </button>
      )}
      <NoReturnFor states={chosen} />
    </fieldset>
  );
}

/** For residents of a state whose return we can't prepare. */
export function NoReturnFor({ states }: { states: Residency }) {
  const others = states.filter((state) => !STATES.some((ours) => ours === state));
  if (others.length === 0) return null;
  return (
    <p className="note">
      We can’t prepare a return for {inWords(others, "or")} yet. Check whether you have to file one there yourself.
    </p>
  );
}

/** For states that taxed someone who says that they lived somewhere else. */
export function NotResidentOf({ states }: { states: Residency }) {
  if (states.length === 0) return null;
  return (
    <p className="note">
      Your forms also show {inWords(states, "and")}, where you say you weren’t a resident. We can’t prepare nonresident returns yet. Check
      whether you have to file one there yourself.
    </p>
  );
}
