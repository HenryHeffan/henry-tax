// @vitest-environment jsdom
import { testReturns } from "./journey";

testReturns([
  "us-ny-2025-city-single-claimed-student",
  "us-ny-2025-city-single-job-in-new-jersey",
  "us-ny-2025-single-taxed-by-three-states",
  "us-ny-2025-single-parent-city-childcare-and-tax-elimination",
  "us-ny-2025-couple-childcare-benefits-three-children",
  "us-ny-2025-city-two-jobs",
  "us-ny-2025-couple-city-stock-loss-carryovers",
  "us-ny-2025-earned-income-credit-without-valid-ssn",
  "us-ny-2025-city-agi-157650",
  "us-ny-2025-couple-one-without-work-ssn",
  "us-ny-2025-retired-couple-dividends",
  "us-ny-2025-city-all-direct-payments",
  "us-ny-2025-benefits-penalty-and-student-loan",
  "us-ny-2025-couple-city-three-w2s",
  "us-ny-2025-couple-city-children-around-4-and-17",
  "us-ny-2025-couple-city-tax-partly-eliminated",
  "us-ny-2025-head-of-household-city-seven-children",
  "us-ny-2025-couple-overtime-without-work-ssn",
  "us-ny-2025-ira-and-student-loan-both-reduced",
  "us-ny-2025-couple-hsa-family-plan-shared-limit",
]);
testReturns(["us-ma-2025-couple-public-pension-two-insurers", "us-ma-2025-single-tax-table-deductions", "us-ma-2025-couple-grown-disabled-child", "us-ma-2025-tax-withheld-from-investments", "us-ma-2025-single-tips-overtime-car-loan", "us-ma-2025-head-of-household-parent-turns-65", "us-ma-2025-single-works-in-rhode-island", "us-ma-2025-single-taxed-by-three-states"], "MA");
