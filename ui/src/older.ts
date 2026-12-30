// Brings answers from an earlier version of the app up to date. It used to keep the states that
// someone was a resident of beside the return, and New York asked about each of them again.
import type { Holder, Saved } from "./saved";

const PAST = "new_york_person.";

/** Whether anything here is from before. The engine refuses facts it doesn't know. */
const OLD = ["state_resident_all_year", "city_resident_all_year", "city_resident_part_of_year", "city_home_for_184_days"].map(
  (name) => PAST + name,
);

function homeFrom(states: unknown, newYorkAllYear: unknown, alone: boolean): string | undefined {
  // Before the list, the app only kept whether someone wanted a New York return. A no said nothing
  // about where they lived.
  const wanted = (states as { "New York"?: unknown } | undefined)?.["New York"] === true ? ["NY"] : undefined;
  const listed = Array.isArray(states) ? states.filter((state) => typeof state === "string") : wanted;
  if (newYorkAllYear === true && (!listed || listed.includes("NY"))) return "NY";
  if (!listed) return undefined;
  if (listed.length === 0) return "NoState";
  if (newYorkAllYear === false && listed.includes("NY")) return alone ? "MoreThanOne" : undefined;
  if (listed.length === 1) return listed[0];
  // With a couple, the list didn't say whose state each one was.
  return alone ? "MoreThanOne" : undefined;
}

/** `states` is the old list, if there is one. An answer that can't be carried over is asked again. */
export function upToDate(saved: Saved, states: unknown): Saved {
  const old = (saved.household.people as Holder[] | undefined) ?? [];
  if (states === undefined && !old.some((person) => OLD.some((name) => name in person))) return saved;
  const copy = structuredClone(saved);
  const people = copy.household.people as Holder[];
  for (const person of people) {
    const was = (name: string) => person[PAST + name];
    const home = homeFrom(states, was("state_resident_all_year"), people.length === 1);
    if (home !== undefined) person.home_state ??= home;
    const [allYear, partOfYear] = [was("city_resident_all_year"), was("city_resident_part_of_year")];
    const city = allYear === true ? "AllYear" : partOfYear === true ? "PartOfYear" : allYear === false && partOfYear === false ? "No" : undefined;
    if (city) person[`${PAST}city_residence`] ??= city;
    // A no could mean no home there, or too few days, so that is asked again.
    if (was("city_home_for_184_days") === true) person[`${PAST}has_city_living_quarters`] ??= true;
    for (const name of OLD) delete person[name];
  }
  return copy;
}
