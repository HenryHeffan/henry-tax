// A list of forms, such as W-2s, with the boxes and rows of each.
import { useEffect, useRef } from "react";
import type { AnswerFact, Description, FactDescription, ListDescription } from "./engine/generated/types";
import { Question, placeOf } from "./Question";
import {
  addItem,
  answer,
  copied,
  type Holder,
  hasAnswers,
  isCopied,
  listIn,
  nameOf,
  nameOfPerson,
  peopleOn,
  removeItem,
  type Saved,
  setComplete,
  type Value,
} from "./saved";
import { ASKED_LATER, IN_ORDER, NEVER_A_CHILD, ON_STATE_FORM, saidYes, type Screen, SCREENS, STATE_FACTS } from "./screens";

/** What to ask about the person that an item belongs to, if they don’t simply own it. */
const OWNER_QUESTIONS: { readonly [list: string]: string } = {
  care_providers: "Who paid them (either of you, if both did)?",
  businesses: "Whose business is it?",
  other_states: "Whose pay did it tax (either of you, if both)?",
  students: "Who is the student (either of you, if it is a dependent)?",
};

/** Lists inside an item that have no box on paper: what the rows are, and what to call one. */
const WITHOUT_BOX: { readonly [list: string]: { title: string; one: string } } = {
  "businesses.costs": { title: "What it cost to run the business, except a car", one: "cost" },
};

/** Questions about a business that only follow one answer to another. */
const AFTER: { readonly [fact: string]: readonly [name: string, answer: Value] } = {
  "facts.businesses.parking_and_tolls": ["has_car_costs", true],
  "facts.businesses.has_unusual_car": ["has_car_costs", true],
  "facts.businesses.business_miles": ["has_car_costs", true],
  "facts.businesses.commuting_miles": ["has_car_costs", true],
  "facts.businesses.other_miles": ["has_car_costs", true],
  "facts.businesses.car_first_used": ["has_car_costs", true],
  "facts.businesses.car_used_privately": ["has_car_costs", true],
  "facts.businesses.has_another_car": ["has_car_costs", true],
  "facts.businesses.has_mileage_records": ["has_car_costs", true],
  "facts.businesses.mileage_records_are_written": ["has_mileage_records", true],
  "facts.businesses.has_unusual_home_office": ["uses_home_office", true],
  "facts.businesses.office_square_feet": ["uses_home_office", true],
  "facts.businesses.home_square_feet": ["uses_home_office", true],
  "facts.businesses.sends_1099s": ["must_send_1099s", true],
  "facts.businesses.costs.what": ["kind", "SomethingElse"],
};

type Shared = {
  description: Description;
  saved: Saved;
  onChange: (change: (saved: Saved) => Saved) => void;
  /** The places of the questions that can still matter. Only what has no paper to copy depends on it. */
  needed: ReadonlySet<string>;
};

export function Forms({ description, saved, onChange, needed, list: wanted }: Shared & { list: NonNullable<Screen["list"]> }) {
  const list = description.lists.find((found) => found.list === wanted.name);
  if (!list) return null;
  const { items, complete } = listIn(description, saved, list, "household");
  const shared = { description, saved, onChange, needed };
  // Only something printed has boxes that can be blank.
  const boxes = description.facts.some((fact) => fact.of === list.list && fact.paper);
  return (
    <>
      {items.map((item, index) => {
        const of = nameOf(list, "household", item.id);
        const title = `${wanted.one} ${index + 1}`;
        const done = isCopied(description, item, list.list);
        return (
          <section className="form" key={item.id} aria-labelledby={of} data-item={of}>
            <header>
              <h2 id={of}>{title}</h2>
              <button
                type="button"
                className="quiet"
                onClick={() => {
                  if (!hasAnswers(description, item, list.list) || window.confirm(`Remove ${title} and everything you ${boxes ? "copied from" : "entered for"} it?`))
                    onChange((saved) => removeItem(description, saved, list, "household", item.id));
                }}
              >
                Remove {title}
              </button>
            </header>
            <Fields {...shared} list={list} item={item} of={of} />
            {!boxes ? null : done ? (
              <p className="done">Copied. Empty boxes count as blank on the paper.</p>
            ) : (
              <button type="button" onClick={() => onChange((saved) => copied(description, saved, list, of))}>
                That’s everything on {title}
              </button>
            )}
          </section>
        );
      })}
      <button type="button" className="secondary" onClick={() => onChange((saved) => addItem(description, saved, list, "household"))}>
        {wanted.add}
      </button>
      {/* They said that there is one, so an empty list is never all of them. */}
      {(list.list !== "other_states" || items.length > 0) && <Complete {...shared} list={list} of="household" value={complete} />}
    </>
  );
}

