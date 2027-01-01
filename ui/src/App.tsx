import { type ReactNode, useCallback, useEffect, useRef, useState } from "react";
import { BetterChoice, COMPARED } from "./Comparison";
import { Copies } from "./Copies";
import { engine } from "./engine/client";
import type { About, Description, Evaluated, Problem, Return } from "./engine/generated/types";
import { Forms, Kinds, OnEach } from "./Forms";
import { detailsOn, FormsDownload, missingOn, Pdfs, useForms } from "./Pdfs";
import { placeOf } from "./Question";
import { Questions } from "./Questions";
import { NoReturnFor, NotResidentOf } from "./Residency";
import { CareResult, CollegeResult, ForeignReport, finalOf, IraResult, LossResult, Reasons, Summary, Working } from "./Results";
import { answerTo, empty, type Item, type Items, peopleOn, type Saved } from "./saved";
import { ASKED_LATER, asList, belongs, inParts, isPaper, saidYes, SCREENS, type Screen, screensFor, STATE_FACTS, wording } from "./screens";
import { HOME, homeState, type Residency, residencyOf, type State, STATES, statesOnForms } from "./states";
import { store } from "./store";
import { comingYears, EngineDownload, Welcome } from "./Welcome";

const REVIEW: Screen = { id: "review", title: "Review" };
const PDFS: Screen = {
  id: "pdfs",
  title: "Official forms",
  intro: "One file to print for each return, with every form it needs, and how to mail it.",
};

/** Everything about the year on the screen. The two always belong together. */
type Open = { description: Description; saved: Saved };

/** Which state each of the engine's returns is for. The federal one is for everybody. */
const STATE_OF: { [name: string]: State } = { "New York State and City": "NY", "Massachusetts": "MA" };
/** What the engine calls each state's tax agency. */
const AGENCIES: { [Name in State]: string } = { NY: "ny", MA: "ma" };

