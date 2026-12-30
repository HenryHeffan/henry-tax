// The official forms, filled in. The large files behind this only load when it is opened.
import { useEffect, useState } from "react";
import type { FormStatus } from "./engine/generated/types";
import { pdfs } from "./engine/pdfs";
import { Reasons } from "./Results";
import type { Saved } from "./saved";
import { Progress } from "./Welcome";

/** Asks the browser to save a file. */
function download(name: string, bytes: Uint8Array) {
  const address = URL.createObjectURL(new Blob([bytes as Uint8Array<ArrayBuffer>], { type: "application/pdf" }));
  const link = document.createElement("a");
  link.href = address;
  link.download = name;
  link.click();
  setTimeout(() => URL.revokeObjectURL(address), 60_000);
}

/** `agencies` are the ones whose returns someone wants. */
export function Pdfs({ saved, agencies }: { saved: Saved; agencies: readonly string[] }) {
  const [found, setFound] = useState<{ of: Saved; forms: FormStatus[] }>();
  const [problem, setProblem] = useState<string>();
  useEffect(() => {
    let current = true;
    pdfs.list(JSON.stringify(saved)).then(
      (reply) => {
        if (!current) return;
        if ("forms" in reply) setFound({ of: saved, forms: reply.forms });
        else setProblem(reply.problems.map(({ what }) => what).join("; "));
      },
      (error: Error) => current && setProblem(error.message),
    );
    return () => {
      current = false;
    };
  }, [saved]);

  if (problem) return <p className="mistake" role="alert">{problem}</p>;
  if (!found) {
    return (
      <div aria-busy="true">
        <p>Loading the official forms…</p>
        <Progress done={false} />
      </div>
    );
  }
  const forms = found.forms.filter(({ agency, needed }) => needed !== false && agencies.includes(agency));
  return forms.map((form) => <OneForm key={`${form.agency} ${form.form} ${form.of}`} saved={found.of} form={form} />);
}

function OneForm({ saved, form }: { saved: Saved; form: FormStatus }) {
  const [busy, setBusy] = useState(false);
  const [problem, setProblem] = useState<string>();
  const { title, needed, ready, blocked, problems, by_hand, pdf } = form;
  const make = async () => {
    setBusy(true);
    setProblem(undefined);
    try {
      const name = `${saved.year}-${form.form}${ready ? "" : "-draft"}.pdf`;
      download(name, await pdfs.make(JSON.stringify(saved), form, !ready));
    } catch (error) {
      setProblem(error instanceof Error ? error.message : String(error));
    }
    setBusy(false);
  };
  const missing = blocked.missing.length;
  return (
    <section className="form" data-form={form.form}>
      <h2>{title}</h2>
      {needed === null && <p>We don’t know yet whether you need this one.</p>}
      {missing > 0 && <p className="waiting">{missing === 1 ? "1 answer" : `${missing} answers`} still needed</p>}
      {blocked.unsupported.length > 0 && <Reasons gaps={blocked.unsupported} />}
      {problems.length > 0 && (
        <ul className="reasons">
          {problems.map((what) => (
            <li key={what}>{what}</li>
          ))}
        </ul>
      )}
      {pdf === null ? (
        needed && <p className="stopped">You need this form, but we can’t fill it in yet.</p>
      ) : (
        <button type="button" className={ready ? undefined : "secondary"} disabled={busy} onClick={make}>
          {ready ? `Download ${title}` : `Download a draft of ${title}`}
        </button>
      )}
      {problem && <p className="mistake" role="alert">{problem}</p>}
      {by_hand.length > 0 && (
        <details>
          <summary>{title}: what to fill in yourself</summary>
          <dl>
            {by_hand.map(({ label, what }) => (
              <div key={label}>
                <dt>{label}</dt>
                <dd>{what}</dd>
              </div>
            ))}
          </dl>
        </details>
      )}
    </section>
  );
}
