// @vitest-environment jsdom
// Sales of investments, entered through the real screens and compared with the cases that someone worked out by hand.
import { screen, waitFor, within } from "@testing-library/react";
import { expect, test } from "vitest";
import { showAmount } from "./amounts";
import { card, fillIn, go, open, put, question, read } from "./journey";

const FEDERAL = [
  "us-2023-single-stock-long-gain-short-loss-dividends",
  "us-2024-single-stock-loss-over-3000-dividends",
  "us-2024-single-stock-only-loss-carryover",
  "us-2025-single-stock-short-gain-long-loss",
];

for (const id of FEDERAL) {
  test(`${id}, entered on the screens`, { timeout: 60_000 }, async () => {
    const wanted = read(id);
    const user = await open(wanted.year);
    await fillIn(user, wanted, null);
    const value = (fact: string) => String(wanted.expect.find((expected) => expected.fact === fact)?.value);
    const [refund, owed] = [value("us.refund"), value("us.amount_owed")];
    const line = refund === "0" ? `You owe ${showAmount(owed)}` : `Refund ${showAmount(refund)}`;
    await waitFor(() => expect(card("Federal")).toBe(`Federal${line}`));
    // Only a loss that is bigger than one year allows leaves some for the next.
    await go(user, "Review");
    expect(document.querySelector('[data-loss="left"]') !== null).toBe(Number(value("us.overall_gain")) < -3000);
  });
}

test("questions about sales and old losses are only for people who have them", async () => {
  const user = await open(2025);
  const nav = () => within(screen.getByRole("navigation"));
  const fund = () => document.querySelector('[data-fact="facts.had_opportunity_fund"]');
  expect(nav().queryByRole("button", { name: "Your 1099-Bs" })).toBeNull();
  expect(nav().queryByRole("button", { name: "Losses from earlier years" })).toBeNull();
  await go(user, "Questions everyone must answer");
  expect(fund()).toBeNull();
  await go(user, "What else applies");
  await put(user, question("facts.has_capital_loss_carryover", "return/r1"), true);
  await go(user, "Losses from earlier years");
  await waitFor(() => question("facts.short_loss_carryover", "return/r1"));
  await go(user, "Questions everyone must answer");
  await waitFor(() => expect(fund()).toBeTruthy());
});
