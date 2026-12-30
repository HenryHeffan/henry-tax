// Where in New York someone lived. In New York City a borough answers three questions at once.
import { useId } from "react";
import { placeOf } from "./Question";

export const COUNTY = "facts.new_york.county";
const DISTRICT = "facts.new_york.school_district";
const CODE = "facts.new_york.school_district_code";

/** The questions that a borough answers. */
export const BY_BOROUGH: readonly string[] = [COUNTY, DISTRICT, CODE];

/**
 * The counties are from the instructions for Form IT-201, "New York State county of residence". Each
 * borough's page at https://www.tax.ny.gov/pit/file/school_district/ has its one district and code.
 */
export const BOROUGHS: Readonly<Record<string, readonly [county: string, district: string, code: string]>> = {
  Bronx: ["Bronx", "Bronx", "068"],
  Brooklyn: ["Kings", "Brooklyn", "071"],
  Manhattan: ["New York", "Manhattan", "369"],
  Queens: ["Queens", "Queens", "519"],
  "Staten Island": ["Richmond", "Richmond (Staten Island)", "622"],
};

const ELSEWHERE = "elsewhere";

type Props = {
  of: string;
  /** The county, school district and code so far. */
  answers: readonly unknown[];
  /** Whether someone has just said that they lived outside the city, which isn't an answer yet. */
  elsewhere: boolean;
  onElsewhere: (yes: boolean) => void;
  onAnswer: (answers: readonly (string | undefined)[]) => void;
};

/** Which borough these answers are for. Someone who typed anything else lives elsewhere, or made a mistake that they should see. */
export function boroughOf(answers: readonly unknown[]): string | undefined {
  if (answers.every((answer) => answer === undefined)) return undefined;
  const found = Object.entries(BOROUGHS).find(([, known]) => known.every((value, index) => value === answers[index]));
  return found?.[0] ?? ELSEWHERE;
}

export const isElsewhere = (answers: readonly unknown[]) => boroughOf(answers) === ELSEWHERE;

export function Borough({ of, answers, elsewhere, onElsewhere, onAnswer }: Props) {
  const id = useId();
  const chosen = elsewhere ? ELSEWHERE : boroughOf(answers);
  // The three questions are here until someone lives elsewhere, so links to them lead here.
  const here = chosen !== ELSEWHERE;
  return (
    <div className="question" id={here ? placeOf(COUNTY, of) : undefined} data-borough={of} tabIndex={-1}>
      {here && BY_BOROUGH.slice(1).map((fact) => <span key={fact} id={placeOf(fact, of)} tabIndex={-1} />)}
      <label htmlFor={id}>Where in New York did you live on December 31?</label>
      <p className="hint" id={`${id}-hint`}>In New York City, this gives us your county and school district.</p>
      <select
        id={id}
        aria-describedby={`${id}-hint`}
        value={chosen ?? ""}
        onChange={(event) => {
          const place = event.target.value;
          onElsewhere(place === ELSEWHERE);
          onAnswer(BOROUGHS[place] ?? [undefined, undefined, undefined]);
        }}
      >
        <option value="">Choose…</option>
        {Object.keys(BOROUGHS).map((name) => (
          <option key={name} value={name}>
            {name}
          </option>
        ))}
        <option value={ELSEWHERE}>Outside New York City</option>
      </select>
    </div>
  );
}
