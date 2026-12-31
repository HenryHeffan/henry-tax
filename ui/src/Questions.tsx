// The questions on one screen, for the return and for each person on it. Only what can still
// matter is asked, as the engine sees it.
import { Fragment, useRef, useState } from "react";
import type { AnswerFact, Description, Evaluated, FactDescription, Return } from "./engine/generated/types";
import { Borough, BY_BOROUGH, COUNTY, isElsewhere } from "./Borough";
import { COMPARED, Comparison } from "./Comparison";
import { placeOf, Question } from "./Question";
import { belongs, GROUPS, type Group, inParts, type Screen, wording } from "./screens";
import { HOME, isState, type StateCode } from "./states";
import { stateOfZip } from "./zip";
import { answer, answerTo, isSpouse, nameOfPerson, peopleOn, type Saved, type Value, withSpouse } from "./saved";

type Asked = { fact: FactDescription; of: string };
type Props = {
  description: Description;
  saved: Saved;
  evaluated: Evaluated;
  facts: readonly AnswerFact[];
  /** The returns that a choice can change. */
  returns: readonly Return[];
  tick?: true | undefined;
  asksEveryone?: true | undefined;
  onlyAbove?: Screen["onlyAbove"] | undefined;
  onlyIf?: Screen["onlyIf"] | undefined;
  onEach?: Screen["onEach"] | undefined;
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

/** How much of a line some short answers need, by the last part of their facts’ names. */
const SIZES: { readonly [name: string]: "small" | "large" } = {
  middle_initial: "small",
  street: "large",
  home_street: "large",
  zip_code: "small",
  home_zip_code: "small",
};

/** The questions of each card, in order. Those of a group share the first one’s card. */
function inCards(asked: readonly Asked[]): { group?: Group; asked: Asked[] }[] {
  const cards: { group?: Group; asked: Asked[] }[] = [];
  for (const one of asked) {
    const group = GROUPS.find(({ labels }) => one.fact.fact in labels);
    const card = group && cards.find((card) => card.group === group);
    const where = BY_BOROUGH.includes(one.fact.fact) && cards.find(({ asked }) => asked[0]?.fact.fact === COUNTY);
    if (card) card.asked.push(one);
    else if (where) where.asked.push(one);
    else cards.push(group ? { group, asked: [one] } : { asked: [one] });
  }
  return cards;
}

function Ticked({ words }: { words: string }) {
  const [question, hint] = inParts(words);
  return (
    <span>
      {question}
      {hint && <span className="hint"> {hint}</span>}
    </span>
  );
}

export function Questions({ description, saved, evaluated, facts, returns, tick, asksEveryone, onlyAbove, onlyIf, onEach, details, also, onChange }: Props) {
  // Half of an amount, such as "1,", isn't an answer yet. The question must not vanish meanwhile.
  const [editing, setEditing] = useState<string>();
  // A ZIP code isn't an answer while someone retypes it, so the state that the last one gave is kept here.
  const stateFromZip = useRef<StateCode>(undefined);
  const [elsewhere, setElsewhere] = useState(false);
  const needed = new Set(evaluated.needed.map(({ fact, of }) => placeOf(fact, of))).add(editing ?? "");
  const about = (of: string, kind: string): Asked[] =>
    facts
      .flatMap((name) => description.facts.find((fact) => fact.fact === name && fact.of === kind) ?? [])
      .filter((fact) => (details ? details.has(placeOf(fact.fact, of)) : fact.fact === HOME || answerTo(description, saved, fact, of) !== undefined || needed.has(placeOf(fact.fact, of)) || also?.has(placeOf(fact.fact, of))))
      .filter(({ fact }) => belongs(description, saved, { fact, of }, { asksEveryone, onlyAbove, onlyIf, onEach }))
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

  const ask = (one: Asked, label?: string) => (
    <div key={one.fact.fact} data-size={label && SIZES[one.fact.fact.split(".").at(-1) ?? ""]} onFocus={() => setEditing(placeOf(one.fact.fact, one.of))} onBlur={() => setEditing(undefined)}>
      <Question {...one} label={label} year={saved.year} filerHome={one.fact.fact === HOME ? filerHome(one.of) : undefined} value={answerTo(description, saved, one.fact, one.of)} onAnswer={(value) => set(one, value)} />
      {COMPARED.some((fact) => fact === one.fact.fact) && <Comparison fact={one.fact.fact} of={one.of} saved={saved} returns={returns} />}
    </div>
  );

  // The borough, and then the questions about it for someone who lived outside New York City.
  const askWhere = (asked: readonly Asked[], of: string) => {
    const parts = BY_BOROUGH.flatMap((name) => description.facts.find(({ fact }) => fact === name) ?? []);
    const answers = parts.map((fact) => answerTo(description, saved, fact, of));
    const outside = elsewhere || isElsewhere(answers);
    return (
      <Fragment key="borough">
        <Borough
          of={of}
          answers={answers}
          elsewhere={outside}
          onElsewhere={setElsewhere}
          onAnswer={(values) => onChange((saved) => parts.reduce((saved, fact, index) => answer(description, saved, fact, of, values[index]), saved))}
        />
        {outside && asked.map((one) => ask(one))}
      </Fragment>
    );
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
                <Ticked words={wording(one.fact, one.of)} />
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
          {name === "Both of you" && <p className="intro">{details ? "Where you live, how to reach you, and your return." : "Answer for you and your spouse together."}</p>}
          {inCards(asked).map(({ group, asked }) =>
            group ? (
              <fieldset className="question" key={group.title}>
                <legend>{group.title}</legend>
                {group.hint && <p className="hint">{group.hint}</p>}
                <div className="fields">{asked.map((one) => ask(one, group.labels[one.fact.fact as AnswerFact]))}</div>
              </fieldset>
            ) : asked[0]?.fact.fact === COUNTY ? (
              askWhere(asked, asked[0].of)
            ) : (
              asked.map((one) => ask(one))
            ),
          )}
        </section>
      ))}
    </>
  );
}
