import type { Page } from "@playwright/test";

/**
 * Wait for the street to be drawn where the camera now looks. A test moves the camera across town at once
 * (`centreOn`), which no player can; the places' name signs (buttons over the street) follow on the next frame, and
 * until then a sign still in its old place takes the tap (2026-12-26: a tap meant for the business association went
 * to the community centre's sign).
 */
export const streetDrawn = (page: Page) => page.evaluate(() => new Promise<void>((done) => requestAnimationFrame(() => requestAnimationFrame(() => done()))));
