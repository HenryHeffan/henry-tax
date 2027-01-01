// What only a real browser can show: WebAssembly in a worker, saving, privacy and accessibility.
// Whole returns are tested in src/journey.test.tsx.
import { readFileSync } from "node:fs";
import AxeBuilder from "@axe-core/playwright";
import { expect, type Page, test } from "@playwright/test";

const go = (page: Page, title: string) =>
  page.getByRole("navigation").getByRole("button", { name: title, exact: true }).click();

const choose = (page: Page, fact: string, value: string) =>
  page.locator(`[data-fact="${fact}"] input[value="${value}"]`).check();

async function begin(page: Page) {
  await page.getByRole("radio", { name: "2025" }).check();
  await page.getByRole("button", { name: "Start" }).click();
}

/** Past the first page, where the engine has finished loading. */
async function start(page: Page) {
  await page.goto("/");
  await begin(page);
  await expect(page.getByText(/answers still needed/).first()).toBeVisible();
}

async function addW2(page: Page) {
  await go(page, "Your forms");
  await page.getByLabel(/^W-2/).check();
  await go(page, "Your W-2s");
}

/** Checks accessibility once the result has stopped fading, which it does while it is worked out again. */
async function audit(page: Page) {
  const summary = page.locator(".summary");
  if ((await summary.count()) > 0) {
    await expect(summary).toHaveAttribute("aria-busy", "false");
    await expect(summary).toHaveCSS("opacity", "1");
  }
  return new AxeBuilder({ page }).analyze();
}

test("answers reach the engine, stay on the device and survive a refresh", async ({ page, context, baseURL }) => {
  const requests: string[] = [];
  page.on("request", (request) => requests.push(request.url()));
  const mistakes: string[] = [];
  page.on("pageerror", (error) => mistakes.push(error.message));
  page.on("console", (message) => message.type() === "error" && mistakes.push(message.text()));

  await start(page);

  // Everything after this happens with the network off.
  await context.setOffline(true);
  const loaded = requests.length;
  await choose(page, "facts.filing_status", "married_separate");
  await expect(page.getByText("So far we handle single filers, couples who file jointly, and heads of household").first()).toBeVisible();
  await choose(page, "facts.filing_status", "single");
  await expect(page.getByText("So far we handle single filers, couples who file jointly, and heads of household")).toHaveCount(0);
  await addW2(page);
  await page.getByLabel(/^Box 1: /).fill("60,000");
  await go(page, "Review");
  await expect(page.getByRole("heading", { name: "Still needed" })).toBeVisible();
  expect(requests.slice(loaded)).toEqual([]);

  await context.setOffline(false);
  await go(page, "Your W-2s");
  await page.reload();
  await expect(page.getByRole("heading", { level: 1, name: "Your W-2s" })).toBeVisible();
  await expect(page.getByLabel(/^Box 1: /)).toHaveValue("60000");
  expect(requests.every((url) => url.startsWith(baseURL!))).toBe(true);
  expect(requests.some((url) => url.includes("60000"))).toBe(false);
  expect(mistakes).toEqual([]);
});

test("downloads show how far they have got", async ({ page }) => {
  // Holds each engine back until the page has been seen without it.
  const held: (() => void)[] = [];
  await page.context().route(/\.wasm$/, async (route) => {
    await new Promise<void>((resolve) => held.push(resolve));
    await route.continue();
  });
  await page.goto("/");
  await expect(page.getByRole("progressbar", { name: "Downloading the tax engine" })).toBeVisible();
  await expect(page.getByRole("button", { name: "Getting ready" })).toBeDisabled();
  await expect.poll(() => held.length).toBe(1);
  held[0]!();
  await begin(page);
  await expect(page.getByRole("progressbar")).toHaveCount(0);

  await go(page, "Official forms");
  await expect(page.getByRole("progressbar", { name: "Downloading what fills in the forms" })).toBeVisible();
  await expect.poll(() => held.length).toBe(2);
  held[1]!();
  await expect(page.getByRole("button", { name: "Download a draft of your Federal return" })).toBeVisible();
  await expect(page.getByRole("progressbar")).toHaveCount(0);
});

