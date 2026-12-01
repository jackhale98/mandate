import { devices, expect, test, type Page } from "@playwright/test";
import { appendFileSync, mkdirSync } from "node:fs";
import path from "node:path";

// The start of a new game on a phone, timed (owner's brief, 2026-11-30): an
// iPhone 13's screen and touch in Chromium with the CPU slowed 4× (CDP
// Emulation.setCPUThrottlingRate), against the built app (`npm run build`,
// then the preview server). Chromium applies the rate to the page's main thread
// only: the engine's worker runs at the machine's speed (sending the same
// command to the worker's own target is accepted and changes nothing,
// measured 2026-12-01), so the engine's share is the machine's and the
// rendering's is a slow phone's. Two spans: from tapping "Begin a career" to the
// papers being choosable (the world made, then the audition's forward scan
// and forks under the presses), and from choosing a paper to turn 1 taking
// input (End turn enabled). Also the longest wait between two answers from the
// engine's worker while the papers are made: about its longest message, the
// longest a tap on "Other openings" or "Back" then a new world waits.
//
// A measurement, not a check: skipped unless MANDATE_STARTUP_TIMING=1. Seeds
// from MANDATE_TIMING_SEEDS ("3:small,11:medium"; default "3:small"); a JSON
// line a run is appended to MANDATE_TIMING_OUT if set, and a screenshot of the
// presses mid-scan written to MANDATE_TIMING_SHOTS if set. Run with
// `--project phone` (the device below replaces the project's).

const { defaultBrowserType: _browser, ...iphone } = devices["iPhone 13"];
test.use({ ...iphone });

const seeds = (process.env.MANDATE_TIMING_SEEDS ?? "3:small").split(",").map((s) => {
  const [seed, size] = s.split(":");
  return { seed: seed ?? "3", size: size === "medium" ? "Medium" : "Small" };
});

const RATE = Number(process.env.MANDATE_TIMING_RATE ?? 4);

/** Throttle the page's CPU. */
async function throttle(page: Page): Promise<void> {
  const cdp = await page.context().newCDPSession(page);
  await cdp.send("Emulation.setCPUThrottlingRate", { rate: RATE });
}

for (const { seed, size } of seeds) {
  test(`a new game on a phone at ${RATE}× slower CPU: seed ${seed} (${size.toLowerCase()})`, async ({ page }) => {
    test.skip(!process.env.MANDATE_STARTUP_TIMING, "a measurement: MANDATE_STARTUP_TIMING=1");
    test.setTimeout(600_000);
    // Every answer the engine's worker sends, timed in the page.
    await page.addInitScript(() => {
      const w = window as unknown as { __answers: number[]; Worker: typeof Worker };
      w.__answers = [];
      const Base = w.Worker;
      w.Worker = class extends Base {
        constructor(url: string | URL, options?: WorkerOptions) {
          super(url, options);
          this.addEventListener("message", () => w.__answers.push(performance.now()));
        }
      };
    });
    await page.goto("./");
    const fold = page.getByTestId("setup");
    await expect(page.getByRole("button", { name: "Begin a career" })).toBeEnabled({ timeout: 60_000 });
    if (!(await fold.evaluate((d) => (d as HTMLDetailsElement).open))) await fold.locator("summary").click();
    await page.getByPlaceholder("e.g. 20260").fill(seed);
    await page.getByText(size, { exact: true }).click();
    await throttle(page);

    const t0 = await page.evaluate(() => performance.now());
    await page.getByRole("button", { name: "Begin a career" }).click();
    const shots = process.env.MANDATE_TIMING_SHOTS;
    if (shots) {
      const presses = page.locator("[data-testid='draft-progress'][data-scanning='1']");
      try {
        await expect.poll(async () => Number((await presses.getAttribute("data-months", { timeout: 1000 }).catch(() => "0")) ?? 0), { timeout: 120_000 }).toBeGreaterThanOrEqual(3);
        mkdirSync(shots, { recursive: true });
        await page.screenshot({ path: path.join(shots, `presses-mid-scan-seed-${seed}.png`) });
      } catch {
        // No scan this long in this world (or an older build without it): no picture.
      }
    }
    const first = page.getByTestId("draft-opening").first();
    await expect(first.getByRole("button", { name: /^Begin in / })).toBeEnabled({ timeout: 480_000 });
    const t1 = await page.evaluate(() => performance.now());
    const gaps = await page.evaluate(
      ([from, to]) => {
        const marks = [from ?? 0, ...(window as unknown as { __answers: number[] }).__answers.filter((m) => m >= (from ?? 0) && m <= (to ?? 0))];
        let max = 0;
        for (let i = 1; i < marks.length; i++) max = Math.max(max, (marks[i] ?? 0) - (marks[i - 1] ?? 0));
        return { max, n: marks.length - 1 };
      },
      [t0, t1],
    );
    await first.getByRole("button", { name: /^Begin in / }).click();
    await expect(page.getByRole("button", { name: "End turn" })).toBeEnabled({ timeout: 300_000 });
    const t2 = await page.evaluate(() => performance.now());
    const row = { seed, size: size.toLowerCase(), throttle: RATE, to_papers_ms: Math.round(t1 - t0), to_turn1_ms: Math.round(t2 - t1), longest_wait_ms: Math.round(gaps.max), answers: gaps.n };
    console.log(JSON.stringify(row));
    if (process.env.MANDATE_TIMING_OUT) appendFileSync(process.env.MANDATE_TIMING_OUT, JSON.stringify(row) + "\n");
  });
}
