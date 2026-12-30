// The first thing people see. It shows at once, while the tax engine is still loading.
export function Welcome({ ready, onStart }: { ready: boolean; onStart: () => void }) {
  return (
    <main className="alone welcome">
      <p className="name">henry-tax</p>
      <h1>Work out your US taxes on your own device</h1>
      <p className="warning">
        <strong>This is an unfinished experiment.</strong> Try it with made-up numbers. Don’t file anything based on it.
      </p>
      <h2>How it works</h2>
      <ol>
        <li>Say which forms you got, such as a W-2, and copy the boxes from each one.</li>
        <li>Answer a few questions. You’re only asked what could change your result.</li>
        <li>See your refund or what you owe, and the official source of each amount.</li>
      </ol>
      <p>If something about your taxes is more than we can handle, we stop and say why.</p>
      <p>Everything stays in this browser. Nothing you type is ever sent anywhere.</p>
      <button type="button" disabled={!ready} onClick={onStart}>
        {ready ? "Start" : "Getting ready…"}
      </button>
      <Progress done={ready} />
    </main>
  );
}

export function Progress({ done }: { done: boolean }) {
  return (
    <div className={done ? "progress done" : "progress"} role="status">
      <span className="hidden">{done ? "Ready" : "Loading the tax engine"}</span>
    </div>
  );
}
