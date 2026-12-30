// One question, drawn from the engine's description of it.
import { useId, useState } from "react";
import { readAmount } from "./amounts";
import type { FactDescription } from "./engine/generated/types";
import type { Value } from "./saved";
import { codeName, PATTERNS } from "./screens";

type Props = {
  fact: FactDescription;
  of: string;
  year: number;
  value: Value | undefined;
  onAnswer: (value: Value | undefined) => void;
};

/** The id of a question on the page, so that a link can go to it. */
export const placeOf = (fact: string, of: string) => `${fact}:${of}`;

function wording(fact: FactDescription): string {
  if (fact.question) return fact.question;
  return fact.paper ? `Box ${fact.paper}: ${fact.about.replace(/\.$/, "")}` : fact.about;
}

export function Question(props: Props) {
  const { fact, of } = props;
  const place = { id: placeOf(fact.fact, of), "data-fact": fact.fact, "data-of": of, tabIndex: -1 };
  if (fact.kind === "yes_no" && fact.can_be_blank) {
    return (
      <div className="question tick" {...place}>
        <label>
          <input
            type="checkbox"
            checked={props.value === true}
            onChange={(event) => props.onAnswer(event.target.checked ? true : null)}
          />
          {wording(fact)}
        </label>
      </div>
    );
  }
  if (fact.kind === "yes_no" || (fact.kind === "code" && fact.codes.length <= 6)) {
    return (
      <div className="question" {...place}>
        <Choices {...props} />
      </div>
    );
  }
  return (
    <div className="question" {...place}>
      <Entry {...props} />
    </div>
  );
}

function Choices({ fact, of, value, onAnswer }: Props) {
  const choices: [string, Value][] =
    fact.kind === "yes_no"
      ? [["Yes", true], ["No", false]]
      : fact.codes.map((code) => [codeName(fact.fact, code), code]);
  return (
    <fieldset>
      <legend>{wording(fact)}</legend>
      <div className={fact.kind === "yes_no" ? "choices side-by-side" : "choices"}>
        {choices.map(([name, choice]) => (
          <label key={name}>
            <input
              type="radio"
              name={placeOf(fact.fact, of)}
              value={String(choice)}
              checked={value === choice}
              onChange={() => onAnswer(choice)}
            />
            {name}
          </label>
        ))}
      </div>
    </fieldset>
  );
}

function Entry({ fact, year, value, onAnswer }: Props) {
  const id = useId();
  const [typed, setTyped] = useState(typeof value === "string" || typeof value === "number" ? String(value) : "");
  const [left, setLeft] = useState(true);
  if (fact.kind === "code") {
    return (
      <>
        <label htmlFor={id}>{wording(fact)}</label>
        <select id={id} value={String(value ?? "")} onChange={(event) => onAnswer(event.target.value || undefined)}>
          <option value="">Choose…</option>
          {fact.codes.map((code) => (
            <option key={code} value={code}>
              {codeName(fact.fact, code)}
            </option>
          ))}
        </select>
      </>
    );
  }
  const read = reader(fact, year);
  const mistake = left && typed.trim() !== "" && read(typed) === undefined;
  return (
    <>
      <label htmlFor={id}>{wording(fact)}</label>
      <input
        id={id}
        type={fact.kind === "date" ? "date" : "text"}
        inputMode={fact.kind === "money" ? "decimal" : undefined}
        autoComplete="off"
        spellCheck={false}
        className={fact.kind}
        value={typed}
        aria-invalid={mistake}
        aria-describedby={mistake ? `${id}-mistake` : undefined}
        onFocus={() => setLeft(false)}
        onBlur={() => setLeft(true)}
        onChange={(event) => {
          // An entry that can't be read counts as unanswered. Keeping the last good one would
          // show a result for something that is no longer on the screen.
          setTyped(event.target.value);
          onAnswer(read(event.target.value));
        }}
      />
      {mistake && (
        <p className="mistake" id={`${id}-mistake`}>
          {fact.kind === "money"
            ? "Enter an amount such as 1,234.56."
            : fact.kind === "date"
              ? "Check this date."
              : (PATTERNS[fact.fact]?.[1] ?? "We can’t read this.")}
        </p>
      )}
    </>
  );
}

function reader(fact: FactDescription, year: number): (typed: string) => Value | undefined {
  switch (fact.kind) {
    case "money":
      return readAmount;
    case "date":
      // A date box reports years such as 0019 while someone is still typing.
      return (typed) => (typed >= "1900-01-01" && typed <= `${year}-12-31` ? typed : undefined);
    case "count":
      return (typed) => (/^\d{1,9}$/.test(typed.trim()) ? Number(typed) : undefined);
    case "rate":
      return (typed) => (/^\d{1,3}(\.\d{1,9})?$/.test(typed.trim()) ? typed.trim() : undefined);
    default: {
      const pattern = PATTERNS[fact.fact]?.[0];
      return (typed) => ((!pattern || pattern.test(typed.trim())) && typed.trim()) || undefined;
    }
  }
}