/** Asks whether that is all of them. It belongs to the list, so it isn't among the other facts. */
function Complete({ description, saved, onChange, list, of, value }: Shared & { list: ListDescription; of: string; value: boolean | undefined }) {
  return (
    <Question
      fact={{
        fact: list.complete as FactDescription["fact"],
        of: list.inside,
        name: "complete",
        kind: "yes_no",
        codes: [],
        about: list.about,
        question: list.question,
        hint: null,
        paper: null,
        can_be_blank: false,
        choice: false,
      }}
      of={of}
      year={saved.year}
      value={value}
      onAnswer={(value) => onChange((saved) => setComplete(description, saved, list, of, value === true))}
    />
  );
}

/** Asks a few more questions about each form that is already listed on another screen. */
export function OnEach({ description, saved, onChange, onEach }: Omit<Shared, "needed"> & { onEach: NonNullable<Screen["onEach"]> }) {
  const list = description.lists.find((found) => found.list === onEach.list);
  const one = SCREENS.find((screen) => screen.list?.name === onEach.list)?.list?.one;
  if (!list) return null;
  const facts = onEach.ask.flatMap(({ fact, after }) => (saidYes(description, saved, after) ? (description.facts.find((found) => found.fact === fact) ?? []) : []));
  const owner = description.facts.find((fact) => fact.fact === list.owner);
  const several = peopleOn(saved).length > 1;
  const { items } = listIn(description, saved, list, "household");
  if (items.length === 0) return <p>You haven’t added a {one} yet. Say that you got one under “Your forms”.</p>;
  return items.map((item, index) => {
    const of = nameOf(list, "household", item.id);
    const whose = owner && item[owner.name];
    return (
      <section className="form" key={item.id} aria-labelledby={`${of}-more`} data-more={of}>
        <header>
          <h2 id={`${of}-more`}>
            {one} {index + 1}
            {several && typeof whose === "string" && `, ${nameOfPerson(whose)}`}
          </h2>
        </header>
        <div className="fields">
          {facts.map((fact) => (
            <Question
              key={fact.fact}
              fact={fact}
              of={of}
              year={saved.year}
              value={item[fact.name] as Value | undefined}
              onAnswer={(value) => onChange((saved) => answer(description, saved, fact, of, value))}
            />
          ))}
        </div>
      </section>
    );
  });
}

/** Asks which kinds of form there are, so that nobody sees the others. */
export function Kinds({ description, saved, onChange, screens }: Omit<Shared, "needed"> & { screens: readonly Screen[] }) {
  const kinds = screens.flatMap(({ list: wanted }) => {
    const list = description.lists.find((found) => found.list === wanted?.name);
    return list && wanted ? [{ list, wanted, ...listIn(description, saved, list, "household") }] : [];
  });
  const open = kinds.filter(({ items, complete }) => items.length === 0 && complete !== true);
  return (
    <fieldset className="question ticks">
      <legend>Which of these did you get{peopleOn(saved).length > 1 ? ", either of you" : ""}?</legend>
      {kinds.map(({ list, wanted, items }) => (
        <label key={list.list} id={placeOf(list.complete, "household")} tabIndex={-1} data-list={list.list}>
          <input
            type="checkbox"
            checked={items.length > 0}
            onChange={(event) => {
              const add = event.target.checked;
              const loses = !add && items.some((item) => hasAnswers(description, item, list.list));
              if (loses && !window.confirm(`Remove ${items.length === 1 ? "it" : `all ${items.length}`} and everything you copied?`)) return;
              onChange((saved) => {
                const open = setComplete(description, saved, list, "household", undefined);
                if (add) return addItem(description, open, list, "household");
                return items.reduce((saved, item) => removeItem(description, saved, list, "household", item.id), open);
              });
            }}
          />
          {wanted.kind}
        </label>
      ))}
      {open.length > 0 ? (
        <button
          type="button"
          className="secondary"
          onClick={() =>
            onChange((saved) => open.reduce((saved, { list }) => setComplete(description, saved, list, "household", true), saved))
          }
        >
          {open.length === kinds.length ? "None of these" : "None of the others"}
        </button>
      ) : (
        <p className="done">That’s all of them. You can still change this.</p>
      )}
    </fieldset>
  );
}

/** Lettered boxes come first, then numbered ones, as on the paper. What has no box leads its row. */
function byBox(a: string | null, b: string | null): number {
  const rank = (box: string | null) => (box === null ? 0 : /^\d/.test(box) ? 2 : 1);
  return rank(a) - rank(b) || (a ?? "").localeCompare(b ?? "", "en", { numeric: true });
}

