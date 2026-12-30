// The official forms, filled in: one file for each government, and how to mail it. The large files
// behind this only load when it is opened.
import { type ReactNode, useEffect, useState } from "react";
import { download } from "./download";
import type { About, Address, Filing, FormStatus, Forms, Gap } from "./engine/generated/types";
import { pdfs } from "./engine/pdfs";
import { formsDownload, type Loaded } from "./engine/progress";
import { Download, Progress } from "./Progress";
import { placeOf } from "./Question";
import { Reasons } from "./Results";
import type { Saved } from "./saved";
import { STATE_NAMES, type StateCode } from "./states";

type Props = {
  found: Found;
  /** The agencies whose returns someone wants. */
  agencies: readonly string[];
  /** Where they live now, as far as we know. */
  home: StateCode | undefined;
  /** Goes to a question. */
  link: Link;
};
type Link = (about: About) => ReactNode;

export type Found = { of: Saved; reply: Forms };

/** What goes on the forms, once someone wants it. An older answer stays until there is a new one. */
export function useForms(saved: Saved | undefined, wanted: boolean): { found?: Found | undefined; problem?: string | undefined } {
  const [found, setFound] = useState<Found>();
  const [problem, setProblem] = useState<string>();
  useEffect(() => {
    if (!saved || !wanted) return;
    let current = true;
    pdfs.list(JSON.stringify(saved)).then(
      (reply) => {
        if (!current) return;
        if ("forms" in reply) setFound({ of: saved, reply });
        setProblem("forms" in reply ? undefined : reply.problems.map(({ what }) => what).join("; "));
      },
      (error: Error) => current && setProblem(error.message),
    );
    return () => {
      current = false;
    };
  }, [saved, wanted]);
  return { found: found?.of.year === saved?.year ? found : undefined, problem };
}

/** The places of the details that these agencies' forms show. */
export const detailsOn = ({ reply }: Found, agencies: readonly string[]): ReadonlySet<string> =>
  new Set(
    reply.forms
      .filter(({ agency, needed }) => agencies.includes(agency) && needed !== false)
      .flatMap(({ details }) => details.map(({ fact, of }) => placeOf(fact, of))),
  );

/** The places of the answers that these agencies' forms wait for. */
export const missingOn = ({ reply }: Found, agencies: readonly string[]): ReadonlySet<string> =>
  new Set(
    reply.forms
      .filter(({ agency, needed }) => agencies.includes(agency) && needed !== false)
      .flatMap(({ blocked }) => blocked.missing.map(({ fact, of }) => placeOf(fact, of))),
  );

export function FormsDownload() {
  return (
    <div aria-busy="true">
      <Download of={formsDownload} what="Downloading what fills in the forms" then="Filling in your forms" />
    </div>
  );
}

export function Pdfs({ found, agencies, home, link }: Props) {
  const { forms, filings } = found.reply;
  return filings
    .filter(({ agency }) => agencies.includes(agency))
    .map((filing) => (
      <OneFiling
        key={`${filing.agency} ${filing.of}`}
        saved={found.of}
        filing={filing}
        forms={forms.filter(({ agency, of, needed }) => agency === filing.agency && of === filing.of && needed !== false)}
        home={home}
        link={link}
      />
    ));
}

const answers = (count: number) => (count === 1 ? "1 answer" : `${count} answers`);

function Links({ to, link }: { to: ReadonlyMap<string, About>; link: Link }) {
  return (
    <ul className="needed">
      {[...to].map(([key, about]) => (
        <li key={key}>{link(about)}</li>
      ))}
    </ul>
  );
}

type FilingProps = { saved: Saved; filing: Filing; forms: readonly FormStatus[]; home: StateCode | undefined; link: Link };

