// What each option of a choice leads to, over every return. It recommends, and the person decides.
import { useEffect, useState } from "react";
import { isZero, showAmount } from "./amounts";
import { engine } from "./engine/client";
import type { AnswerFact, ComparedChoice, Return } from "./engine/generated/types";
import type { Saved, Value } from "./saved";
import { codeName } from "./screens";

/** Choices that the engine can compare. */
export const COMPARED: readonly AnswerFact[] = ["facts.federal_deduction"];

type Props = { fact: string; of: string; saved: Saved; returns: readonly Return[] };

function useComparison({ fact, of, saved, returns }: Props): ComparedChoice | undefined {
  const [found, setFound] = useState<ComparedChoice>();
  const names = returns.map(({ name }) => name).join("\n");
  useEffect(() => {
    let current = true;
    engine.compare(JSON.stringify(saved), names.split("\n")).then(
      (reply) => {
        if (current) setFound("choices" in reply ? reply.choices.find((choice) => choice.fact === fact && choice.of === of) : undefined);
      },
      // The question can be answered without this, and the rest of the page says if the engine has failed.
      () => current && setFound(undefined),
    );
    return () => {
      current = false;
    };
  }, [fact, of, saved, names]);
  return found;
}

/** What a return owes, where a refund is below zero. */
function balance(owed: string | null): string {
  if (owed === null) return "Not known yet";
  if (isZero(owed)) return "Nothing";
  return owed.startsWith("-") ? `Refund of ${showAmount(owed.slice(1))}` : `You owe ${showAmount(owed)}`;
}

export function Comparison(props: Props) {
  const found = useComparison(props);
  if (!found) return null;
  const name = (option: string) => codeName(found.fact, option);
  return (
    <div className="comparison" aria-live="polite">
      <p>
        {found.best !== null && found.saves !== null ? (
          <>
            <strong>“{name(found.best)}” leaves you {showAmount(found.saves)} better off</strong> over all of your returns this year.
          </>
        ) : found.options.some(({ total }) => total === null) ? (
          "We can compare these once the rest of your answers are in. You can choose now and change it later."
        ) : (
          "Both come to the same amount this year."
        )}
      </p>
      <div className="table" tabIndex={0} role="region" aria-label="What each choice leads to">
        <table>
          <thead>
            <tr>
              <th scope="col">Choice</th>
              {found.options[0]?.returns.map(({ name }) => <th scope="col" key={name}>{name}</th>)}
              <th scope="col">Together</th>
            </tr>
          </thead>
          <tbody>
            {found.options.map(({ option, returns, total }) => (
              <tr key={option}>
                <th scope="row">{name(option)}</th>
                {returns.map(({ name, owed }) => <td key={name}>{balance(owed)}</td>)}
                <td>{balance(total)}</td>
              </tr>
            ))}
          </tbody>
        </table>
      </div>
      <p className="hint">This doesn’t count next year. If you itemize, a state refund you get can be taxable income on next year’s federal return.</p>
    </div>
  );
}

/** Tells someone whose answers changed after they chose that another option is now better. */
export function BetterChoice({ chosen, ...props }: Props & { chosen: Value | undefined }) {
  const found = useComparison(props);
  if (!found || chosen === undefined || found.best === null || found.saves === null || found.best === chosen) return null;
  return (
    <p>
      You chose “{codeName(found.fact, String(chosen))}”. “{codeName(found.fact, found.best)}” would leave you {showAmount(found.saves)} better off over all of your returns this year.
    </p>
  );
}
