// @vitest-environment jsdom
import { testReturns } from "./journey";

testReturns([
  "us-ny-2023-city-two-jobs",
  "us-ny-2023-upstate-us-bonds-owes",
  "us-ny-2023-couple-city-both-65-one-blind",
  "us-ny-2023-retired-couple-iras-and-pensions",
  "us-ny-2023-couple-homeowners",
  "us-ny-2023-couple-city-student-loans-phase-out",
  "us-ny-2023-city-savings-penalties",
  "us-ny-2023-city-earned-income-credit",
]);
testReturns(["us-ma-2023-couple-public-pension-two-insurers", "us-ma-2023-single-tax-table-deductions", "us-ma-2023-couple-children-around-13"], "MA");
