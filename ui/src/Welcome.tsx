// The first thing people see. It shows at once, while the tax engine is still loading.
import { useState } from "react";
import { engineDownload } from "./engine/progress";
import { Download } from "./Progress";

export const EngineDownload = () => (
  <Download of={engineDownload} what="Downloading the tax engine" then="Starting the tax engine" />
);

/** Years that we know people want, but that the engine can't work out yet, and why. */
const COMING: Readonly<Record<number, string>> = {
  // The dates are our own guess. The instructions for 2023 and 2024 came out between December 27 and January 7.
  2026: "2026 isn’t ready because the IRS hasn’t finished its instructions for 2026 returns. We expect them in January 2027, and hope to add 2026 in early February.",
};

export const comingYears = (years: readonly number[]) => Object.keys(COMING).map(Number).filter((year) => !years.includes(year));

/** `years` is empty until the tax engine has loaded. */
export function Welcome({ years, onStart }: { years: readonly number[]; onStart: (year: number) => void }) {
  const [year, setYear] = useState<number>();
  const ready = years.length > 0;
  return (
    <main className="alone welcome">
      <p className="name">henry-tax</p>
      <h1>Work out your US taxes on your own device</h1>
      <p className="warning">
        <strong>This is an unfinished experiment.</strong> Try it with made-up numbers. Don’t file anything based on it.
      </p>
      <h2>How it works</h2>
      <ol>
        <li>Say which forms you got, such as a W-2, and copy the boxes from each one.</li>
        <li>Answer a few questions. You’re only asked what could change your result.</li>
        <li>See your refund or what you owe, and the official source of each amount.</li>
      </ol>
      <p>If something about your taxes is more than we can handle, we stop and say why.</p>
      <p>Everything stays in this browser. Nothing you type is ever sent anywhere.</p>
      {ready && (
        <fieldset className="question">
          <legend>Which year’s taxes do you want to prepare?</legend>
          <div className="choices side-by-side">
            {comingYears(years).map((choice) => (
              <label key={choice} className="coming">
                <input type="radio" name="year" value={choice} disabled aria-describedby={`coming-${choice}`} />
                {choice} (not ready yet)
              </label>
            ))}
            {years.toReversed().map((choice) => (
              <label key={choice}>
                <input type="radio" name="year" value={choice} checked={year === choice} onChange={() => setYear(choice)} />
                {choice}
              </label>
            ))}
          </div>
          {comingYears(years).map((choice) => (
            <p key={choice} className="intro" id={`coming-${choice}`}>{COMING[choice]}</p>
          ))}
        </fieldset>
      )}
      <button type="button" disabled={year === undefined} onClick={() => year !== undefined && onStart(year)}>
        {ready ? "Start" : "Getting ready…"}
      </button>
      {!ready && <EngineDownload />}
    </main>
  );
}
