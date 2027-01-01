// @vitest-environment jsdom
import { testReturns } from "./journey";

testReturns([
  "us-ny-2024-city-savers-credit-with-ira-deduction",
  "us-ny-2024-head-of-household-city-childcare-refunded",
  "us-ny-2024-single-graduate-school-income-in-range",
  "us-ny-2024-upstate-us-bonds",
  "us-ny-2024-couple-index-funds",
  "us-ny-2024-early-withdrawal",
  "us-ny-2024-city-unemployment-and-student-loan",
  "us-ny-2024-retired-four-withheld-1099rs",
  "us-ny-2024-head-of-household-city-all-credits",
  "us-ny-2024-head-of-household-grown-child-24",
  "us-ny-2024-couple-payroll-tax-sets-child-credit",
  "us-ny-2024-head-of-household-low-income-works-in-new-jersey",
]);
testReturns(["us-ma-2024-couple-public-pension-two-insurers", "us-ma-2024-single-tax-table-deductions", "us-ma-2024-hsa-55-at-the-limit", "us-ma-2024-single-claimed-student-loan-interest", "us-ma-2024-couple-limited-income-credit-three-children", "us-ma-2024-couple-works-in-new-hampshire-and-maine"], "MA");
