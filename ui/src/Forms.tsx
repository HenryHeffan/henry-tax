// A list of forms, such as W-2s, with the boxes and rows of each.
import type { Description, FactDescription, ListDescription } from "./engine/generated/types";
import { Question, placeOf } from "./Question";
import {
  addItem,
  answer,
  copied,
  type Holder,
  isCopied,
  listIn,
  nameOf,
  removeItem,
  type Saved,
  setComplete,
  type Value,
} from "./saved";
import type { Screen } from "./screens";

type Shared = {
  description: Description;
  saved: Saved;
  onChange: (change: (saved: Saved) => Saved) => void;
};

export function Forms({ description, saved, onChange, list: wanted }: Shared & { list: NonNullable<Screen["list"]> }) {
  const list = description.lists.find((found) => found.list === wanted.name);
  if (!list) return null;
  const { items, complete } = listIn(description, saved, list, "household");
  const shared = { description, saved, onChange };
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
                  if (window.confirm(`Remove ${title} and everything you copied from it?`))
                    onChange((saved) => removeItem(description, saved, list, "household", item.id));
                }}
              >
                Remove {title}
              </button>
            </header>
            <Fields {...shared} list={list} item={item} of={of} />
            {done ? (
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
      <Question
        fact={{
          // "That's all of them" belongs to the list, so it isn't among the other facts.
          fact: list.complete as FactDescription["fact"],
          of: "household",
          name: "complete",
          kind: "yes_no",
          codes: [],
          about: list.about,
          question: list.question,
          paper: null,
          can_be_blank: false,
          choice: false,
        }}
        of="household"
        year={saved.year}
        value={complete}
        onAnswer={(value) => onChange((saved) => setComplete(description, saved, list, "household", value === true))}
      />
    </>
  );
}

/** Lettered boxes come first, then numbered ones, as on the paper. What has no box leads its row. */
function byBox(a: string | null, b: string | null): number {
  const rank = (box: string | null) => (box === null ? 0 : /^\d/.test(box) ? 2 : 1);
  return rank(a) - rank(b) || (a ?? "").localeCompare(b ?? "", "en", { numeric: true });
}

function Fields({ list, item, of, ...shared }: Shared & { list: ListDescription; item: Holder; of: string }) {
  const { description, saved, onChange } = shared;
  // With one person, whose form it is has only one answer.
  const facts = description.facts.filter((fact) => fact.of === list.list && fact.fact !== list.owner);
  const lists = description.lists.filter((inner) => inner.inside === list.list);
  const parts = [
    ...facts.map((fact) => ({ paper: fact.paper, fact, inner: undefined })),
    ...lists.map((inner) => ({ paper: inner.paper, fact: undefined, inner })),
  ].sort((a, b) => byBox(a.paper, b.paper));
  return (
    <div className="fields">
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
  const { items } = listIn(description, saved, list, of);
  const box = list.paper?.includes(" to ") ? `Boxes ${list.paper}` : `Box ${list.paper}`;
  const title = list.paper ? `${box}: ${list.about.replace(/\.$/, "")}` : list.about;
  return (
    <fieldset className="rows" id={placeOf(list.complete, of)} tabIndex={-1} data-list={list.list}>
      <legend>{title}</legend>
      {items.map((row, index) => {
        const name = nameOf(list, of, row.id);
        return (
          <div className="row" key={row.id} data-item={name}>
            <Fields {...shared} list={list} item={row} of={name} />
            <button type="button" className="quiet" onClick={() => onChange((saved) => removeItem(description, saved, list, of, row.id))}>
              Remove row {index + 1} of {box.toLowerCase()}
            </button>
          </div>
        );
      })}
      <button type="button" className="secondary small" onClick={() => onChange((saved) => addItem(description, saved, list, of))}>
        Add a row to {box.toLowerCase()}
      </button>
    </fieldset>
  );
}
