// What the engine worked out, or why it couldn't.
import { useEffect, useState } from "react";
import { isZero, showAmount } from "./amounts";
import { engine } from "./engine/client";
import type { About, Blocker, Evaluated, ExplainedStep, Gap, Outcome, Return } from "./engine/generated/types";
import { type Item, nameOfPerson, type Saved } from "./saved";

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

/** What each person can deduct of the money they put into IRAs, once that is known. */
export function IraResult({ people, evaluated }: { people: readonly string[]; evaluated: Evaluated }) {
  const amount = (fact: string, id: string) => {
    const found = evaluated.results.find((result) => result.fact === fact && result.of === `person/${id}`)?.value;
    return typeof found === "string" ? found : undefined;
  };
  return people.map((id) => {
    const put = amount("us.person.ira_contributions", id);
    const deducted = amount("us.person.ira_deduction", id);
    const rest = amount("us.person.nondeductible_ira", id);
    if (put === undefined || isZero(put) || deducted === undefined || rest === undefined) return null;
    const who = people.length > 1 ? `${nameOfPerson(id)}: ` : "";
    return (
      <p key={id} data-ira={id}>
        {who}
        {isZero(rest)
          ? `${who ? "we" : "We"} deduct all ${showAmount(put)}.`
          : `${who ? "at" : "At"} this income, we deduct ${showAmount(deducted)}. The other ${showAmount(rest)} can’t be deducted, and goes on line 1 of Form 8606.`}
      </p>
    );
  });
}

/** Why paying for childcare lowers no tax, once that is known. */
export function CareResult({ paid, evaluated }: { paid: boolean; evaluated: Evaluated }) {
  const amount = (fact: string) => {
    const found = outcome(evaluated, fact, "return/r1")?.value;
    return typeof found === "string" ? found : undefined;
  };
  const none = (fact: string) => isZero(amount(fact) ?? "1");
  if (!paid || !none("us.care_credit")) return null;
  const helped = !isZero(amount("us.care_benefits") ?? "0");
  let why = "you have no federal tax left for it to lower";
  if (helped && none("us.care_limit_after_benefits")) why = "your employer’s plan already paid as much as the credit allows";
  else if (helped && none("us.care_costs")) why = "your employer’s plan paid all of them";
  else if (none("us.care_costs")) why = "none of the costs you entered were for a child on your list while they were under 13";
  else if (none("us.care_costs_that_count")) why = "you (or either of you, if you file jointly) had no pay from a job this year";
  return <p data-care="none">Your childcare costs don’t lower your federal tax, because {why}.</p>;
}

/** Accounts abroad can need a report that isn’t part of any tax return. */
export function ForeignReport({ saved }: { saved: Saved }) {
  const about = (saved.household.returns as Item[] | undefined)?.[0];
  if (about?.had_foreign_account !== true || about.must_report_foreign_accounts !== true) return null;
  return <p data-foreign="report">You also have to report your foreign accounts online at fincen.gov, on FinCEN Form 114 (the FBAR). It is separate from your tax returns, and we can’t fill it in for you. The penalties for leaving it out can be large.</p>;
}

/** Why paying for college lowers no tax, once that is known. */
export function CollegeResult({ paid, evaluated }: { paid: boolean; evaluated: Evaluated }) {
  const amount = (fact: string) => {
    const found = outcome(evaluated, fact, "return/r1")?.value;
    return typeof found === "string" ? found : undefined;
  };
  const none = (fact: string) => isZero(amount(fact) ?? "1");
  if (!paid) return null;
  if (none("us.education_credit_room")) return <p data-college="none">Your income is too high for the credits for college costs, so you can leave the rest of this blank.</p>;
  if (!none("us.education_credits") || !none("us.refundable_opportunity_credit")) return null;
  let why = "you have no federal tax left for them to lower";
  if (none("us.opportunity_credit_before_income") && none("us.lifetime_costs")) why = "nothing that counts is left after tax-free help and refunds";
  else if (none("us.opportunity_credit") && none("us.lifetime_credit")) why = "your income is so close to the limit that nothing is left of the credits";
  return <p data-college="none">Your college costs don’t lower your federal tax, because {why}.</p>;
}

/** We don’t work out what is left of a loss, but nobody should lose it by not knowing. */
export function LossResult({ evaluated }: { evaluated: Evaluated }) {
  const amount = (fact: string) => Number(outcome(evaluated, fact, "return/r1")?.value ?? 0);
  const overall = amount("us.overall_gain");
  const counted = amount("us.capital_gain");
  if (overall >= 0 || (overall === counted && amount("us.taxable_income") > 0)) return null;
  return <p data-loss="left">Some of your investment loss may be left for next year, when it can lower your tax again. Keep a copy of this return, and use the Capital Loss Carryover Worksheet in next year’s instructions for Schedule D.</p>;
}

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

export function Summary({ returns, evaluated, busy }: { returns: readonly Return[]; evaluated: Evaluated; busy: boolean }) {
  return (
    <div className="summary" aria-live="polite" aria-busy={busy}>
      {returns.map((about) => {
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