export function App() {
  const [years, setYears] = useState<number[]>([]);
  const [open, setOpen] = useState<Open>();
  const [screen, setScreen] = useState("you");
  const [evaluated, setEvaluated] = useState<{ of: Saved; reply: Evaluated }>();
  const [problems, setProblems] = useState<Problem[]>([]);
  const [failure, setFailure] = useState<string>();
  const [isNew, setIsNew] = useState<boolean>();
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
      const place = await store.place();
      setIsNew(place === undefined);
      const years = await engine.years();
      const latest = years.at(-1);
      if (latest === undefined) throw new Error("there are no tax years");
      setYears(years);
      // Someone new is asked which year they want.
      if (!place) return;
      await openYear(years.includes(place.year) ? place.year : latest);
      setScreen(place.screen);
    })().catch(fail);
  }, [openYear, fail]);

  const start = (year: number) => {
    setIsNew(false);
    openYear(year).catch(fail);
    // The browser may say no, and then it can clear the answers when it runs out of room.
    navigator.storage?.persist?.().catch(() => {});
  };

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

  // The screens that only fill in forms need to know what is on them.
  const forForms = screen === PDFS.id || SCREENS.some(({ id, details, formsNeed }) => (details || formsNeed) && id === screen);
  const forms = useForms(saved, forForms);

  const year = saved?.year;
  useEffect(() => {
    if (year !== undefined && isNew === false) store.setPlace({ year, screen }).catch(fail);
  }, [year, screen, isNew, fail]);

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
  if (isNew) return <Welcome years={years} onStart={start} />;
  if (!open || !saved) {
    return (
      <main className="alone" aria-busy="true">
        <EngineDownload />
      </main>
    );
  }

  const { description } = open;
  const residency = residencyOf(saved);
  const { states } = residency;
  const all = screensFor(description);
  const residentOf = (state: State) => states.includes(state);
  const listed = (name: string) =>
    ((saved.household[description.lists.find((list) => list.list === name)?.name ?? ""] as Items | undefined)?.items ?? []).length > 0;
  const returns = description.returns.filter(({ name }) => {
    const state = STATE_OF[name];
    return state === undefined || residentOf(state);
  });
  const agencies = ["us", ...STATES.filter(residentOf).map((state) => AGENCIES[state])];
  const isJoint = (saved.household.returns as Item[] | undefined)?.[0]?.filing_status === "married_joint";
  const wasAway = ((saved.household.dependents as Items | undefined)?.items ?? []).some((item) => item.lived_with_you_all_year === false);
  // Someone isn't asked for what only another state's return shows.
  const described = {
    ...description,
    facts: description.facts.filter(({ fact }) => {
      // Before 2025, a couple's federal return doesn't show where a relative lived, but Massachusetts asks. A child who wasn't there all year needs it too.
      if (fact === "facts.dependent.lived_with_you_most_of_year" && saved.year < 2025 && isJoint && !wasAway) return residentOf("MA");
      const states = STATE_FACTS[fact];
      return states === undefined || states.some(residentOf);
    }),
  };
  const isAbove = (name: string) => evaluated?.reply.results.some(({ fact, value }) => fact === name && Number(value) > 0) === true;
  const isAsked = (facts: readonly string[] = []) =>
    evaluated?.reply.needed.some(({ fact }) => facts.includes(fact)) === true ||
    description.facts.some((fact) => facts.includes(fact.fact) && answerTo(description, saved, fact, "return/r1") !== undefined);
  const refund = evaluated !== undefined && returns.some((about) => finalOf(evaluated.reply, about).state === "refund");
  const screens = [
    ...all.filter(
      ({ list, state, onlyIf, onlyAbove, onlyRefund, onlyIfAsked, facts }) =>
        (!list || onlyIf || listed(list.name)) && (!state || residentOf(state)) && (!onlyIf || asList(onlyIf).some((name) => saidYes(description, saved, name))) && (!onlyAbove || isAbove(onlyAbove)) && (!onlyRefund || refund) && (!onlyIfAsked || isAsked(facts)),
    ),
    REVIEW,
    PDFS,
  ];
  const at = Math.max(0, screens.findIndex(({ id }) => id === screen));
  const now = screens[at] ?? REVIEW;
  const asked = new Set<string>(now.details && screens.flatMap((screen) => ((screen.onlyAbove && screen.facts) || []).filter((fact) => belongs(description, saved, { fact, of: "return/r1" }, screen))));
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
  const openCopy = async (copy: Saved) => {
    if (!years.includes(copy.year)) throw new Error(`We can’t prepare a return for ${copy.year}.`);
    const reply = await engine.evaluate(JSON.stringify(copy));
    if ("problems" in reply) throw new Error(`This file can’t be used. ${reply.problems[0]?.at ?? ""}: ${reply.problems[0]?.what ?? ""}`);
    const old = await store.saved(copy.year);
    if (old && !window.confirm(`Replace your ${copy.year} answers in this browser with the ones in the file?`)) {
      throw new Error("Nothing was changed.");
    }
    await store.save(copy);
    await openYear(copy.year);
  };
  // The same goes for each person: one child who was away doesn't bring up where a relative lived.
  const people = (saved.household.dependents as Items | undefined)?.items ?? [];
  const unasked = new Set(
    saved.year < 2025 && isJoint && !residentOf("MA")
      ? people.filter((item) => item.lived_with_you_all_year !== false).map(({ id }) => placeOf("facts.dependent.lived_with_you_most_of_year", `dependent/${id}`))
      : [],
  );
  const needed = new Set(evaluated?.reply.needed.map(({ fact, of }) => placeOf(fact, of)).filter((place) => !unasked.has(place)));
  const busy = problems.length === 0 && evaluated?.of !== saved;
  const next = screens[at + 1];
  // Each kind of paper form sits under the screen where it was chosen.
  const linkTo = (about: About) => (
    <button type="button" className="link" onClick={() => go(screenOf(description, saved, screens, about), placeOf(about.fact, about.of))}>
      {wordsFor(description, saved, about)}
    </button>
  );
  const papers = screens.filter(isPaper);
  const link = ({ id, title }: Screen) => (
    <button type="button" aria-current={id === now.id ? "step" : undefined} onClick={() => go(id)}>
      {title}
    </button>
  );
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
            {comingYears(years).map((year) => (
              <option key={year} disabled>
                {year} (not ready yet)
              </option>
            ))}
          </select>
        </label>
      </div>
      </header>
      <div className="layout">
        <nav aria-label="Sections">
          <ol>
            {screens
              .filter((screen) => !isPaper(screen))
              .map((top) => (
                <li key={top.id}>
                  {link(top)}
                  {top.forms && papers.length > 0 && (
                    <ol>
                      {papers.map((paper) => (
                        <li key={paper.id}>{link(paper)}</li>
                      ))}
                    </ol>
                  )}
                </li>
              ))}
          </ol>
        </nav>
        <main key={saved.year}>
          <h1 ref={heading} tabIndex={-1}>
            {now.title}
          </h1>
          {now.intro && <p className="intro">{now.intro}</p>}
          {STATES.filter(residentOf).map((state) => now.also?.[state] && <p className="intro" key={state}>{now.also[state]}</p>)}
          {(now.details || now.id === PDFS.id) && problems.length === 0 && (forms.problem ? <p className="mistake" role="alert">{forms.problem}</p> : !forms.found && <FormsDownload />)}
          {/* What someone lists here can raise a question about it. */}
          {now.list && <Forms description={described} saved={saved} onChange={change} list={now.list} needed={now.formsNeed && forms.found ? new Set([...needed, ...missingOn(forms.found, agencies)]) : needed} />}
          {now.onEach && <OnEach description={description} saved={saved} onChange={change} onEach={now.onEach} />}
          {now.facts && evaluated && (!now.details || forms.found) && (
            <Questions
              description={description}
              saved={saved}
              evaluated={evaluated.reply}
              facts={now.facts.filter((fact) => !asked.has(fact))}
              returns={returns}
              tick={now.tick}
              asksEveryone={now.asksEveryone}
              onlyAbove={now.onlyAbove}
              onlyIf={now.onlyIf}
              onEach={now.onEach}
              also={now.formsNeed && forms.found && missingOn(forms.found, agencies)}
              details={now.details && forms.found && detailsOn(forms.found, agencies)}
              onChange={change}
            />
          )}
          {now.facts?.includes("facts.person.ira_contributions") && evaluated && <IraResult people={peopleOn(saved)} evaluated={evaluated.reply} />}
          {(now.facts?.includes("facts.has_unusual_care") || now.id === REVIEW.id) && evaluated && <CareResult paid={(saved.household.returns as Item[] | undefined)?.[0]?.paid_for_care === true} evaluated={evaluated.reply} />}
          {now.id === REVIEW.id && evaluated && <LossResult evaluated={evaluated.reply} />}
          {(now.facts?.includes("facts.has_unusual_education") || now.id === REVIEW.id) && evaluated && <CollegeResult paid={(saved.household.returns as Item[] | undefined)?.[0]?.paid_for_college === true} evaluated={evaluated.reply} />}
          {(now.facts?.includes("facts.had_foreign_account") || now.id === REVIEW.id) && <ForeignReport saved={saved} />}
          {now.facts?.includes(HOME) && <NoReturnFor residency={residency} />}
          {now.forms && <Kinds description={description} saved={saved} onChange={change} screens={all.filter(isPaper)} />}
          {now.id === REVIEW.id && evaluated && (
            <Review description={description} residency={residencyOf(evaluated.of)} returns={returns} saved={evaluated.of} evaluated={evaluated.reply} link={linkTo} />
          )}
          {now.id === PDFS.id && problems.length === 0 && !forms.problem && forms.found && (
            <Pdfs found={forms.found} link={linkTo} home={homeState(saved) ?? (states.length === 1 ? states[0] : undefined)} agencies={agencies} />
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
            evaluated && <Summary returns={returns} evaluated={evaluated.reply} busy={busy} />
          )}
          <p className="private">Your answers are saved in this browser, unencrypted, and are never sent anywhere.</p>
          <Copies description={description} saved={saved} onOpen={openCopy} />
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
  residency: Residency;
  returns: readonly Return[];
  saved: Saved;
  evaluated: Evaluated;
  /** Goes to a question. */
  link: (about: About) => ReactNode;
};

