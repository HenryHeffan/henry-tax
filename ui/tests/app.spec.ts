// What only a real browser can show: WebAssembly in a worker, saving, privacy and accessibility.
// Whole returns are tested in src/journey.test.tsx.
import { readFileSync } from "node:fs";
import AxeBuilder from "@axe-core/playwright";
import { expect, type Page, test } from "@playwright/test";

const go = (page: Page, title: string) =>
  page.getByRole("navigation").getByRole("button", { name: title }).click();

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
  await expect(page.getByText("We only handle single filers and couples who file jointly so far.").first()).toBeVisible();
  await choose(page, "facts.filing_status", "single");
  await expect(page.getByText("We only handle single filers and couples who file jointly so far.")).toHaveCount(0);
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
  await expect(page.getByRole("button", { name: "Download a draft of Form 1040" })).toBeVisible();
  await expect(page.getByRole("progressbar")).toHaveCount(0);
});

test("refreshing straight after an answer keeps it", async ({ page }) => {
  await start(page);
  await choose(page, "facts.person.blind", "true");
  for (const value of ["false", "true", "false", "true", "false"]) {
    await choose(page, "facts.person.blind", value);
    await page.reload();
    await expect(page.locator(`[data-fact="facts.person.blind"] input[value="${value}"]`)).toBeChecked();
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
  const { violations } = await new AxeBuilder({ page }).analyze();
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
    await page.getByLabel("State", { exact: true }).selectOption("New York");
    await page.getByRole("button", { name: "Add another state" }).click();
    await page.getByLabel("State 2").selectOption("New Jersey");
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
  const button = page.getByRole("button", { name: "Download a draft of Form 1040" });
  await expect(button).toBeVisible();
  // Nobody asked for a New York return.
  await expect(page.getByRole("button", { name: /IT-201/ })).toHaveCount(0);
  const [download] = await Promise.all([page.waitForEvent("download"), button.click()]);
  expect(download.suggestedFilename()).toBe("2025-f1040-draft.pdf");
  const file = readFileSync(await download.path());
  expect(file.subarray(0, 5).toString()).toBe("%PDF-");
  expect(file.length).toBeGreaterThan(100_000);
  expect(large().length).toBeGreaterThan(0);
  expect(requests.filter((url) => !url.startsWith("blob:")).every((url) => url.startsWith(baseURL!))).toBe(true);
});

test("a return can be saved to an encrypted file and opened again", async ({ page }) => {
  await start(page);
  await choose(page, "facts.filing_status", "single");
  await choose(page, "facts.person.blind", "true");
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
  await choose(page, "facts.person.blind", "false");
  await page.getByLabel("File", { exact: true }).setInputFiles(path);
  await page.getByLabel("Its passphrase").fill("not the passphrase");
  await page.getByRole("button", { name: "Open it" }).click();
  await expect(page.getByRole("alert")).toContainText("doesn’t open this file");
  await expect(page.locator('[data-fact="facts.person.blind"] input[value="false"]')).toBeChecked();
  page.on("dialog", (dialog) => dialog.accept());
  await page.getByLabel("Its passphrase").fill("three invented words");
  await page.getByRole("button", { name: "Open it" }).click();
  await expect(page.locator('[data-fact="facts.person.blind"] input[value="true"]')).toBeChecked();

  const { violations } = await new AxeBuilder({ page }).analyze();
  expect(violations.map(({ id }) => id)).toEqual([]);
});

test("a file that isn't a return changes nothing", async ({ page }) => {
  await start(page);
  await choose(page, "facts.person.blind", "true");
  await page.getByText("Save or open a file").click();
  const wrong = { format: 1, year: 2025, household: { returns: [], surprise: true } };
  for (const content of ["hello", "[]", "{}", JSON.stringify(wrong)]) {
    await page.getByLabel("File", { exact: true }).setInputFiles({ name: "x.json", mimeType: "application/json", buffer: Buffer.from(content) });
    await expect(page.getByRole("alert")).toBeVisible();
    await expect(page.locator('[data-fact="facts.person.blind"] input[value="true"]')).toBeChecked();
  }
});