function OneFiling({ saved, filing, forms, home, link }: FilingProps) {
  const [busy, setBusy] = useState<Loaded>();
  const [problem, setProblem] = useState<string>();
  const { agency, name, ready } = filing;
  const included = forms.filter(({ needed, pdf }) => needed === true && pdf !== null);
  const each = (abouts: readonly About[]) => new Map(abouts.map((about) => [placeOf(about.fact, about.of), about]));
  const missing = each(forms.flatMap(({ blocked }) => blocked.missing));
  // Nothing depends on these, but a form without them has blanks.
  const blank = each(forms.flatMap(({ blank }) => blank));
  const make = async () => {
    if (missing.size > 0 && !window.confirm(`Your ${name} return still needs ${answers(missing.size)}. A draft leaves those lines blank, and can’t be filed. Download it anyway?`)) return;
    if (missing.size === 0 && blank.size > 0 && !window.confirm(`${answers(blank.size)} that your ${name} forms ask for ${blank.size === 1 ? "is" : "are"} missing, so ${blank.size === 1 ? "there is a blank" : "there are blanks"} on them. Download them anyway?`)) return;
    setBusy({ loaded: 0 });
    setProblem(undefined);
    try {
      const bytes = await pdfs.make(JSON.stringify(saved), filing, included, !ready, setBusy);
      download(`${saved.year}-${agency}${ready ? "" : "-draft"}.pdf`, bytes as Uint8Array<ArrayBuffer>, "application/pdf");
    } catch (error) {
      setProblem(error instanceof Error ? error.message : String(error));
    }
    setBusy(undefined);
  };
  const gaps = new Map<string, Gap>(forms.flatMap(({ blocked }) => blocked.unsupported.map((gap) => [gap.fact, gap])));
  const problems = forms.flatMap(({ title, problems }) => problems.map((what) => `${title}: ${what}`));
  const byHand = included.filter(({ by_hand }) => by_hand.length > 0);
  return (
    <section className="form" data-agency={agency} aria-labelledby={`filing-${agency}`}>
      <h2 id={`filing-${agency}`}>{name}</h2>
      {missing.size > 0 && (
        <>
          <p className="waiting">{answers(missing.size)} still needed:</p>
          <Links to={missing} link={link} />
        </>
      )}
      {blank.size > 0 && (
        <details open={missing.size === 0}>
          <summary>{answers(blank.size)} to fill in the blanks on your forms</summary>
          <Links to={blank} link={link} />
        </details>
      )}
      {gaps.size > 0 && <Reasons gaps={[...gaps.values()]} />}
      {problems.length > 0 && (
        <ul className="reasons">
          {problems.map((what) => (
            <li key={what}>{what}</li>
          ))}
        </ul>
      )}
      {forms
        .filter(({ needed, pdf }) => needed === true && pdf === null)
        .map(({ title }) => (
          <p className="stopped" key={title}>
            You need {title}, but we can’t fill it in yet.
          </p>
        ))}
      <p>In the download: {included.map(({ title }) => title).join(", ")}.</p>
      <button type="button" className={ready ? undefined : "secondary"} disabled={busy !== undefined} onClick={make}>
        {ready ? "Download" : "Download a draft of"} your {name} return
      </button>
      {busy && <Progress what="Downloading the blank forms" then="Filling them in" now={busy} />}
      {problem && <p className="mistake" role="alert">{problem}</p>}
      {byHand.length > 0 && (
        <details>
          <summary>What to do by hand</summary>
          {byHand.map(({ form, title, by_hand }) => (
            <section key={form}>
              <h3>{title}</h3>
              <dl>
                {by_hand.map(({ label, what }) => (
                  <div key={label}>
                    <dt>{label}</dt>
                    <dd>{what}</dd>
                  </div>
                ))}
              </dl>
            </section>
          ))}
        </details>
      )}
      <h3>How to file it by mail</h3>
      {ready ? <Steps filing={filing} home={home} /> : <p>The steps and the address will be here once your return is finished.</p>}
    </section>
  );
}

function Steps({ filing, home }: { filing: Filing; home: StateCode | undefined }) {
  return (
    <>
      <p>Check every page before you send it. This is an unfinished experiment.</p>
      <p>
        These steps are based on{" "}
        <a href={filing.source.url} target="_blank" rel="noreferrer">
          {filing.source.what}
        </a>
        .
      </p>
      <ol className="filing">
        {filing.steps.map(({ title, what, link }) => (
          <li key={title}>
            <strong>{title}.</strong> {what}{" "}
            {link && (
              <a href={link.url} target="_blank" rel="noreferrer">
                Get {link.what}
              </a>
            )}
          </li>
        ))}
      </ol>
      <Mailing filing={filing} home={home} />
    </>
  );
}

/** The address, which for some agencies depends on where someone lives now. */
function Mailing({ filing: { agency, addresses, check, owed }, home: known }: { filing: Filing; home: StateCode | undefined }) {
  const everyone = addresses.find((address) => address.states.length === 0);
  // This can be a guess from where they lived in the tax year, so it is there to be changed.
  const [home, setHome] = useState<string>(known ?? "");
  const address = everyone ?? addresses.find((address) => address.states.includes(home));
  return (
    <div className="mailing">
      <h4>Where to mail it</h4>
      {!everyone && (
        <label className="home">
          The state you live in now
          <select value={home} onChange={(event) => setHome(event.target.value)} name={`home-${agency}`}>
            <option value="">Choose a state</option>
            {Object.entries(STATE_NAMES).map(([code, name]) => (
              <option key={code} value={code}>
                {name}
              </option>
            ))}
          </select>
        </label>
      )}
      {address && owed && <Where title="With a check or money order" lines={address.with_payment} home={home} check={check} />}
      {address && (
        <Where title={owed ? "If you pay online" : undefined} lines={address.without_payment} home={home} check={check} />
      )}
      {address && (
        <p className="cite">
          Before you mail it, make sure that it is still the address on{" "}
          <a href={check.url} target="_blank" rel="noreferrer">
            {check.what}
          </a>
          .
        </p>
      )}
    </div>
  );
}

type WhereProps = { title: string | undefined; lines: Address["with_payment"]; home: string; check: Filing["check"] };

function Where({ title, lines, home, check }: WhereProps) {
  return (
    <>
      {title && <p className="when">{title}:</p>}
      {lines ? (
        <address>
          {lines.map((line) => (
            <span key={line}>{line}</span>
          ))}
        </address>
      ) : (
        <p>
          The address for {STATE_NAMES[home as StateCode]} has changed since the instructions were printed. Use the one on{" "}
          <a href={check.url} target="_blank" rel="noreferrer">
            {check.what}
          </a>
          .
        </p>
      )}
    </>
  );
}
