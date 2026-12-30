import { useCallback, useEffect, useRef, useState } from "react";
import { engine } from "./engine/client";
import type { About, Description, Evaluated, Problem } from "./engine/generated/types";
import { Forms } from "./Forms";
import { placeOf, Question } from "./Question";
import { finalOf, Reasons, Summary, Working } from "./Results";
import { answer, answerTo, empty, type Saved } from "./saved";
import { SCREENS, type Screen, screensFor } from "./screens";
import { store } from "./store";

const REVIEW: Screen = { id: "review", title: "Review" };

/** Everything about the year on the screen. The three always belong together. */
type Open = { description: Description; saved: Saved };

export function App() {
  const [years, setYears] = useState<number[]>([]);
  const [open, setOpen] = useState<Open>();
  const [screen, setScreen] = useState("you");
  const [evaluated, setEvaluated] = useState<{ of: Saved; reply: Evaluated }>();
  const [problems, setProblems] = useState<Problem[]>([]);
  const [failure, setFailure] = useState<string>();
  const [goal, setGoal] = useState<string>();
  const heading = useRef<HTMLHeadingElement>(null);
  const moved = useRef(false);
  const fail = useCallback((error: unknown) => setFailure(error instanceof Error ? error.message : String(error)), []);

  const openYear = useCallback(async (year: number) => {
    const [description, saved] = await Promise.all([engine.describe(year), store.saved(year)]);
    setEvaluated(undefined);
    setProblems([]);
    setOpen({ description, saved: saved ?? empty(year, description.format) });
  }, []);

  useEffect(() => {
    (async () => {
      const [years, place] = await Promise.all([engine.years(), store.place()]);
      setYears(years);
      const year = place && years.includes(place.year) ? place.year : years.at(-1);
      if (year === undefined) throw new Error("there are no tax years");
      await openYear(year);
      if (place) setScreen(place.screen);
    })().catch(fail);
  }, [openYear, fail]);

  const saved = open?.saved;
  useEffect(() => {
    if (!saved) return;
    let current = true;
    engine.evaluate(JSON.stringify(saved)).then((reply) => {
      // A slower answer to an older question must not replace this one.
      if (!current) return;
      if ("problems" in reply) setProblems(reply.problems);
      else {
        setProblems([]);
        setEvaluated({ of: saved, reply });
      }
    }, fail);
    return () => {
      current = false;
    };
  }, [saved, fail]);

  const year = saved?.year;
  useEffect(() => {
    if (year !== undefined) store.setPlace({ year, screen }).catch(fail);
  }, [year, screen, fail]);

  // Takes people to the top of a new screen, or to the question they followed a link to.
  useEffect(() => {
    if (!moved.current) return;
    const place = goal === undefined ? undefined : document.getElementById(goal);
    (place ?? heading.current)?.focus();
    place?.scrollIntoView({ block: "center" });
  }, [screen, goal]);

  if (failure) {
    return (
      <main className="alone">
        <h1>Something went wrong</h1>
        <p>{failure}</p>
        <p>Your saved answers are still in this browser. Reload the page to try again.</p>
      </main>
    );
  }
  if (!open || !saved) return <main className="alone" aria-busy="true"><p>Starting…</p></main>;

  const { description } = open;
  const screens = [...screensFor(description), REVIEW];
  const at = Math.max(0, screens.findIndex(({ id }) => id === screen));
  const now = screens[at] ?? REVIEW;
  const go = (to: string, place?: string) => {
    moved.current = true;
    setGoal(place);
    setScreen(to);
    if (place === undefined) window.scrollTo(0, 0);
  };
  const change = (make: (saved: Saved) => Saved) => {
    setOpen((open) => {
      if (!open) return open;
      const saved = make(open.saved);
      store.save(saved).catch(fail);
      return { ...open, saved };
    });
  };
  const busy = problems.length === 0 && evaluated?.of !== saved;
  const next = screens[at + 1];
  const previous = screens[at - 1];

  return (
    <>
      <header>
      <p className="warning">
        <strong>This is an unfinished experiment.</strong> Try it with made-up numbers. Don’t file anything based on it.
      </p>
      <div className="top">
        <p className="name">henry-tax</p>
        <label>
          Tax year{" "}
          <select value={saved.year} onChange={(event) => openYear(Number(event.target.value)).catch(fail)}>
            {years.map((year) => (
              <option key={year}>{year}</option>
            ))}
          </select>
        </label>
      </div>
      </header>
      <div className="layout">
        <nav aria-label="Sections">
          <ol>
            {screens.map(({ id, title }) => (
              <li key={id}>
                <button type="button" aria-current={id === now.id ? "step" : undefined} onClick={() => go(id)}>
                  {title}
                </button>
              </li>
            ))}
          </ol>
        </nav>
        <main key={saved.year}>
          <h1 ref={heading} tabIndex={-1}>
            {now.title}
          </h1>
          {now.intro && <p className="intro">{now.intro}</p>}
          {now.facts?.map((name) => {
            const fact = description.facts.find((fact) => fact.fact === name);
            if (!fact) return null;
            const of = { person: "person/p1", return: "return/r1" }[fact.of] ?? fact.of;
            return (
              <Question
                key={name}
                fact={fact}
                of={of}
                year={saved.year}
                value={answerTo(description, saved, fact, of)}
                onAnswer={(value) => change((saved) => answer(description, saved, fact, of, value))}
              />
            );
          })}
          {now.list && <Forms description={description} saved={saved} onChange={change} list={now.list} />}
          {now.id === REVIEW.id && evaluated && (
            <Review description={description} screens={screens} saved={evaluated.of} evaluated={evaluated.reply} go={go} />
          )}
          <div className="steps">
            {previous && (
              <button type="button" className="secondary" onClick={() => go(previous.id)}>
                Back
              </button>
            )}
            {next && (
              <button type="button" className="next" onClick={() => go(next.id)}>
                Next: {next.title}
              </button>
            )}
          </div>
        </main>
        <aside aria-label="Your result so far">
          <h2>Your result so far</h2>
          {problems.length > 0 ? (
            <div role="alert">
              <p className="stopped">Some answers can’t be used</p>
              <ul>
                {problems.map(({ at, what }) => (
                  <li key={at + what}>
                    {at && `${at}: `}
                    {what}
                  </li>
                ))}
              </ul>
            </div>
          ) : (
            evaluated && <Summary description={description} evaluated={evaluated.reply} busy={busy} />
          )}
          <p className="private">Your answers are saved in this browser, unencrypted, and are never sent anywhere.</p>
          <button
            type="button"
            className="quiet"
            onClick={() => {
              if (!window.confirm("Delete every answer for every year from this browser? This can’t be undone.")) return;
              store.deleteEverything().then(() => window.location.reload(), fail);
            }}
          >
            Delete everything
          </button>
        </aside>
      </div>
    </>
  );
}

