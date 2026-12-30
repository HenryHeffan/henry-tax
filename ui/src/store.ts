// Keeps returns in this browser, one for each year. Nothing here leaves the device.
import { upToDate } from "./older";
import type { Saved } from "./saved";

export type Place = { year: number; screen: string };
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
  saved: async (year: number): Promise<Saved | undefined> => {
    const saved: Saved | undefined = await use("readonly", (kept) => kept.get(year));
    if (!saved) return undefined;
    const beside = `states ${year}`;
    const newer = upToDate(saved, await use<unknown>("readonly", (kept) => kept.get(beside)));
    if (newer === saved) return saved;
    // The answers go first. If the page closes in between, doing this twice changes nothing.
    await use("readwrite", (kept) => kept.put(newer, year));
    await use("readwrite", (kept) => kept.delete(beside));
    return newer;
  },
  save: (saved: Saved) => use("readwrite", (kept) => kept.put(saved, saved.year)),
  place: (): Promise<Place | undefined> => use("readonly", (kept) => kept.get("place")),
  setPlace: (place: Place) => use("readwrite", (kept) => kept.put(place, "place")),
  deleteEverything: () => use("readwrite", (kept) => kept.clear()),
};