test("refreshing straight after an answer keeps it", async ({ page }) => {
  await start(page);
  await choose(page, "facts.has_dependents", "true");
  for (const value of ["false", "true", "false", "true", "false"]) {
    await choose(page, "facts.has_dependents", value);
    await page.reload();
    await expect(page.locator(`[data-fact="facts.has_dependents"] input[value="${value}"]`)).toBeChecked();
  }
});

test("the page can't connect to anyone else", async ({ page }) => {
  await page.goto("/");
  const sent = await page.evaluate(() => fetch("https://example.com/").then(() => "sent", () => "refused"));
  expect(sent).toBe("refused");
  const blocked = page.locator('meta[http-equiv="Content-Security-Policy"]');
  await expect(blocked).toHaveAttribute("content", /connect-src 'self'/);
});

async function checkAccessible(page: Page, what: string) {
  const { violations } = await audit(page);
  expect(violations.map(({ id, nodes }) => [id, nodes[0]?.html]), what).toEqual([]);
  const overflow = await page.evaluate(() => document.documentElement.scrollWidth - window.innerWidth);
  expect(overflow, what).toBeLessThanOrEqual(0);
}

test("the first page is accessible", async ({ page }) => {
  await page.goto("/");
  await expect(page.getByRole("button", { name: "Start" })).toBeDisabled();
  await page.getByRole("radio", { name: "2024" }).check();
  await expect(page.getByRole("button", { name: "Start" })).toBeEnabled();
  await checkAccessible(page, "the first page");
});

for (const [name, width] of [["wide", 1280], ["narrow", 390]] as const) {
  test(`every screen is accessible on a ${name} page`, async ({ page }) => {
    await start(page);
    await choose(page, "facts.filing_status", "married_joint");
    const homes = page.locator('[data-fact="facts.person.home_state"] select');
    await homes.nth(0).selectOption("NY");
    await page.locator('[data-fact="facts.person.home_state"] input[value="no"]').check();
    await homes.nth(1).selectOption("other");
    await page.getByRole("radio", { name: /^They moved/ }).check();
    await go(page, "Your forms");
    for (const kind of await page.locator("label[data-list] input").all()) await kind.check();
    const titles = await page.getByRole("navigation").getByRole("button").allTextContents();
    expect(titles.length).toBeGreaterThan(6);
    await page.setViewportSize({ width, height: 900 });
    for (const title of titles) {
      await go(page, title);
      await checkAccessible(page, title);
    }
  });
}

test("only one tab can change a return", async ({ page, context }) => {
  await start(page);
  const other = await context.newPage();
  await other.goto("/");
  await expect(other.getByRole("heading", { name: "henry-tax is open in another tab" })).toBeVisible();
});

test("deleting everything deletes it", async ({ page }) => {
  await start(page);
  await choose(page, "facts.filing_status", "single");
  page.on("dialog", (dialog) => dialog.accept());
  await page.getByRole("button", { name: "Delete everything" }).click();
  // The page reloads itself, and starts from the beginning.
  await begin(page);
  await expect(page.locator('[data-fact="facts.filing_status"] input:checked')).toHaveCount(0);
});

test("official forms load only when they are opened, and can be downloaded", async ({ page, baseURL }) => {
  const requests: string[] = [];
  page.on("request", (request) => requests.push(request.url()));
  await start(page);
  await choose(page, "facts.filing_status", "single");
  await go(page, "Review");
  const large = () => requests.filter((url) => /pdf/.test(url));
  expect(large()).toEqual([]);

  await go(page, "Official forms");
  const button = page.getByRole("button", { name: "Download a draft of your Federal return" });
  await expect(button).toBeVisible();
  // Nobody asked for a New York return.
  await expect(page.getByRole("button", { name: /New York/ })).toHaveCount(0);
  await expect(page.getByText(/answers still needed:/)).toBeVisible();
  // Nobody gets a draft by accident.
  page.once("dialog", (dialog) => {
    expect(dialog.message()).toMatch(/still needs \d+ answers.*can’t be filed/);
    void dialog.dismiss();
  });
  await button.click();
  await expect(page.getByRole("progressbar")).toHaveCount(0);
  expect(requests.filter((url) => url.endsWith(".pdf"))).toEqual([]);
  page.once("dialog", (dialog) => void dialog.accept());
  const [download] = await Promise.all([page.waitForEvent("download"), button.click()]);
  expect(download.suggestedFilename()).toBe("2025-us-draft.pdf");
  const file = readFileSync(await download.path());
  expect(file.subarray(0, 5).toString()).toBe("%PDF-");
  // Smaller than the blank form, which has fields to edit.
  expect(file.length).toBeGreaterThan(50_000);
  expect(file.includes("/AcroForm")).toBe(false);
  expect(large().length).toBeGreaterThan(0);
  expect(requests.filter((url) => !url.startsWith("blob:")).every((url) => url.startsWith(baseURL!))).toBe(true);
});

