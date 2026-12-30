// Which state a ZIP code is in, to save someone from choosing it. The table and its exceptions are
// from IRS Publication 5594 (12-2021), "Standard Postal Service State Abbreviations and ZIP Codes":
// https://www.irs.gov/pub/irs-pdf/p5594.pdf
import type { StateCode } from "./states";

/** The first three digits of each state's ZIP codes. Territories, the military and unused ones aren't here. */
const PREFIXES: Readonly<Record<StateCode, string>> = {
  AL: "350-352 354-369",
  AK: "995-999",
  AZ: "850-853 855-857 859-860 863-865",
  AR: "716-729",
  CA: "900-908 910-928 930-961",
  CO: "800-816",
  CT: "060-069",
  DE: "197-199",
  DC: "200 202-205 569",
  FL: "320-339 341-342 344 346-347 349",
  GA: "300-319 398-399",
  HI: "967-968",
  ID: "832-838",
  IL: "600-620 622-629",
  IN: "460-479",
  IA: "500-516 520-528",
  KS: "660-662 664-679",
  KY: "400-418 420-427",
  LA: "700-701 703-708 710-714",
  ME: "039-049",
  MD: "206-212 214-219",
  MA: "010-027 055",
  MI: "480-499",
  MN: "550-551 553-567",
  MS: "386-397",
  MO: "630-631 633-641 644-658",
  MT: "590-599",
  NE: "680-681 683-693",
  NV: "889-891 893-895 897-898",
  NH: "030-038",
  NJ: "070-089",
  NM: "870-871 873-884",
  NY: "005 100-149",
  NC: "270-289",
  ND: "580-588",
  OH: "430-459",
  OK: "730-731 734-741 743-749",
  OR: "970-979",
  PA: "150-196",
  RI: "028-029",
  SC: "290-299",
  SD: "570-577",
  TN: "370-385",
  TX: "733 750-770 772-799 885",
  UT: "840-847",
  VT: "050-054 056-059",
  VA: "201 220-246",
  WA: "980-986 988-994",
  WV: "247-268",
  WI: "530-532 534-535 537-549",
  WY: "820-831",
};

/** Whole ZIP codes that aren't in the state that the rest of their prefix is in. */
const EXCEPTIONS: Readonly<Record<string, StateCode | undefined>> = {
  // Fishers Island, which gets its mail through Connecticut.
  "06390": "NY",
  "20588": "MD",
  "20598": "VA",
  "73960": "TX",
  "83414": "WY",
  // American Samoa.
  "96799": undefined,
};

export const PREFIX_RANGES = Object.entries(PREFIXES).flatMap(([state, ranges]) =>
  ranges.split(" ").map((range) => {
    const [from, to = from] = range.split("-");
    return { state: state as StateCode, from: from!, to: to! };
  }),
);

/** The state of a ZIP code, if it has one. A few towns get their mail from the next state, so this is only a suggestion. */
export function stateOfZip(zip: unknown): StateCode | undefined {
  if (typeof zip !== "string" || !/^\d{5}(-\d{4})?$/.test(zip)) return undefined;
  const whole = zip.slice(0, 5);
  if (Object.hasOwn(EXCEPTIONS, whole)) return EXCEPTIONS[whole];
  const prefix = zip.slice(0, 3);
  return PREFIX_RANGES.find(({ from, to }) => from <= prefix && prefix <= to)?.state;
}
