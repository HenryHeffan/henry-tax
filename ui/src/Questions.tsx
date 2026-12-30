// The questions on one screen, for the return and for each person on it. Only what can still
// matter is asked, as the engine sees it.
import { useState } from "react";
import type { AnswerFact, Description, Evaluated, FactDescription } from "./engine/generated/types";
import { placeOf, Question } from "./Question";
import { HOME } from "./states";
import { answer, answerTo, nameOfPerson, peopleOn, type Saved, type Value, withSpouse } from "./saved";

type Asked = { fact: FactDescription; of: string };
type Props = {
  description: Description;
  saved: Saved;
  evaluated: Evaluated;
  facts: readonly AnswerFact[];
  tick?: true | undefined;
  /** Shows every question, even though no result needs it. */
  all?: true | undefined;
  onChange: (change: (saved: Saved) => Saved) => void;
};

export function Questions({ description, saved, evaluated, facts, tick, all, onChange }: Props) {
  // Half of an amount, such as "1,", isn't an answer yet. The question must not vanish meanwhile.
  const [editing, setEditing] = useState<string>();
  const needed = new Set(evaluated.needed.map(({ fact, of }) => placeOf(fact, of))).add(editing ?? "");
  const about = (of: string, kind: string): Asked[] =>
    facts
      .flatMap((name) => description.facts.find((fact) => fact.fact === name && fact.of === kind) ?? [])
      .filter((fact) => all || fact.fact === HOME || answerTo(description, saved, fact, of) !== undefined || needed.has(placeOf(fact.fact, of)))
      .map((fact) => ({ fact, of }));
  const people = peopleOn(saved);
  // In the order of the screen, with each person's questions together.
  const groups = [
    { name: people.length > 1 ? (tick ? "Either of you" : "Both of you") : undefined, asked: about("return/r1", "return") },
    ...people.map((id) => ({ name: people.length > 1 ? nameOfPerson(id) : undefined, asked: about(`person/${id}`, "person") })),
    { name: undefined, asked: about("household", "household") },
  ].filter(({ asked }) => asked.length > 0);
  // On a form, names come before the address.
  if (all) groups.sort((a, b) => Number(a.asked[0]?.of === "return/r1") - Number(b.asked[0]?.of === "return/r1"));

  const set = ({ fact, of }: Asked, value: Value | undefined) =>
    onChange((saved) => {
      const next = answer(description, saved, fact, of, value);
      return fact.fact === "facts.filing_status" ? withSpouse(description, next, value === "married_joint") : next;
    });

  if (tick) {
    const open = groups.flatMap(({ asked }) => asked).filter(({ fact, of }) => answerTo(description, saved, fact, of) === undefined);
    const ticked = groups.some(({ asked }) => asked.some(({ fact, of }) => answerTo(description, saved, fact, of) === true));
    return (
      <>
        {groups.map(({ name, asked }, index) => (
          <fieldset className="question ticks" key={asked[0]?.of ?? index}>
            <legend>{name ?? "You"}</legend>
            {name === "Your spouse" && <p className="intro">Here “you” means your spouse.</p>}
            {asked.map((one) => (
              <label key={one.fact.fact} id={placeOf(one.fact.fact, one.of)} tabIndex={-1} data-fact={one.fact.fact} data-of={one.of}>
                <input
                  type="checkbox"
                  checked={answerTo(description, saved, one.fact, one.of) === true}
                  onChange={(event) => set(one, event.target.checked ? true : undefined)}
                />
                {one.fact.question ?? one.fact.about}
              </label>
            ))}
          </fieldset>
        ))}
        {open.length > 0 ? (
          <button
            type="button"
            className="secondary"
            onClick={() => onChange((saved) => open.reduce((saved, { fact, of }) => answer(description, saved, fact, of, false), saved))}
          >
            {ticked ? "None of the others apply" : "None of these apply"}
          </button>
        ) : (
          <p className="done">Everything here is answered. You can still change it.</p>
        )}
      </>
    );
  }
  return (
    <>
      {groups.map(({ name, asked }, index) => (
        <section key={asked[0]?.of ?? index} aria-label={name}>
          {name && <h2 className="person">{name}</h2>}
          {name === "Both of you" && <p className="intro">{all ? "Your home and phone." : "Answer for you and your spouse together."}</p>}
          {name === "Your spouse" && <p className="intro">In these questions, “you” means your spouse.</p>}
          {asked.map((one) => (
            <div key={one.fact.fact} onFocus={() => setEditing(placeOf(one.fact.fact, one.of))} onBlur={() => setEditing(undefined)}>
              <Question {...one} year={saved.year} value={answerTo(description, saved, one.fact, one.of)} onAnswer={(value) => set(one, value)} />
            </div>
          ))}
        </section>
      ))}
    </>
  );
}
