// How far a download has got.
import { useSyncExternalStore } from "react";
import type { Loaded, Watched } from "./engine/progress";

const megabytes = (bytes: number) => (bytes / 1_000_000).toFixed(1);

/** `then` is what happens once everything has arrived. */
export function Progress({ what, then, now: { loaded, total } }: { what: string; then: string; now: Loaded }) {
  const arrived = total !== undefined && loaded >= total;
  return (
    <div className="progress">
      <label>
        {arrived ? then : what}
        {/* Without a value, the browser shows that the size isn't known. */}
        <progress max={total} value={total === undefined ? undefined : loaded} />
      </label>
      {total !== undefined && !arrived && (
        <span>
          {megabytes(loaded)} of {megabytes(total)} MB
        </span>
      )}
    </div>
  );
}

export function Download({ of, ...words }: { of: Watched; what: string; then: string }) {
  return <Progress {...words} now={useSyncExternalStore(of.subscribe, of.get)} />;
}
