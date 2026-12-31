// Brings answers from an earlier version of the app up to date. It used to keep the states that
// someone was a resident of beside the return, and New York asked about each of them again. It also had
// one question about tips, overtime and car loans, which are now three, and one about foreign accounts and
// trusts, which are now two.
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

const THREE_IN_ONE = "has_tips_overtime_or_car_loan";

/**
 * A no still holds for tips and overtime. The question about loans now names trucks and motorcycles too,
 * so it is asked again. So is everything after a yes, which doesn't say what it was for.
 */
function inThree(saved: Saved): Saved {
  const old = (saved.household.returns as Holder[] | undefined) ?? [];
  if (!old.some((about) => THREE_IN_ONE in about)) return saved;
  const copy = structuredClone(saved);
  for (const about of copy.household.returns as Holder[]) {
    if (about[THREE_IN_ONE] === false) for (const name of ["had_tips", "had_overtime"]) about[name] ??= false;
    delete about[THREE_IN_ONE];
  }
  return copy;
}

const ACCOUNT_OR_TRUST = "has_foreign_accounts";

/** A yes doesn't say which it was for, and the question about accounts now names more kinds. So both are asked. */
function inTwo(saved: Saved): Saved {
  const old = (saved.household.returns as Holder[] | undefined) ?? [];
  if (!old.some((about) => ACCOUNT_OR_TRUST in about)) return saved;
  const copy = structuredClone(saved);
  for (const about of copy.household.returns as Holder[]) delete about[ACCOUNT_OR_TRUST];
  return copy;
}

/**
 * `states` is the old list, if there is one. Only an answer that certainly still means the same is
 * carried over, and anything else is asked again.
 */
export function upToDate(before: Saved, states: unknown): Saved {
  const saved = inTwo(inThree(before));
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
