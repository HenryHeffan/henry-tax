// Calls to a web worker, each with its own answer.
export type Request<Call> = { id: number; call: Call };
export type Reply<Answer> = { id: number; answer: Answer } | { id: number; error: string };

export function connect<Call, Answer>(worker: Worker): (call: Call) => Promise<Answer> {
  const waiting = new Map<number, { resolve: (answer: Answer) => void; reject: (error: Error) => void }>();
  let last = 0;
  worker.onmessage = ({ data }: MessageEvent<Reply<Answer>>) => {
    const call = waiting.get(data.id);
    waiting.delete(data.id);
    if ("error" in data) call?.reject(new Error(data.error));
    else call?.resolve(data.answer);
  };
  worker.onerror = () => {
    for (const { reject } of waiting.values()) reject(new Error("the tax engine couldn't start"));
    waiting.clear();
  };
  return (call) => {
    const id = ++last;
    return new Promise((resolve, reject) => {
      waiting.set(id, { resolve, reject });
      worker.postMessage({ id, call } satisfies Request<Call>);
    });
  };
}

/** The other side: answers every call that a page makes. */
export function answer<Call, Answer>(run: (call: Call) => Promise<Answer>) {
  self.onmessage = async ({ data: { id, call } }: MessageEvent<Request<Call>>) => {
    let reply: Reply<Answer>;
    try {
      reply = { id, answer: await run(call) };
    } catch (error) {
      reply = { id, error: error instanceof Error ? error.message : String(error) };
    }
    self.postMessage(reply);
  };
}