test("a finished return is one file for each government, with how to mail it", async ({ page }) => {
  await start(page);
  // An invented household, which owes New York and gets money back from the IRS.
  const { format, year, household } = JSON.parse(readFileSync("../cases/us-ny-2023-city-two-jobs.json", "utf8"));
  const buffer = Buffer.from(JSON.stringify({ format, year, household }));
  await page.getByText("Save or open a file").click();
  await page.getByLabel("File", { exact: true }).setInputFiles({ name: "x.json", mimeType: "application/json", buffer });
  await expect(page.getByLabel("Tax year")).toHaveValue("2023");
  await go(page, "Official forms");
  const federal = page.locator('[data-agency="us"]');
  const state = page.locator('[data-agency="ny"]');
  // They lived in one state, so its address shows, and another can be chosen.
  await expect(federal.getByText("Kansas City, MO 64999-0002")).toBeVisible();
  await expect(federal.locator("address")).toHaveCount(1);
  await federal.getByLabel("The state you live in now").selectOption("IL");
  await expect(federal.locator("address")).toHaveCount(0);
  await expect(federal.getByText(/The address for Illinois has changed/)).toBeVisible();
  await expect(state.getByText("PO BOX 15555")).toBeVisible();
  await expect(state.getByText("PO BOX 61000")).toBeVisible();

  // Nobody files a form with blanks by accident.
  await expect(state.getByText(/answers to fill in the blanks on your forms/)).toBeVisible();
  page.once("dialog", (dialog) => {
    expect(dialog.message()).toMatch(/\d+ answers that your New York State and City forms ask for are missing/);
    void dialog.accept();
  });
  const button = state.getByRole("button", { name: "Download your New York State and City return" });
  const [download] = await Promise.all([page.waitForEvent("download"), button.click()]);
  expect(download.suggestedFilename()).toBe("2023-ny.pdf");
  expect(readFileSync(await download.path()).includes("/AcroForm")).toBe(false);

  const { violations } = await audit(page);
  expect(violations.map(({ id }) => id)).toEqual([]);
});

test("each answer that a form still needs is a link to its question", async ({ page }) => {
  await start(page);
  await go(page, "Official forms");
  await page.locator('[data-agency="us"]').getByRole("button", { name: "When were you born?" }).click();
  await expect(page.getByRole("heading", { level: 1, name: "About you" })).toBeVisible();
  await expect(page.locator('[data-fact="facts.person.birth_date"]')).toBeFocused();
});