function Review({ description, residency, returns, saved, evaluated, link }: ReviewProps) {
  // What only another state's return needs isn't asked for.
  const missing = returns.flatMap((about) => {
    const final = finalOf(evaluated, about);
    return final.state === "blocked" ? final.missing.map(({ fact, of }) => placeOf(fact, of)) : [];
  });
  // Where each person lived decides which returns there are, so no return can say that it is missing.
  const homes = residency.unknown.map((id): About => ({ fact: HOME, of: `person/${id}` }));
  const needed = [...homes, ...evaluated.needed.filter(({ fact, of }) => fact !== HOME && missing.includes(placeOf(fact, of)))];
  // Someone who moved may well have been a resident of a state on their forms.
  const settled = !residency.moved && residency.unknown.length === 0;
  return (
    <>
      {needed.length > 0 && (
        <section>
          <h2>Still needed</h2>
          <ul className="needed">
            {needed.map((about) => (
              <li key={placeOf(about.fact, about.of)}>{link(about)}</li>
            ))}
          </ul>
        </section>
      )}
      {returns.map((about) => {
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
      {COMPARED.map((name) => {
        const fact = description.facts.find(({ fact }) => fact === name);
        return fact && <BetterChoice key={name} fact={name} of="return/r1" saved={saved} returns={returns} chosen={answerTo(description, saved, fact, "return/r1")} />;
      })}
      <NoReturnFor residency={residency} />
      {settled && <NotResidentOf states={statesOnForms(description, saved).filter((state) => !residency.states.includes(state))} />}
    </>
  );
}

function screenOf(description: Description, saved: Saved, screens: readonly Screen[], { fact, of }: About): string {
  const list = of === "household" ? description.lists.find((list) => list.complete === fact)?.list : of.split("/")[0];
  const outermost = list?.split(".")[0];
  const found = screens.find((screen) => (screen.facts?.some((name) => name === fact) && belongs(description, saved, { fact, of }, screen)) || (ASKED_LATER.has(fact) ? screen.onEach?.ask.some((later) => later.fact === fact) : screen.list?.name === outermost));
  // A kind of form that nobody has said they got.
  return found?.id ?? "forms";
}

function wordsFor(description: Description, saved: Saved, { fact, of }: About): string {
  const known = description.facts.find((found) => found.fact === fact);
  const list = description.lists.find((found) => found.complete === fact);
  const [words] = inParts((known && wording(known, of)) ?? list?.question ?? fact);
  const [kind = "", id] = of.split("/");
  const outer = description.lists.find((found) => found.list === kind.split(".")[0]);
  if (!outer) return words;
  const items = (saved.household[outer.name] as { items: { id: string }[] } | undefined)?.items ?? [];
  const form = items.findIndex((item) => item.id === id) + 1;
  // A row, such as one in box 12, is known by the box it is in.
  const rows = description.lists.find((found) => found.list === kind && found !== outer)?.paper;
  const box = rows && !/^Box/.test(words) ? `, box${rows.includes(" to ") ? "es" : ""} ${rows}` : "";
  const one = SCREENS.find((screen) => screen.list?.name === outer.list)?.list?.one ?? outer.about;
  return /^Box/.test(words) ? `${one} ${form}, b${words.slice(1)}` : `${one} ${form}${box}: ${words}`;
}
