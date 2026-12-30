# henry-tax

henry-tax prepares US federal and state income tax returns entirely in your browser, and fills in the official PDFs to print, sign and mail. There is no server and no account, and your answers never leave your device.

**[Try it](https://henryheffan.github.io/henry-tax/)**

> [!WARNING]
> **This is an unfinished experiment, built mostly by AI agents.** Try it with made-up numbers. Don't file anything based on it.

## What it covers

| | |
| --- | --- |
| Tax years | 2023, 2024 and 2025. 2026 has to wait for its final forms |
| Returns | Federal, New York (with New York City) and Massachusetts |
| Who | Single people and couples filing jointly, who lived in one state all year |
| Filing | By mail. It can't file electronically |

If your situation isn't covered, it says why and doesn't give a final result. It never guesses, and never treats a missing answer as zero.

## How it works

- **Tax law is a graph of small rules.** Each rule works out one fact, such as `us.agi`, and names its inputs, its years and the official source it comes from.
- **The rules are a Rust library.** The web app runs it as WebAssembly, and the same library works in scripts.
- **Screens, forms and tax rules are separate.** Forms only place values that the rules worked out.
- **Expected answers come from outside the code.** The test cases in `cases/` are worked out by hand from the official instructions.

## Run it

The easiest way is the dev container, which has every tool installed. Open this folder in VS Code with Docker running, and choose **Reopen in Container**. Then:

```sh
npm --prefix ui ci
npm --prefix ui run dev
```

Open the address that it prints. The first build takes a few minutes.

To run every check that GitHub requires:

```sh
cargo xtask check
```

## Find your way around

| Folder | Holds |
| --- | --- |
| `src/facts/` | What people tell us, and the questions that ask for it |
| `src/us/`, `src/ny/`, `src/ma/` | Tax rules for each government |
| `src/engine/` | What builds the graph of rules and runs it |
| `src/forms/` | Fills in PDFs |
| `params/` | Rates and limits for each year, each with its source |
| `forms-src/` | Official PDFs, which fact goes in which field, and how to mail each return |
| `cases/` | Invented households with answers worked out by hand |
| `ui/` | The web app |
| `crates/`, `xtask/` | The command line, the WebAssembly build and the checks |
| `docs/spec.md` | The full design |

## Help out

[CONTRIBUTING.md](CONTRIBUTING.md) explains how to report a problem and how to add a rule, a form, a state or a year. AI agents must also follow [AGENTS.md](AGENTS.md).

**Issues and pull requests are public.** Never post a real return, name, address or Social Security number.

## License

[Apache 2.0](LICENSE)