test("every blank on a form is a question, and only the forms that someone has ask it", async ({ page }) => {
  await start(page);
  const { format, year, household } = JSON.parse(readFileSync("../cases/us-ny-2023-city-two-jobs.json", "utf8"));
  const buffer = Buffer.from(JSON.stringify({ format, year, household }));
  await page.getByText("Save or open a file").click();
  await page.getByLabel("File", { exact: true }).setInputFiles({ name: "x.json", mimeType: "application/json", buffer });
  // Until the file is open, it would replace whatever is chosen here.
  await expect(page.getByLabel("Tax year")).toHaveValue("2023");
  await go(page, "About you");
  await page.locator('[data-fact="facts.person.home_state"] select').selectOption("CT");
  await go(page, "Details for your forms");
  const box = (fact: string) => page.locator(`[data-fact="${fact}"] input`);
  await box("facts.identity.first_name").fill("Maria");
  await box("facts.identity.last_name").fill("Example");
  const number = box("facts.identity.social_security_number");
  await number.fill("900-00-000");
  await number.blur();
  await expect(page.getByText("Enter all 9 digits, such as 123-45-6789.")).toBeVisible();
  await number.fill("900-00-0001");
  await choose(page, "facts.identity.gives_to_campaign_fund", "false");
  // Only New York needs the school district, and they say that they lived somewhere else.
  await expect(box("facts.new_york.school_district")).toHaveCount(0);
  // Only the form for 2025 asks this.
  await expect(box("facts.contact.main_home_in_us")).toHaveCount(0);
  await box("facts.contact.street").fill("1 Invented Street");
  await box("facts.contact.city").fill("Hartford");
  // The ZIP code chooses the state, until someone chooses another.
  const zip = box("facts.contact.zip_code");
  const state = page.locator('[data-fact="facts.contact.state"] select');
  await zip.pressSequentially("11201");
  await expect(state).toHaveValue("NY");
  // Puerto Rico isn't a state, so New York doesn't stay chosen.
  await zip.clear();
  await zip.pressSequentially("00901");
  await expect(state).toHaveValue("");
  await zip.clear();
  await zip.pressSequentially("06103");
  await expect(state).toHaveValue("CT");
  await state.selectOption("MA");
  await zip.clear();
  await zip.pressSequentially("06103");
  await expect(state).toHaveValue("MA");
  await state.selectOption("CT");
  // What only matters after a yes is asked after it.
  await expect(box("facts.designee.name")).toHaveCount(0);
  await choose(page, "facts.designee.allowed", "true");
  await expect(box("facts.designee.name")).toBeVisible();
  await expect(box("facts.designee.email")).toHaveCount(0);
  await choose(page, "facts.designee.allowed", "false");
  await expect(box("facts.designee.name")).toHaveCount(0);
  const { violations } = await audit(page);
  expect(violations.map(({ id }) => id)).toEqual([]);

  // This return gets money back from the IRS.
  await go(page, "Your refund");
  await expect(box("facts.refund.routing_number")).toHaveCount(0);
  await choose(page, "facts.refund.account_kind", "personal_savings");
  await box("facts.refund.routing_number").fill("991111111");
  await box("facts.refund.routing_number").blur();
  await expect(page.getByText("The first two are 01 to 12, or 21 to 32.")).toBeVisible();
  await choose(page, "facts.refund.account_kind", "paper_check");
  await expect(box("facts.refund.routing_number")).toHaveCount(0);

  // One answer was left out, so there is a link to it.
  await go(page, "Official forms");
  const federal = page.locator('[data-agency="us"]');
  await expect(federal.getByLabel("The state you live in now")).toHaveValue("CT");
  await expect(federal.getByText("1 answer to fill in the blanks on your forms")).toBeVisible();
  // The phone number and email address were left out too, but nobody has to give those.
  await federal.getByRole("button", { name: /occupation/ }).click();
  await expect(page.locator('[data-fact="facts.identity.occupation"]')).toBeFocused();
  await box("facts.identity.occupation").fill("Baker");
  await go(page, "Official forms");
  await expect(federal.getByText(/fill in the blanks/)).toHaveCount(0);
  // Only a signature needs a pen.
  await federal.getByText("What to do by hand").click();
  await expect(federal.locator("dd")).toHaveText(["Signature and date, for each of you"]);
  // So nothing has to be confirmed.
  const button = federal.getByRole("button", { name: "Download your Federal return" });
  const [download] = await Promise.all([page.waitForEvent("download"), button.click()]);
  expect(download.suggestedFilename()).toBe("2023-us.pdf");
});

const homeInUs = (page: Page) => page.locator('[data-fact="facts.contact.main_home_in_us"]');
const creditScreen = (page: Page) => page.getByRole("navigation").getByRole("button", { name: "Earned income credit" });

async function openWithoutHome(page: Page, name: string) {
  await openCase(page, name, (household) => delete household.returns[0]["contact.main_home_in_us"]);
}

