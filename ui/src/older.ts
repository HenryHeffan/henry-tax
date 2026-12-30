// Brings answers from an earlier version of the app up to date. It used to keep the states that
// someone was a resident of beside the return, and New York asked about each of them again.
import type { Holder, Saved } from "./saved";

const PAST = "new_york_person.";

/** What earlier versions asked. The engine refuses facts it doesn't know. */
const OLD = [
  "state_resident_all_year",
  "city_resident_all_year",
  "city_resident_part_of_year",
  "city_home_for_184_days",
  "lived_or_worked_in_yonkers",
].map((name) => PAST + name);

/**
 * `states` is the old list, if there is one. Only an answer that certainly still means the same is
 * carried over, and anything else is asked again.
 */
export function upToDate(saved: Saved, states: unknown): Saved {
  const old = (saved.household.people as Holder[] | undefined) ?? [];
  if (states === undefined && !old.some((person) => OLD.some((name) => name in person))) return saved;
  // The list was for any part of the year, and for a spouse too, so it can only raise a doubt.
  const elsewhere = Array.isArray(states) && states.some((state) => state !== "NY");
  const copy = structuredClone(saved);
  for (const person of copy.household.people as Holder[]) {
    const was = (name: string) => person[PAST + name];
    if (was("state_resident_all_year") === true && !elsewhere) person.home_state ??= "NY";
    const [allYear, partOfYear] = [was("city_resident_all_year"), was("city_resident_part_of_year")];
    const city = allYear === true && partOfYear === false ? "AllYear" : allYear === false && partOfYear === true ? "PartOfYear" : undefined;
    if (city) person[`${PAST}city_residence`] ??= city;
    // These ask about more now, so only a yes still holds.
    if (was("city_home_for_184_days") === true) person[`${PAST}has_city_living_quarters`] ??= true;
    if (was("lived_or_worked_in_yonkers") === true) person[`${PAST}had_yonkers_ties`] ??= true;
    for (const name of OLD) delete person[name];
  }
  return copy;
}
