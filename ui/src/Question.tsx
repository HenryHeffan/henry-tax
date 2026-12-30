// One question, drawn from the engine's description of it.
import { useId, useState } from "react";
import { readAmount } from "./amounts";
import type { FactDescription } from "./engine/generated/types";
import type { Value } from "./saved";
import { AUTOFILL, codeName, inParts, PATTERNS, wording } from "./screens";
import { isSpouse } from "./saved";
import { HOME, isState, STATE_NAMES, type StateCode } from "./states";

type Props = {
  fact: FactDescription;
  of: string;
  year: number;
  value: Value | undefined;
  /** For the spouse’s home: the state that was the filer’s, which is nearly always the same one. */
  filerHome?: StateCode | undefined;
  /** A short label, for a question in a group that has a title. */
  label?: string | undefined;
  onAnswer: (value: Value | undefined) => void;
};

/** The label of a question, and what helps to answer it. */
function parts({ fact, of, label }: Props): readonly [string, string | undefined] {
  return label === undefined ? inParts(wording(fact, of)) : [label, undefined];
}

function Hint({ id, children }: { id: string; children: string | undefined }) {
  return children ? <p className="hint" id={id}>{children}</p> : null;
}

/** The id of a question on the page, so that a link can go to it. */
export const placeOf = (fact: string, of: string) => `${fact}:${of}`;

export function Question(props: Props) {
  const { fact, of } = props;
  // Long questions and choices need the width of the form.
  const long = parts(props)[0].length > 70 || parts(props)[1] !== undefined || (fact.kind === "code" && fact.codes.length <= 6);
  const card = long ? "question wide" : "question";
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
          {wording(fact, of)}
        </label>
      </div>
    );
  }
  if (fact.fact === HOME) {
    return (
      <div className={card} {...place}>
        <HomeState {...props} />
      </div>
    );
  }
  if (fact.kind === "yes_no" || (fact.kind === "code" && fact.codes.length <= 6)) {
    return (
      <div className={card} {...place}>
        <Choices {...props} />
      </div>
    );
  }
  return (
    <div className={card} {...place}>
      <Entry {...props} />
    </div>
  );
}

function Choices(props: Props) {
  const { fact, of, value, onAnswer } = props;
  const id = useId();
  const [words, hint] = parts(props);
  const choices: [string, Value][] =
    fact.kind === "yes_no"
      ? [["Yes", true], ["No", false]]
      : fact.codes.map((code) => [codeName(fact.fact, code, of), code]);
  return (
    <fieldset aria-describedby={hint && id}>
      <legend>{words}</legend>
      <Hint id={id}>{hint}</Hint>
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

/** A list of states, and a second question for someone whom no single state fits. Both give one answer. */
function HomeState({ fact, of, value, filerHome, onAnswer }: Props) {
  const id = useId();
  // Until the second question is answered, there is no answer at all.
  const [chose, setChose] = useState(false);
  const [elsewhere, setElsewhere] = useState(false);
  const other = chose || (value !== undefined && !isState(value));
  const choose = (chosen: string) => {
    setChose(chosen === "other");
    onAnswer(isState(chosen) ? chosen : undefined);
  };
  const spouse = isSpouse(of);
  // Only the spouse has a filer's home to share. Saying no is not an answer until they say where.
  const shared = filerHome !== undefined && value === filerHome && !elsewhere;
  const list = filerHome === undefined || elsewhere || (value !== undefined && !shared);
  const states = (
    <>
      <label htmlFor={id}>{wording(fact, of)}</label>
      <p className="hint" id={`${id}-hint`}>
        Time away, such as for work or school, doesn’t change it. Choose “Something else” if {spouse ? "they" : "you"} moved or also had a home in another state.
      </p>
      <select id={id} aria-describedby={`${id}-hint`} value={other ? "other" : String(value ?? "")} onChange={(event) => choose(event.target.value)}>
        <option value="">Choose…</option>
        {fact.codes.filter(isState).map((code) => (
          <option key={code} value={code}>
            {codeName(fact.fact, code, of)}
          </option>
        ))}
        <option value="other">Something else</option>
      </select>
      {other && (
        <fieldset className="more">
          <legend>What fits you best?</legend>
          <div className="choices">
            {fact.codes.filter((code) => !isState(code)).map((code) => (
              <label key={code}>
                <input type="radio" name={placeOf(fact.fact, of)} value={code} checked={value === code} onChange={() => onAnswer(code)} />
                {codeName(fact.fact, code, of)}
              </label>
            ))}
          </div>
        </fieldset>
      )}
    </>
  );
  if (filerHome === undefined) return states;
  const share = (yes: boolean) => {
    setElsewhere(!yes);
    setChose(false);
    onAnswer(yes ? filerHome : undefined);
  };
  return (
    <>
      <fieldset>
        <legend>Was {STATE_NAMES[filerHome]} also your spouse’s permanent home all year?</legend>
        <div className="choices side-by-side">
          <label>
            <input type="radio" name={`${placeOf(fact.fact, of)}-shared`} value={filerHome} checked={shared} onChange={() => share(true)} />
            Yes
          </label>
          <label>
            <input type="radio" name={`${placeOf(fact.fact, of)}-shared`} value="no" checked={list} onChange={() => share(false)} />
            No
          </label>
        </div>
      </fieldset>
      {list && <div className="more">{states}</div>}
    </>
  );
}

function Entry(props: Props) {
  const { fact, of, year, value, onAnswer } = props;
  const id = useId();
  const [words, hint] = parts(props);
  const autoComplete = (!isSpouse(of) && AUTOFILL[fact.fact]) || "off";
  const hintId = hint && `${id}-hint`;
  const [typed, setTyped] = useState(typeof value === "string" || typeof value === "number" ? String(value) : "");
  const [left, setLeft] = useState(true);
  if (fact.kind === "code") {
    return (
      <>
        <label htmlFor={id}>{words}</label>
        <Hint id={`${id}-hint`}>{hint}</Hint>
        <select id={id} autoComplete={autoComplete} aria-describedby={hintId} value={String(value ?? "")} onChange={(event) => onAnswer(event.target.value || undefined)}>
          <option value="">Choose…</option>
          {fact.codes.map((code) => (
            <option key={code} value={code}>
              {codeName(fact.fact, code, of)}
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
      <label htmlFor={id}>{words}</label>
      <Hint id={`${id}-hint`}>{hint}</Hint>
      <input
        id={id}
        type={fact.kind === "date" ? "date" : "text"}
        inputMode={fact.kind === "money" ? "decimal" : undefined}
        autoComplete={autoComplete}
        spellCheck={false}
        className={fact.kind}
        value={typed}
        aria-invalid={mistake}
        aria-describedby={[hintId, mistake && `${id}-mistake`].filter(Boolean).join(" ") || undefined}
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
