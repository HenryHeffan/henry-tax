import { defineConfig, devices } from "@playwright/test";

// Runs against the built app, with its real security policy.
export default defineConfig({
  testDir: "tests",
  // Every test has a browser profile of its own, so they can't see each other's returns.
  fullyParallel: true,
  workers: 2,
  forbidOnly: Boolean(process.env.CI),
  reporter: "list",
  use: { ...devices["Desktop Chrome"], baseURL: "http://localhost:4173" },
  webServer: {
    command: "npx vite preview",
    url: "http://localhost:4173",
    reuseExistingServer: false,
  },
});
