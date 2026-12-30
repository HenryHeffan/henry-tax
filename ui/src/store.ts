// Keeps returns in this browser, one for each year. Nothing here leaves the device.
import type { Saved } from "./saved";

export type Place = { year: number; screen: string };
const NAME = "henry-tax";

function done<Result>(request: IDBRequest<Result>): Promise<Result> {
  return new Promise((resolve, reject) => {
    request.onsuccess = () => resolve(request.result);
    request.onerror = () => reject(request.error);
  });
}

async function use<Result>(mode: IDBTransactionMode, run: (kept: IDBObjectStore) => IDBRequest<Result>) {
  const opening = indexedDB.open(NAME, 1);
  opening.onupgradeneeded = () => opening.result.createObjectStore("kept");
  const database = await done(opening);
  try {
    const transaction = database.transaction("kept", mode);
    const finished = new Promise<void>((resolve, reject) => {
      transaction.oncomplete = () => resolve();
      transaction.onabort = () => reject(transaction.error);
    });
    const result = await done(run(transaction.objectStore("kept")));
    await finished;
    return result;
  } finally {
    database.close();
  }
}

export const store = {
  saved: (year: number): Promise<Saved | undefined> => use("readonly", (kept) => kept.get(year)),
  save: (saved: Saved) => use("readwrite", (kept) => kept.put(saved, saved.year)),
  place: (): Promise<Place | undefined> => use("readonly", (kept) => kept.get("place")),
  setPlace: (place: Place) => use("readwrite", (kept) => kept.put(place, "place")),
  deleteEverything: () => use("readwrite", (kept) => kept.clear()),
};
