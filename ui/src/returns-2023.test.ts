// @vitest-environment jsdom
import { testReturns } from "./journey";

testReturns([
  "us-ny-2023-couple-childcare-five-children",
  "us-ny-2023-head-of-household-city-childcare-with-interest",
  "us-ny-2023-city-two-jobs",
  "us-ny-2023-upstate-us-bonds-owes",
  "us-ny-2023-couple-city-both-65-one-blind",
  "us-ny-2023-retired-couple-iras-and-pensions",
  "us-ny-2023-couple-homeowners",
  "us-ny-2023-couple-city-student-loans-phase-out",
  "us-ny-2023-city-savings-penalties",
  "us-ny-2023-city-earned-income-credit",
  "us-ny-2023-couple-city-seven-children-low-income",
  "us-ny-2023-head-of-household-city-grown-student",
  "us-ny-2023-couple-one-works-in-connecticut",
]);
testReturns(["us-ma-2023-couple-public-pension-two-insurers", "us-ma-2023-single-tax-table-deductions", "us-ma-2023-couple-children-around-13", "us-ma-2023-single-works-in-maine-bank-interest"], "MA");
