// What the engine worked out, or why it couldn't.
import { useEffect, useState } from "react";
import { isZero, showAmount } from "./amounts";
import { engine } from "./engine/client";
import type { About, Blocker, Description, Evaluated, ExplainedStep, Gap, Outcome, Return } from "./engine/generated/types";
import type { Saved } from "./saved";

export type Final =
  | { state: "refund" | "owed" | "even"; amount: string }
  | { state: "blocked"; missing: About[]; gaps: Gap[] };

function outcome(evaluated: Evaluated, fact: string, of: string): Outcome | undefined {
  return evaluated.results.find((result) => result.fact === fact && result.of === of);
}

export function finalOf(evaluated: Evaluated, about: Return, of = "return/r1"): Final {
  const refund = outcome(evaluated, about.refund, of);
  const owed = outcome(evaluated, about.owed, of);
  if (typeof refund?.value === "string" && typeof owed?.value === "string") {
    if (!isZero(refund.value)) return { state: "refund", amount: refund.value };
    if (!isZero(owed.value)) return { state: "owed", amount: owed.value };
    return { state: "even", amount: "0" };
  }
  const blockers = [refund?.blocked, owed?.blocked].filter((blocked): blocked is Blocker => Boolean(blocked));
  const once = <Entry extends About>(all: Entry[]) => [
    ...new Map(all.map((entry) => [`${entry.fact}:${entry.of}`, entry])).values(),
  ];
  return {
    state: "blocked",
    missing: once(blockers.flatMap((blocked) => blocked.missing)),
    gaps: once(blockers.flatMap((blocked) => blocked.unsupported)),
  };
}

const EFFECTS = {
  may_overpay: "Without it, you could pay too much tax.",
  may_underpay: "Without it, you could pay too little tax.",
  unclear: "Without it, your tax could be wrong either way.",
} as const;

export function Reasons({ gaps }: { gaps: Gap[] }) {
  return (
    <ul className="reasons">
      {[...new Map(gaps.map((gap) => [gap.reason, gap])).values()].map((gap) => (
        <li key={gap.reason}>
          {gap.reason} <span>{EFFECTS[gap.effect]}</span>
        </li>
      ))}
    </ul>
  );
}

export function Summary({ description, evaluated, busy }: { description: Description; evaluated: Evaluated; busy: boolean }) {
  return (
    <div className="summary" aria-live="polite" aria-busy={busy}>
      {description.returns.map((about) => {
        const final = finalOf(evaluated, about);
        return (
          <section key={about.name} data-return={about.name}>
            <h3>{about.name}</h3>
            {final.state === "blocked" ? (
              <>
                {final.gaps.length > 0 && (
                  <>
                    <p className="stopped">We can’t finish this return</p>
                    <Reasons gaps={final.gaps} />
                  </>
                )}
                {final.missing.length > 0 && (
                  <p className="waiting">
                    {final.missing.length === 1 ? "1 answer" : `${final.missing.length} answers`} still needed
                  </p>
                )}
              </>
            ) : (
              <p className="final">
                {{ refund: "Refund", owed: "You owe", even: "Nothing owed or refunded" }[final.state]}{" "}
                {final.state !== "even" && <strong>{showAmount(final.amount)}</strong>}
              </p>
            )}
          </section>
        );
      })}
    </div>
  );
}

/** Each rule behind a final result, with the official source it follows. */
export function Working({ saved, about, final }: { saved: Saved; about: Return; final: Final }) {
  const [open, setOpen] = useState(false);
  const [steps, setSteps] = useState<ExplainedStep[]>();
  const [problem, setProblem] = useState<string>();
  const fact = final.state === "owed" ? about.owed : about.refund;
  useEffect(() => {
    if (!open) return;
    let current = true;
    engine.explain(JSON.stringify(saved), fact, "return/r1").then(
      (reply) => {
        if (!current) return;
        if ("steps" in reply) setSteps(reply.steps);
        else setProblem(reply.problems.map(({ what }) => what).join("; "));
      },
      (error: Error) => current && setProblem(error.message),
    );
    return () => {
      current = false;
    };
  }, [open, saved, fact]);
  return (
    <details onToggle={(event) => setOpen(event.currentTarget.open)}>
      <summary>{about.name}: how we worked it out</summary>
      {problem && <p className="mistake">{problem}</p>}
      <div className="table" tabIndex={0} role="region" aria-label={`${about.name}: how we worked it out`}>
        <table>
          <thead>
            <tr>
              <th scope="col">What</th>
              <th scope="col">Amount</th>
              <th scope="col">Official source</th>
            </tr>
          </thead>
          <tbody>
            {steps
              ?.filter(({ source, outcome }) => source.from === "rule" && typeof outcome.value === "string")
              .map(({ about, source, outcome }) => (
                <tr key={outcome.fact}>
                  <th scope="row">{about}</th>
                  <td>{showAmount(String(outcome.value))}</td>
                  <td>{source.from === "rule" && source.cite}</td>
                </tr>
              ))}
          </tbody>
        </table>
      </div>
    </details>
  );
}