type ReviewProps = {
  description: Description;
  screens: readonly Screen[];
  saved: Saved;
  evaluated: Evaluated;
  go: (screen: string, place?: string) => void;
};

function Review({ description, screens, saved, evaluated, go }: ReviewProps) {
  return (
    <>
      {evaluated.needed.length > 0 && (
        <section>
          <h2>Still needed</h2>
          <ul className="needed">
            {evaluated.needed.map((about) => (
              <li key={placeOf(about.fact, about.of)}>
                <button type="button" className="link" onClick={() => go(screenOf(description, screens, about), placeOf(about.fact, about.of))}>
                  {wordsFor(description, saved, about)}
                </button>
              </li>
            ))}
          </ul>
        </section>
      )}
      {description.returns.map((about) => {
        const final = finalOf(evaluated, about);
        return (
          <section key={about.name}>
            <h2>{about.name}</h2>
            {final.state === "blocked" ? (
              final.gaps.length > 0 ? (
                <Reasons gaps={final.gaps} />
              ) : (
                <p>Answer the questions above to see your result.</p>
              )
            ) : (
              <Working saved={saved} about={about} final={final} />
            )}
          </section>
        );
      })}
    </>
  );
}

function screenOf(description: Description, screens: readonly Screen[], { fact, of }: About): string {
  const list = of === "household" ? description.lists.find((list) => list.complete === fact)?.list : of.split("/")[0];
  const outermost = list?.split(".")[0];
  const found = screens.find((screen) => screen.facts?.some((name) => name === fact) || screen.list?.name === outermost);
  return found?.id ?? REVIEW.id;
}

function wordsFor(description: Description, saved: Saved, { fact, of }: About): string {
  const known = description.facts.find((found) => found.fact === fact);
  const list = description.lists.find((found) => found.complete === fact);
  const words = known?.question ?? list?.question ?? known?.about ?? fact;
  const [kind = "", id] = of.split("/");
  const outer = description.lists.find((found) => found.list === kind.split(".")[0]);
  if (!outer) return words;
  const items = (saved.household[outer.name] as { items: { id: string }[] } | undefined)?.items ?? [];
  const form = items.findIndex((item) => item.id === id) + 1;
  const box = known?.paper ? `box ${known.paper}, ` : "";
  const one = SCREENS.find((screen) => screen.list?.name === outer.list)?.list?.one ?? outer.about;
  return `${one} ${form}: ${box}${words}`;
}
