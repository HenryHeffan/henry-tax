// The first thing people see. It shows at once, while the tax engine is still loading.
import { useState } from "react";
import { engineDownload } from "./engine/progress";
import { Download } from "./Progress";

export const EngineDownload = () => (
  <Download of={engineDownload} what="Downloading the tax engine" then="Starting the tax engine" />
);

/** Years that we know people want, but that the engine can't work out yet. */
export const comingYears = (years: readonly number[]) => [2026].filter((year) => !years.includes(year));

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
                <input type="radio" name="year" value={choice} disabled />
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
        </fieldset>
      )}
      <button type="button" disabled={year === undefined} onClick={() => year !== undefined && onStart(year)}>
        {ready ? "Start" : "Getting ready…"}
      </button>
      {!ready && <EngineDownload />}
    </main>
  );
}
