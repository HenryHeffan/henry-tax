import { expect, test } from "vitest";
import { counted, type Loaded } from "./progress";

test("every part is counted, and nothing about the download changes", async () => {
  const parts = [new Uint8Array(3).fill(1), new Uint8Array(5).fill(2)];
  const body = new ReadableStream<Uint8Array<ArrayBuffer>>({
    start(stream) {
      for (const part of parts) stream.enqueue(part);
      stream.close();
    },
  });
  const seen: Loaded[] = [];
  const headers = { "content-type": "application/wasm" };
  const whole = counted(new Response(body, { headers }), 8, (now) => seen.push(now));
  expect(whole.headers.get("content-type")).toBe("application/wasm");
  expect([...new Uint8Array(await whole.arrayBuffer())]).toEqual([1, 1, 1, 2, 2, 2, 2, 2]);
  expect(seen).toEqual([0, 3, 8].map((loaded) => ({ loaded, total: 8 })));
});

test("a failed download is an error", () => {
  expect(() => counted(new Response("", { status: 404 }), 8, () => {})).toThrow("couldn't be downloaded");
});
