// Keeps returns in this browser, one for each year. Nothing here leaves the device.
import type { Saved } from "./saved";

export type Place = { year: number; screen: string };
/** Whether each state's return is wanted. A state that isn't here hasn't been asked about. */
export type States = { [state: string]: boolean };
const NAME = "henry-tax";

function done<Result>(request: IDBRequest<Result>): Promise<Result> {
  return new Promise((resolve, reject) => {
    request.onsuccess = () => resolve(request.result);
    request.onerror = () => reject(request.error);
  });
}

function open(): Promise<IDBDatabase> {
  const opening = indexedDB.open(NAME, 1);
  opening.onupgradeneeded = () => opening.result.createObjectStore("kept");
  return done(opening);
}

// Opened once and kept. Opening it for each save would leave a moment in which refreshing the
// page loses the last answer.
let opened: Promise<IDBDatabase> | undefined;
let database: IDBDatabase | undefined;

async function use<Result>(mode: IDBTransactionMode, run: (kept: IDBObjectStore) => IDBRequest<Result>) {
  // Waits only the first time, so that later saves start before this function returns.
  database ??= await (opened ??= open());
  const transaction = database.transaction("kept", mode);
  const finished = new Promise<void>((resolve, reject) => {
    transaction.oncomplete = () => resolve();
    transaction.onabort = () => reject(transaction.error);
  });
  const request = run(transaction.objectStore("kept"));
  // Without this the browser waits to see whether more is coming.
  transaction.commit();
  await finished;
  return request.result;
}

export const store = {
  saved: (year: number): Promise<Saved | undefined> => use("readonly", (kept) => kept.get(year)),
  save: (saved: Saved) => use("readwrite", (kept) => kept.put(saved, saved.year)),
  place: (): Promise<Place | undefined> => use("readonly", (kept) => kept.get("place")),
  setPlace: (place: Place) => use("readwrite", (kept) => kept.put(place, "place")),
  states: (year: number): Promise<States | undefined> => use("readonly", (kept) => kept.get(`states ${year}`)),
  setStates: (year: number, states: States) => use("readwrite", (kept) => kept.put(states, `states ${year}`)),
  deleteEverything: () => use("readwrite", (kept) => kept.clear()),
};
