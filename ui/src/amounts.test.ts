import { expect, test } from "vitest";
import { isZero, readAmount, showAmount } from "./amounts";

test("amounts as people type them", () => {
  for (const [typed, amount] of [
    ["60000", "60000"],
    [" $60,000.5 ", "60000.50"],
    ["1,234,567.89", "1234567.89"],
    ["0", "0"],
    ["007", "7"],
    [".5", "0.50"],
    ["12.", "12"],
    ["-3", "-3"],
  ]) {
    expect(readAmount(typed!), typed).toBe(amount);
  }
});

test("anything unclear is not an amount", () => {
  for (const typed of ["", ".", "-", "60,00", "1,2345", "60.000,00", "1.234", "12a", "1e5", "1 000", "1234567890123"]) {
    expect(readAmount(typed), typed).toBeUndefined();
  }
});

test("showing amounts", () => {
  expect(showAmount("0")).toBe("$0");
  expect(showAmount("999")).toBe("$999");
  expect(showAmount("97.00")).toBe("$97");
  expect(showAmount("97.05")).toBe("$97.05");
  expect(showAmount("1234567.50")).toBe("$1,234,567.50");
  expect(showAmount("-1234")).toBe("-$1,234");
  expect([isZero("0"), isZero("0.00"), isZero("0.01"), isZero("10")]).toEqual([true, true, false, false]);
});