/** Opens a case as a saved file, after a change to it. */
async function openCase(page: Page, name: string, change: (household: any) => void) {
  await start(page);
  const { format, year, household } = JSON.parse(readFileSync(`../cases/${name}.json`, "utf8"));
  change(household);
  const buffer = Buffer.from(JSON.stringify({ format, year, household }));
  await page.getByText("Save or open a file").click();
  page.once("dialog", (dialog) => void dialog.accept());
  await page.getByLabel("File", { exact: true }).setInputFiles({ name: "x.json", mimeType: "application/json", buffer });
  await expect(page.getByRole("navigation").getByRole("button", { name: "Your W-2s" })).toBeVisible();
}

test("the 2025 form asks about the main home without the earned income credit", async ({ page }) => {
  await openWithoutHome(page, "us-ny-2025-city-two-jobs");
  await go(page, "Details for your forms");
  await expect(homeInUs(page)).toHaveCount(1);
  await expect(creditScreen(page)).toHaveCount(0);
});

test("a question that decides a credit isn't asked again among the details", async ({ page }) => {
  await openWithoutHome(page, "us-ny-2025-earned-income-credit-without-valid-ssn");
  await expect(creditScreen(page)).toBeVisible();
  await go(page, "Details for your forms");
  await expect(page.locator('[data-fact="facts.identity.first_name"]')).toHaveCount(1);
  await expect(homeInUs(page)).toHaveCount(0);
  // An invalid number already rules the credit out, so nothing else is asked until that changes.
  await creditScreen(page).click();
  await choose(page, "facts.person.ssn_valid_for_work", "true");
  await choose(page, "facts.contact.main_home_in_us", "false");
  // The screen stays, so that the answer can be changed.
  await expect(creditScreen(page)).toBeVisible();
  await expect(homeInUs(page)).toHaveCount(1);
  const { violations } = await audit(page);
  expect(violations.map(({ id }) => id)).toEqual([]);
});

test("the countries of foreign accounts are asked for with the details, only when they must be reported", async ({ page }) => {
  const countries = page.locator('[data-fact="facts.foreign_account_countries"]');
  await openWithoutHome(page, "us-ny-2025-couple-foreign-account-to-report");
  await go(page, "Details for your forms");
  await expect(countries).toHaveCount(1);
  await go(page, "Questions everyone must answer");
  await expect(page.locator('[data-foreign="report"]')).toBeVisible();
  await choose(page, "facts.must_report_foreign_accounts", "false");
  await expect(page.locator('[data-foreign="report"]')).toHaveCount(0);
  await go(page, "Details for your forms");
  await expect(page.locator('[data-fact="facts.identity.first_name"]').first()).toBeVisible();
  await expect(countries).toHaveCount(0);
});

test("a parent is asked about the main home among the details, because it can't decide the credit", async ({ page }) => {
  await openWithoutHome(page, "us-2025-parent-under-25-new-baby-earned-income-credit");
  await creditScreen(page).click();
  await expect(homeInUs(page)).toHaveCount(0);
  await go(page, "Details for your forms");
  await expect(homeInUs(page)).toHaveCount(1);
});

const monthsThere = (page: Page) => page.locator('[data-fact="facts.dependent.months_lived_with_you"] input');

test("the months that a child was there are asked for when a form shows them", async ({ page }) => {
  const months = monthsThere(page);
  await openCase(page, "us-ny-2024-head-of-household-daughter-there-8-months", ({ dependents }) => delete dependents.items[0].months_lived_with_you);
  await go(page, "Your dependents");
  await expect(months).toHaveCount(1);
  await months.fill("8");
  await months.blur();
  await expect(months).toHaveValue("8");
});

// Too much income for the earned income credit, so no form lists the months.
test("the months that a child was there aren't asked for when no form shows them", async ({ page }) => {
  await openCase(page, "us-ny-2025-head-of-household-nephew-moved-in", () => undefined);
  await go(page, "Your dependents");
  await expect(page.locator('[data-fact="facts.dependent.lived_with_you_most_of_year"]')).toHaveCount(1);
  // This comes from the forms too, so they have been filled in by now.
  await go(page, "Details for your forms");
  await expect(page.locator('[data-fact="facts.identity.first_name"]')).toHaveCount(1);
  await go(page, "Your dependents");
  await expect(page.locator('[data-fact="facts.dependent.first_name"]')).toHaveCount(1);
  await expect(monthsThere(page)).toHaveCount(0);
});