const IF_NEEDED: ReadonlySet<string> = new Set<AnswerFact>(["facts.dependent.ssn_valid_for_work", "facts.dependent.full_time_student", "facts.dependent.disabled", "facts.dependent.cannot_care_for_self", "facts.dependent.citizen_or_national", "facts.dependent.relative_with_more_income", "facts.dependent.care_costs", "facts.dependent.gross_income", "facts.dependent.over_half_of_support", "facts.dependent.special_relative", "facts.dependent.lived_with_you_most_of_year", "facts.dependent.months_lived_with_you", "facts.dependent.other_parent_released", "facts.dependent.special_released", "facts.dependent.only_signed_release", "facts.dependent.kept_up_their_home", "facts.students.claimed_four_times", "facts.students.half_time_for_degree", "facts.students.finished_four_years", "facts.students.drug_felony", "facts.students.books", "facts.other_states.adjustments"]);

/** What is only asked about a child, and not about a parent or grandparent. */
const ABOUT_A_CHILD: ReadonlySet<string> = new Set<AnswerFact>(["facts.dependent.lived_with_you_all_year", "facts.dependent.special"]);

/** What is only asked once the form shows state tax withheld. */
const IF_WITHHELD: ReadonlySet<string> = new Set<AnswerFact>(["facts.interest_forms.withheld_state", "facts.interest_forms.payer_id", "facts.dividend_forms.withheld_state", "facts.dividend_forms.payer_id"]);

/** Answers that only go on one state form, and the engine’s result for it. A year without the form has no such result. */
const ONLY_ON: { readonly [fact: string]: string } = {
  "facts.interest_forms.payer_id": "ma.interest_form.payer_id",
  "facts.dividend_forms.payer_id": "ma.dividend_form.payer_id",
  "facts.unemployment_forms.payer": "ma.unemployment_form.payer",
  "facts.unemployment_forms.payer_id": "ma.unemployment_form.payer_id",
};

/** Their boxes hold totals for two kinds of sale, so each kind stays together. */
const IN_OUR_ORDER = "broker_forms";

/** They follow the last box, which is the one that brings them up. */
const afterBoxes = (fact: FactDescription | undefined) => Number(fact !== undefined && IF_WITHHELD.has(fact.fact));

/** A list inside an item goes where its first question does. */
const placeInOrder = ({ fact, inner }: { fact: FactDescription | undefined; inner: ListDescription | undefined }) =>
  IN_ORDER.findIndex((known) => (inner && WITHOUT_BOX[inner.list] ? known.startsWith(`facts.${inner.list}.`) : known === fact?.fact));

