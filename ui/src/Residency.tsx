// Says what we can't do for people because of where they lived.
import { inWords, type Residency, STATES, type StateCode } from "./states";

/** For residents of a state whose return we can't prepare. */
export function NoReturnFor({ residency: { states, moved, abroad } }: { residency: Residency }) {
  const others = states.filter((state) => !STATES.some((ours) => ours === state));
  return (
    <>
      {others.length > 0 && (
        <p className="note">
          We can’t prepare a return for {inWords(others, "or")} yet. Check whether you have to file one there yourself.
        </p>
      )}
      {moved && (
        <p className="note">
          We can’t prepare state returns yet for someone who moved, or who had homes in more than one state or was away from theirs all year. Check what each state asks you to file.
        </p>
      )}
      {abroad && (
        <p className="note">
          Someone whose permanent home wasn’t in any state doesn’t get a state return here. A state can still ask for one if they worked there, or had a place to live there for most of the year.
        </p>
      )}
    </>
  );
}

/** For states that taxed someone who says that they lived somewhere else. */
export function NotResidentOf({ states }: { states: readonly StateCode[] }) {
  if (states.length === 0) return null;
  return (
    <p className="note">
      Your forms also show {inWords(states, "and")}, where you say you weren’t a resident. We can’t prepare nonresident returns yet. Check
      whether you have to file one there yourself.
    </p>
  );
}