test("a year that isn't ready is listed, but can't be chosen", async ({ page }) => {
  await page.goto("/");
  const coming = page.getByRole("radio", { name: "2026 (not ready yet)" });
  await expect(coming).toBeDisabled();
  await expect(coming).toHaveAccessibleDescription(/IRS hasn’t finished its instructions/);
  await expect(page.getByText(/hope to add 2026 in early February/)).toBeVisible();
  await begin(page);
  await expect(page.getByLabel("Tax year")).toHaveValue("2025");
  await expect(page.getByRole("option", { name: "2026 (not ready yet)" })).toBeDisabled();
});

test("a return can be saved to an encrypted file and opened again", async ({ page }) => {
  await start(page);
  await choose(page, "facts.filing_status", "single");
  await choose(page, "facts.has_dependents", "true");
  await page.getByText("Save or open a file").click();
  const save = page.getByRole("button", { name: "Save an encrypted file" });
  await page.getByLabel("Passphrase", { exact: true }).fill("three invented words");
  await page.getByLabel("Passphrase again").fill("three invented word");
  await save.click();
  await expect(page.getByRole("alert")).toHaveText("The two passphrases are different.");
  await page.getByLabel("Passphrase again").fill("three invented words");
  const [download] = await Promise.all([page.waitForEvent("download"), save.click()]);
  expect(download.suggestedFilename()).toBe("henry-tax-2025.henrytax");
  const path = await download.path();
  const text = readFileSync(path, "utf8");
  expect(text).toContain('"encrypted"');
  expect(text).not.toContain("filing_status");

  // Someone changes an answer, then goes back to the copy.
  await choose(page, "facts.has_dependents", "false");
  await page.getByLabel("File", { exact: true }).setInputFiles(path);
  await page.getByLabel("Its passphrase").fill("not the passphrase");
  await page.getByRole("button", { name: "Open it" }).click();
  await expect(page.getByRole("alert")).toContainText("doesn’t open this file");
  await expect(page.locator('[data-fact="facts.has_dependents"] input[value="false"]')).toBeChecked();
  page.on("dialog", (dialog) => dialog.accept());
  await page.getByLabel("Its passphrase").fill("three invented words");
  await page.getByRole("button", { name: "Open it" }).click();
  await expect(page.locator('[data-fact="facts.has_dependents"] input[value="true"]')).toBeChecked();

  const { violations } = await audit(page);
  expect(violations.map(({ id }) => id)).toEqual([]);
});

test("a file that isn't a return changes nothing", async ({ page }) => {
  await start(page);
  await choose(page, "facts.has_dependents", "true");
  await page.getByText("Save or open a file").click();
  const wrong = { format: 1, year: 2025, household: { returns: [], surprise: true } };
  for (const content of ["hello", "[]", "{}", JSON.stringify(wrong)]) {
    await page.getByLabel("File", { exact: true }).setInputFiles({ name: "x.json", mimeType: "application/json", buffer: Buffer.from(content) });
    await expect(page.getByRole("alert")).toBeVisible();
    await expect(page.locator('[data-fact="facts.has_dependents"] input[value="true"]')).toBeChecked();
  }
});

test("a Massachusetts return asks for the insurer and says how to mail it", async ({ page }) => {
  await start(page);
  // An invented couple.
  const { format, year, household } = JSON.parse(readFileSync("../cases/us-ma-2025-couple-public-pension-two-insurers.json", "utf8"));
  const buffer = Buffer.from(JSON.stringify({ format, year, household }));
  await page.getByText("Save or open a file").click();
  await page.getByLabel("File", { exact: true }).setInputFiles({ name: "x.json", mimeType: "application/json", buffer });
  await expect(page.getByLabel("Tax year")).toHaveValue("2025");
  // No tax depends on the insurer's name. Only Schedule HC waits for it.
  await go(page, "Massachusetts");
  await expect(page.locator('[data-fact="facts.massachusetts_person.insurer"]').first()).toBeVisible();
  await expect(page.locator('[data-fact="facts.person.home_state"]')).toHaveCount(0);

  await go(page, "Official forms");
  const state = page.locator('[data-agency="ma"]');
  await expect(state.getByText("PO Box 7000")).toBeVisible();
  page.once("dialog", (dialog) => void dialog.accept());
  const button = state.getByRole("button", { name: "Download your Massachusetts return" });
  const [download] = await Promise.all([page.waitForEvent("download"), button.click()]);
  expect(download.suggestedFilename()).toBe("2025-ma.pdf");
  expect(readFileSync(await download.path()).includes("/AcroForm")).toBe(false);

  const { violations } = await audit(page);
  expect(violations.map(({ id }) => id)).toEqual([]);
});

