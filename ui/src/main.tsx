import { StrictMode } from "react";
import { createRoot } from "react-dom/client";
import { App } from "./App";
import "./styles.css";

const root = document.getElementById("root");
if (!root) throw new Error("index.html has no root");
const page = createRoot(root);

// Two tabs would overwrite each other's answers, so only one can be open. The browser gives this
// up when the tab closes.
navigator.locks.request("henry-tax", { ifAvailable: true }, async (lock) => {
  if (!lock) {
    page.render(
      <main className="alone">
        <h1>henry-tax is open in another tab</h1>
        <p>Use that tab, or close it and reload this one.</p>
      </main>,
    );
    return;
  }
  page.render(
    <StrictMode>
      <App />
    </StrictMode>,
  );
  await new Promise(() => {});
});
