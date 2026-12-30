// The questions on one screen, for the return and for each person on it. Only what can still
// matter is asked, as the engine sees it.
import { useRef, useState } from "react";
import type { AnswerFact, Description, Evaluated, FactDescription } from "./engine/generated/types";
import { placeOf, Question } from "./Question";
import { belongs, questionFor } from "./screens";
import { HOME, isState, type StateCode } from "./states";
import { stateOfZip } from "./zip";
import { answer, answerTo, isSpouse, nameOfPerson, peopleOn, type Saved, type Value, withSpouse } from "./saved";

type Asked = { fact: FactDescription; of: string };
type Props = {
  description: Description;
  saved: Saved;
  evaluated: Evaluated;
  facts: readonly AnswerFact[];
  tick?: true | undefined;
  /** For what only goes on the forms: the places of the questions that someone's forms show. */
  details?: ReadonlySet<string> | undefined;
  /** The places of questions that no result needs, but that a form waits for. */
  also?: ReadonlySet<string> | undefined;
  onChange: (change: (saved: Saved) => Saved) => void;
};

/**
 * Chooses the state that a new ZIP code is in, unless someone chose one other than the last ZIP code gave.
 * A ZIP code whose state we don't know takes back what the last one gave.
 */
function withState(description: Description, saved: Saved, last: StateCode | undefined, zip: Value | undefined, of: string): Saved {
  const state = description.facts.find(({ fact }) => fact === "facts.contact.state");
  if (!state || zip === undefined) return saved;
  const chosen = answerTo(description, saved, state, of);
  return chosen === undefined || chosen === last ? answer(description, saved, state, of, stateOfZip(zip)) : saved;
}

export function Questions({ description, saved, evaluated, facts, tick, details, also, onChange }: Props) {
  // Half of an amount, such as "1,", isn't an answer yet. The question must not vanish meanwhile.
  const [editing, setEditing] = useState<string>();
  // A ZIP code isn't an answer while someone retypes it, so the state that the last one gave is kept here.
  const stateFromZip = useRef<StateCode>(undefined);
  const needed = new Set(evaluated.needed.map(({ fact, of }) => placeOf(fact, of))).add(editing ?? "");
  const about = (of: string, kind: string): Asked[] =>
    facts
      .flatMap((name) => description.facts.find((fact) => fact.fact === name && fact.of === kind) ?? [])
      .filter((fact) => (details ? details.has(placeOf(fact.fact, of)) : fact.fact === HOME || answerTo(description, saved, fact, of) !== undefined || needed.has(placeOf(fact.fact, of)) || also?.has(placeOf(fact.fact, of))))
      .filter(({ fact }) => belongs(description, saved, { fact, of }, tick === true))
      .map((fact) => ({ fact, of }));
  const people = peopleOn(saved);
  // In the order of the screen, with each person's questions together.
  const groups = [
    { name: people.length > 1 ? (tick ? "Either of you" : "Both of you") : undefined, asked: about("return/r1", "return") },
    ...people.map((id) => ({ name: people.length > 1 ? nameOfPerson(id) : undefined, asked: about(`person/${id}`, "person") })),
    { name: undefined, asked: about("household", "household") },
  ].filter(({ asked }) => asked.length > 0);
  // On a form, names come before the address.
  if (details) groups.sort((a, b) => Number(a.asked[0]?.of === "return/r1") - Number(b.asked[0]?.of === "return/r1"));

  // The spouse is asked about the filer's state before any other.
  const filer = people[0];
  const homeFact = description.facts.find(({ fact }) => fact === HOME);
  const home = homeFact && filer && answerTo(description, saved, homeFact, `person/${filer}`);
  const filerHome = (of: string) => (isSpouse(of) && isState(home) ? home : undefined);

  const set = ({ fact, of }: Asked, value: Value | undefined) => {
    const isZip = fact.fact === "facts.contact.zip_code";
    const lastZip = isZip ? answerTo(description, saved, fact, of) : undefined;
    if (lastZip !== undefined) stateFromZip.current = stateOfZip(lastZip);
    const last = stateFromZip.current;
    onChange((saved) => {
      const next = answer(description, saved, fact, of, value);
      if (isZip) return withState(description, next, last, value, of);
      return fact.fact === "facts.filing_status" ? withSpouse(description, next, value === "married_joint") : next;
    });
  };

  if (tick) {
    const open = groups.flatMap(({ asked }) => asked).filter(({ fact, of }) => answerTo(description, saved, fact, of) === undefined);
    const ticked = groups.some(({ asked }) => asked.some(({ fact, of }) => answerTo(description, saved, fact, of) === true));
    return (
      <>
        {groups.map(({ name, asked }, index) => (
          <fieldset className="question ticks" key={asked[0]?.of ?? index}>
            <legend>{name ?? "You"}</legend>
            {asked.map((one) => (
              <label key={one.fact.fact} id={placeOf(one.fact.fact, one.of)} tabIndex={-1} data-fact={one.fact.fact} data-of={one.of}>
                <input
                  type="checkbox"
                  checked={answerTo(description, saved, one.fact, one.of) === true}
                  onChange={(event) => set(one, event.target.checked ? true : undefined)}
                />
                {questionFor(one.fact, one.of) ?? one.fact.about}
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
          {name === "Both of you" && <p className="intro">{details ? "Your home, phone and return." : "Answer for you and your spouse together."}</p>}
          {asked.map((one) => (
            <div key={one.fact.fact} onFocus={() => setEditing(placeOf(one.fact.fact, one.of))} onBlur={() => setEditing(undefined)}>
              <Question {...one} year={saved.year} filerHome={one.fact.fact === HOME ? filerHome(one.of) : undefined} value={answerTo(description, saved, one.fact, one.of)} onAnswer={(value) => set(one, value)} />
            </div>
          ))}
        </section>
      ))}
    </>
  );
}