test("a borough gives the county and school district, and only others have to type them", async ({ page }) => {
  await start(page);
  const { format, year, household } = JSON.parse(readFileSync("../cases/us-ny-2025-couple-city-three-w2s.json", "utf8"));
  const buffer = Buffer.from(JSON.stringify({ format, year, household }));
  await page.getByText("Save or open a file").click();
  await page.getByLabel("File", { exact: true }).setInputFiles({ name: "x.json", mimeType: "application/json", buffer });
  await page.locator('[data-of="person/p2"]').first().waitFor();
  // Every link for the three answers leads to the one question.
  await go(page, "Official forms");
  const state = page.locator('[data-agency="ny"]');
  await state.getByRole("button", { name: /code number/ }).click();
  const borough = page.getByLabel("Where in New York did you live on December 31?");
  await expect(borough).toBeInViewport();
  const code = page.locator('[data-fact="facts.new_york.school_district_code"] input');
  await expect(code).toHaveCount(0);
  await borough.selectOption("Outside New York City");
  await expect(code).toBeVisible();
  await borough.selectOption("Staten Island");
  await expect(code).toHaveCount(0);
  await go(page, "Official forms");
  await expect(state.getByRole("button", { name: /county|school district/ })).toHaveCount(0);
  // It is the same after a refresh, because the three answers are what is kept.
  await go(page, "Details for your forms");
  await page.reload();
  await expect(borough).toHaveValue("Staten Island");
  const { violations } = await audit(page);
  expect(violations.map(({ id }) => id)).toEqual([]);
});

test("someone who can choose a deduction sees what each one leads to", async ({ page }) => {
  await start(page);
  // An invented person. The amounts are in the case's note.
  const { format, year, household } = JSON.parse(readFileSync("../cases/us-ma-2024-chooses-to-itemize-for-medical-costs.json", "utf8"));
  delete household.returns[0].federal_deduction;
  const buffer = Buffer.from(JSON.stringify({ format, year, household }));
  await page.getByText("Save or open a file").click();
  await page.getByLabel("File", { exact: true }).setInputFiles({ name: "x.json", mimeType: "application/json", buffer });
  await expect(page.getByLabel("Tax year")).toHaveValue("2024");

  await go(page, "Review");
  await page.getByRole("button", { name: "Which deduction do you want" }).click();
  const comparison = page.locator(".comparison");
  await expect(comparison).toContainText("“My itemized deductions” leaves you $527 better off");
  await expect(comparison.getByRole("row", { name: "The standard deduction" })).toContainText("Refund of $201");
  await expect(comparison.getByRole("row", { name: "My itemized deductions" })).toContainText("Refund of $728");
  const { violations } = await audit(page);
  expect(violations.map(({ id }) => id)).toEqual([]);
  if (process.env.SHOTS) await page.screenshot({ path: `${process.env.SHOTS}/choice.png`, fullPage: true });

  // Nothing is chosen for them, and choosing the other one is allowed but mentioned.
  const question = page.locator('[data-fact="facts.federal_deduction"]');
  await expect(question.getByRole("radio", { checked: true })).toHaveCount(0);
  await question.getByLabel("The standard deduction").check();
  await go(page, "Review");
  await expect(page.getByText("would leave you $527 better off")).toBeVisible();
  await go(page, "Other deductions");
  await question.getByLabel("My itemized deductions").check();
  await expect(page.locator('[data-return="Massachusetts"]')).toContainText("$595");
  await go(page, "Review");
  await expect(page.getByText("better off")).toHaveCount(0);
});
