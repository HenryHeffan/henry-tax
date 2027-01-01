// @vitest-environment jsdom
// Businesses, entered through the real screens and compared with the cases that someone worked out by hand.
import { screen, waitFor, within } from "@testing-library/react";
import { expect, test } from "vitest";
import { showAmount } from "./amounts";
import { card, fillIn, go, open, put, question, read, testReturns } from "./journey";

testReturns(["us-ny-2025-city-self-employed-under-50000"]);
testReturns(["us-ma-2024-couple-one-self-employed", "us-ma-2023-single-job-and-self-employed", "us-ma-2025-single-self-employed-home-office"], "MA");

for (const id of ["us-2023-single-self-employed-standard-mileage", "us-2025-couple-self-employed-two-businesses"]) {
  test(`${id}, entered on the screens`, { timeout: 60_000 }, async () => {
    const wanted = read(id);
    const user = await open(wanted.year);
    await fillIn(user, wanted, null);
    const value = (fact: string) => String(wanted.expect.find((expected) => expected.fact === fact)?.value);
    const [refund, owed] = [value("us.refund"), value("us.amount_owed")];
    const line = refund === "0" ? `You owe ${showAmount(owed)}` : `Refund ${showAmount(refund)}`;
    await waitFor(() => expect(card("Federal")).toBe(`Federal${line}`));
  });
}

test("questions about a business are only for people who have one, and follow from the answers", async () => {
  const user = await open(2025);
  const nav = () => within(screen.getByRole("navigation"));
  const asked = (name: string) => document.querySelector(`[data-fact="facts.businesses.${name}"]`);
  expect(nav().queryByRole("button", { name: "Your own work" })).toBeNull();
  await go(user, "What else applies");
  await put(user, question("facts.has_self_employment", "return/r1"), true);
  await go(user, "Your own work");
  await user.click(screen.getByRole("button", { name: "Add a business" }));
  await waitFor(() => expect(asked("receipts")).toBeTruthy());
  for (const name of ["business_miles", "car_first_used", "sends_1099s", "costs.what", "office_square_feet"]) expect(asked(name)).toBeNull();

  await put(user, question("facts.businesses.has_car_costs", "businesses/b1"), true);
  await waitFor(() => expect(asked("business_miles")).toBeTruthy());
  expect(asked("mileage_records_are_written")).toBeNull();

  await put(user, question("facts.businesses.uses_home_office", "businesses/b1"), true);
  for (const name of ["has_unusual_home_office", "office_square_feet", "home_square_feet"]) await waitFor(() => expect(asked(name)).toBeTruthy());

  await user.click(screen.getByRole("button", { name: "Add a cost" }));
  await put(user, asked("costs.kind") as HTMLElement, "SomethingElse");
  await waitFor(() => expect(asked("costs.what")).toBeTruthy());

  // We can't handle an unusual business, so nothing more is asked about it.
  await put(user, question("facts.businesses.is_unusual", "businesses/b1"), true);
  await waitFor(() => expect(asked("receipts")).toBeNull());
  expect(screen.queryByRole("button", { name: "Add a cost" })).toBeNull();
});
