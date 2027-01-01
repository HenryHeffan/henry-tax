# Contributing to henry-tax

You can help without writing code, and you don't have to be a tax expert. You do need to read the official instructions for what you change.

- [Good ways to help](#good-ways-to-help)
- [Report a problem](#report-a-problem)
- [Set up](#set-up)
- [Make a change](#make-a-change)
- [Add something](#add-something): a question, a rule, a test case, a form, a state or a year
- [Before you ask for review](#before-you-ask-for-review)

## Four rules that matter most

1. **Never guess what the law means.** Use official law, forms, instructions and publications for the right year, and cite the section. Blogs, memory and other tax programs aren't sources. If a source is unclear, [open a tax question](https://github.com/HenryHeffan/henry-tax/issues/new/choose) and mark that case as unsupported.
2. **Never use real tax data.** Every name, number and document in the repository is invented.
3. **Never change an expected answer to make a test pass.** Go back to the source, and say which one is wrong.
4. **Don't copy code from other tax programs.** Several have licenses that conflict with ours.

## Good ways to help

- **Add a state.** Only Massachusetts and New York work so far. [A state](#a-state) has the steps.
- **Work out test cases without looking at the code.** Use only the official forms and instructions, and the cases already in `cases/` for the format. Your answers then check the rules instead of repeating their mistakes. [A test case](#a-test-case) has the steps.
- **Try the app on your own returns from earlier years.** Compare the result with what you filed. If they differ, find out which one the official instructions support. If the app is wrong, add a test case that shows the problem.

**Never commit your own return, or a saved file from the app.** Make up a household that has the same problem: change every name, date and amount, and leave out whatever doesn't matter. Then check that the app still gets it wrong, and work out the right answers from the instructions.

## Report a problem

[Open an issue](https://github.com/HenryHeffan/henry-tax/issues/new/choose) and describe it with an invented household. If a result is wrong, say which line of which official form or instructions shows it. This helps even if you never write any code.

## Set up

Use the dev container. It has every tool, and limits which websites programs can reach. In VS Code with Docker running, open the folder and choose **Reopen in Container**.

| Command | Does |
| --- | --- |
| `npm --prefix ui ci` | Installs the web app's packages. Run it once |
| `npm --prefix ui run dev` | Runs the web app |
| `cargo xtask engine` | Rebuilds the engine for the web app, after a change to Rust, `params/` or `forms-src/` |
| `cargo nextest run ma::` | Runs the tests for one namespace, here `ma` |
| `cargo run -p henry-tax-cli -- cases` | Runs the test cases |
| `cargo run -p henry-tax-cli -- lint` | Checks that every rule has a source, a question and tests |
| `cargo xtask check` | Runs everything that GitHub requires |

**If a build slows your computer down**, run it with less at once:

```sh
CARGO_BUILD_JOBS=1 NEXTEST_TEST_THREADS=1 nice -n 19 cargo xtask check
```

**If a site is blocked** in the container, say in your issue which one you need and why. Don't work around it.

## Make a change

1. Find or open an issue, and comment that you're taking it.
2. Fork the repository and make a branch.
3. Open a draft pull request early, so that nobody does the same work.
4. Keep it to one idea, small enough to compare with the instructions in one sitting.

**Someone else must check tax rules.** The person or agent who writes a rule doesn't write its test cases or review it. If you use AI agents, use separate sessions that share no notes.

**Some changes need a maintainer:** the engine, shared facts, dependencies and workflows. Open an "Engine or shared fact change" issue first.

## Add something

The best guide is usually a similar example that already works.

### A question

1. Add the fact in `src/facts/`. Keep the question short, and put what helps to answer it in the second part:

   ```rust
   /// Whether anyone bought something without paying sales tax.
   #[ask("Did you buy anything without paying sales tax?", "It could be online or in another state.")]
   owes_use_tax: bool,
   ```

2. Put it on a screen in `ui/src/screens.ts`.
3. If it is about one person, add the wording for a spouse in `ui/src/spouse.ts`.
4. Run `cargo xtask engine`.

Only ask what can change someone's result or goes on their form.

### A rule

A rule is a small function that works out one fact:

```rust
#[rule(
    fact = MedicalFloor,
    scope = Return,
    years = 2023..,
    cite = "Schedule A (Form 1040), line 3",
)]
fn medical_floor(rate: Param<MedicalFloorRate>, agi: In<Agi>) -> Eval<Money> {
    let (rate, agi) = read_all!(rate, agi)?;
    Ok((agi * rate).round(RoundTo::Dollar, Rounding::HalfUp))
}
```

1. Name the fact for what it is, not for a form line: `us.agi`, not `us.form1040_line11`. Declare it in the namespace's `mod.rs`.
2. Put rates and limits in `params/<government>/<year>.json`, each with its source.
3. Write the rule, and add it to the `RULES` list at the end of its file.
4. Test one dollar below, at and above each limit, each filing status that matters, and a missing answer.
5. If the law changed, end the old rule's years and add a new version beside it. Don't check the year inside a rule.

If part of the law isn't handled yet, declare it with `unsupported!` in the namespace's `gaps.rs`, with a rule that detects it. The app then stops and says why, which is always better than a wrong number.

### A test case

A case is an invented household and its answers. **This is a good first contribution, because you don't need to read any code.** In fact, you shouldn't read the rules first.

1. Copy a similar file in `cases/`, and name it after its `id`.
2. Work out each answer from the official instructions, and show how in `working`.
3. If the rules don't handle it yet, add `"pending": true`.

"Test case format" in [`docs/spec.md`](docs/spec.md) explains every field.

### A form

1. Put the official PDF in `forms-src/<government>/<year>/`, and record its address and SHA-256 hash in `forms-src/sources.json`.
2. Write a `.map.json` file beside it that says which fact goes in which field.
3. Register it in `src/forms/mod.rs`.
4. Fill it in with an invented household, then look at every page.

A map only places values. If the form needs a calculation, write a rule.

### A state

This is a large job, best split over several pull requests. Open an issue first. Massachusetts is the example to follow:

1. **Facts:** `src/facts/ma.rs` has the questions that only this state asks.
2. **Numbers:** `params/ma/`, for every year we cover.
3. **Test cases:** worked out by someone who isn't writing the rules.
4. **Rules:** `src/ma/`. They can read federal facts, but never another state's.
5. **Registration:** `src/rulebook/mod.rs`, and `xtask/src/boundaries.rs` for a new namespace.
6. **Forms and mailing steps:** `forms-src/ma/`, `src/forms/mod.rs` and `src/forms/filing.rs`.
7. **Screens:** `ui/src/screens.ts` and `ui/src/states.ts`.

Start with full-year residents who have only a W-2, and declare the rest unsupported. Georgia has an empty namespace in `src/ga/`, ready for someone to start.

### A tax year

Wait for the final forms, because drafts change. "New tax year" in [`docs/spec.md`](docs/spec.md) has the steps. Every rule, number and form must be compared with that year's official documents, even those that look the same.

## Before you ask for review

- [ ] `cargo xtask check` passes. Never say that a check passed unless you ran it.
- [ ] Every rule and number has a source.
- [ ] It works for every year we cover, or you say which years don't apply.
- [ ] Every new fact has a question, and every unsupported case has something that detects it.
- [ ] You tried the change in the web app, if it can be seen there.

In the pull request, say which sources you used, what you're unsure about, and whether an AI agent did the work.

By contributing, you agree that your work is under the [Apache 2.0 license](LICENSE).