function Fields({ list, item, of, ...shared }: Shared & { list: ListDescription; item: Holder; of: string }) {
  const { description, saved, onChange, needed } = shared;
  // Someone who clears a box to type again must not lose the box before the engine has caught up.
  const answered = useRef(new Set<string>());
  useEffect(() => {
    for (const fact of IF_NEEDED) if (item[fact.slice(fact.lastIndexOf(".") + 1)] !== undefined) answered.current.add(fact);
  });
  const wanted = (fact: string) => {
    if (ASKED_LATER.has(fact)) return false;
    // Nothing else about a loan matters unless its interest can be deducted.
    if (list.list === "car_loans" && !fact.endsWith(".qualifies")) return item.qualifies === true;
    const after = AFTER[fact];
    if (after && item[after[0]] !== after[1]) return false;
    // We can't handle an unusual business, so nothing after that answer matters.
    if (list.list === "businesses" && item.is_unusual === true && !/\.(work|is_unusual)$/.test(fact)) return false;
    if (fact.endsWith(".mileage_records_are_written") && item.has_car_costs !== true) return false;
    if (ABOUT_A_CHILD.has(fact) && NEVER_A_CHILD.has(item.relationship)) return false;
    if (ABOUT_A_CHILD.has(fact) && item.relationship !== undefined && item.birth_date !== undefined) {
      return needed.has(placeOf(fact, of)) || item[fact.slice(fact.lastIndexOf(".") + 1)] !== undefined;
    }
    // Nobody is asked about a child’s school or disability unless their age makes it matter, or about four years of college for a single course.
    if (IF_NEEDED.has(fact)) return needed.has(placeOf(fact, of)) || item[fact.slice(fact.lastIndexOf(".") + 1)] !== undefined || answered.current.has(fact);
    if (ONLY_ON[fact] && !description.results.some((result) => result.fact === ONLY_ON[fact])) return false;
    if (IF_WITHHELD.has(fact)) {
      const filled = item[fact.slice(fact.lastIndexOf(".") + 1)] !== undefined;
      // The number only goes on a list of tax withheld for Massachusetts.
      return filled || (Number(item.state_withheld ?? 0) !== 0 && (fact.endsWith("withheld_state") || item.withheld_state === "MA"));
    }
    const inner = description.lists.find((inner) => inner.inside === list.list && inner.name === "states");
    // The state gets a copy of this form only if it shows that state's tax.
    return !ON_STATE_FORM.has(fact) || !inner || listIn(description, saved, inner, of).items.some((row) => STATE_FACTS[fact]?.some((state) => state === row.state));
  };
  const facts = description.facts.filter((fact) => fact.of === list.list && fact.fact !== list.owner && wanted(fact.fact));
  const owner = description.facts.find((fact) => fact.fact === list.owner);
  const people = peopleOn(saved);
  const lists = description.lists.filter((inner) => inner.inside === list.list && !(list.list === "businesses" && item.is_unusual === true));
  const parts = [
    ...facts.map((fact) => ({ paper: fact.paper, fact, inner: undefined })),
    ...lists.map((inner) => ({ paper: inner.paper, fact: undefined, inner })),
  ].sort((a, b) => afterBoxes(a.fact) - afterBoxes(b.fact) || (list.list === IN_OUR_ORDER ? 0 : byBox(a.paper, b.paper)) || placeInOrder(a) - placeInOrder(b));
  return (
    <div className="fields">
      {/* With one person, whose form it is has only one answer. */}
      {owner && (people.length > 1 || item[owner.name] === undefined) && (
        <fieldset className="question owner" id={placeOf(owner.fact, of)} tabIndex={-1} data-fact={owner.fact} data-of={of}>
          <legend>{OWNER_QUESTIONS[list.list] ?? "Whose is it?"}</legend>
          <div className="choices side-by-side">
            {people.map((id) => (
              <label key={id}>
                <input
                  type="radio"
                  name={placeOf(owner.fact, of)}
                  value={id}
                  checked={item[owner.name] === id}
                  onChange={() => onChange((saved) => answer(description, saved, owner, of, id))}
                />
                {nameOfPerson(id)}
              </label>
            ))}
          </div>
        </fieldset>
      )}
      {parts.map(({ fact, inner }) =>
        fact ? (
          <Question
            key={fact.fact}
            fact={fact}
            of={of}
            year={saved.year}
            value={item[fact.name] as Value | undefined}
            onAnswer={(value) => {
              // Once the form is copied, emptying a box means it is blank on the paper.
              const blank = value === undefined && fact.can_be_blank && isCopied(description, item, list.list);
              onChange((saved) => answer(description, saved, fact, of, blank ? null : value));
            }}
          />
        ) : (
          inner && <Rows key={inner.list} {...shared} list={inner} of={of} />
        ),
      )}
    </div>
  );
}

function Rows({ list, of, ...shared }: Shared & { list: ListDescription; of: string }) {
  const { description, saved, onChange } = shared;
  const { items, complete } = listIn(description, saved, list, of);
  const plain = WITHOUT_BOX[list.list];
  const box = list.paper?.includes(" to ") ? `Boxes ${list.paper}` : `Box ${list.paper}`;
  const title = plain ? plain.title : list.paper ? `${box}: ${list.about.replace(/\.$/, "")}` : list.about;
  return (
    <fieldset className="rows" id={placeOf(list.complete, of)} tabIndex={-1} data-list={list.list}>
      <legend>{title}</legend>
      {items.map((row, index) => {
        const name = nameOf(list, of, row.id);
        return (
          <div className="row" key={row.id} data-item={name}>
            <Fields {...shared} list={list} item={row} of={name} />
            <button type="button" className="quiet" onClick={() => onChange((saved) => removeItem(description, saved, list, of, row.id))}>
              {plain ? `Remove ${plain.one} ${index + 1}` : `Remove row ${index + 1} of ${box.toLowerCase()}`}
            </button>
          </div>
        );
      })}
      <button type="button" className="secondary small" onClick={() => onChange((saved) => addItem(description, saved, list, of))}>
        {plain ? `Add a ${plain.one}` : `Add a row to ${box.toLowerCase()}`}
      </button>
      {/* Boxes are complete once the form is copied. Nothing else says so here. */}
      {plain && <Complete {...shared} list={list} of={of} value={complete} />}
    </fieldset>
  );
}
