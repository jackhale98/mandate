import { defineConfig, devices } from "@playwright/test";

// The site base (DEC-064). The landing page is served there and the game at
// play/ (DEC-083); app tests navigate relative to the game, the landing-page
// test to the site root.
const base = process.env.MANDATE_BASE ?? "/mandate/";
const executablePath = process.env.PW_CHROMIUM_PATH;
// PW_PORT lets several checkouts run the suite at once without sharing a preview server.
const port = Number(process.env.PW_PORT ?? 4173);

export default defineConfig({
  testDir: "e2e",
  timeout: 60_000,
  retries: process.env.CI ? 1 : 0,
  use: {
    baseURL: `http://localhost:${port}${base}play/`,
    trace: "off",
    // The night's recap opens after every End turn by default (playtest of 2026-12-15); specs that play on through
    // turns keep the screen as it was, so the suite turns it off ("0"). `recap.spec.ts` turns it on, or clears it.
    // A context a spec makes itself takes this too, unless it passes its own storage.
    storageState: { cookies: [], origins: [{ origin: `http://localhost:${port}`, localStorage: [{ name: "mandate.recapAfterTurn", value: "0" }] }] },
    ...(executablePath ? { launchOptions: { executablePath } } : {}),
  },
  projects: [
    { name: "desktop", use: { ...devices["Desktop Chrome"] } },
    { name: "phone", use: { ...devices["Pixel 7"] } },
  ],
  webServer: {
    // Serves the whole site: the landing page, play/, and spike-hub/ when built.
    command: `npx vite preview -c landing/vite.config.ts --port ${port} --strictPort`,
    url: `http://localhost:${port}${base}play/`,
    reuseExistingServer: !process.env.CI,
  },
});
