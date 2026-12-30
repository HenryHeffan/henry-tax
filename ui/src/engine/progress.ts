// How much of something large has been downloaded.
/** In bytes. `total` is missing when nobody can say how large it is. */
export type Loaded = { loaded: number; total?: number };

/** The same response, which reports each part as it arrives. */
export function counted(response: Response, total: number | undefined, report: (now: Loaded) => void): Response {
  if (!response.ok || !response.body) throw new Error("part of the app couldn't be downloaded");
  let loaded = 0;
  report({ loaded, total });
  const count = new TransformStream<Uint8Array<ArrayBuffer>, Uint8Array<ArrayBuffer>>({
    transform(part, next) {
      loaded += part.length;
      report({ loaded, total });
      next.enqueue(part);
    },
  });
  const type = response.headers.get("content-type") ?? "";
  return new Response(response.body.pipeThrough(count), { headers: { "content-type": type } });
}

/** Remembers the latest report, for whoever wants to show it. */
export function watched() {
  let now: Loaded = { loaded: 0 };
  const watchers = new Set<() => void>();
  return {
    get: () => now,
    set: (next: Loaded) => {
      now = next;
      for (const tell of watchers) tell();
    },
    subscribe: (tell: () => void) => {
      watchers.add(tell);
      return () => void watchers.delete(tell);
    },
  };
}
export type Watched = ReturnType<typeof watched>;

/** The tax engine, and the larger one that fills in forms. */
export const engineDownload = watched();
export const formsDownload = watched();
