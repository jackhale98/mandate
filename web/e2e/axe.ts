import AxeBuilder from "@axe-core/playwright";
import { expect, type Page, type TestInfo } from "@playwright/test";
import { appendFileSync, mkdirSync } from "node:fs";

// The accessibility audit (DEC-051; M6 checklist, "the accessibility layer"):
// axe-core over a screen as it stands, in the dark theme and the light one.
// The gate is no serious or critical violation; the moderate and minor ones
// are attached to the test's results to be read. A11Y_LOG=<dir> also appends
// one JSON line per screen, project and theme (every violation, any impact),
// which is how the before/after counts by rule are taken; A11Y_SOFT=1 records
// without failing (the "before" run).

/** WCAG 2.2 A and AA, and axe's best practices. */
const TAGS = ["wcag2a", "wcag2aa", "wcag21a", "wcag21aa", "wcag22aa", "best-practice"];

export interface AuditOptions {
  /** Only this part of the page (a CSS selector), e.g. a card that is gone in a second. */
  include?: string;
  /** Leave these out (CSS selectors). */
  exclude?: string[];
  /** One theme only (a screen that does not last long enough for two runs). */
  themes?: ("dark" | "light")[];
  /**
   * Violations WCAG excepts and axe cannot know it does: a rule, the targets it covers (a substring of axe's
   * selector) and why. Logged as excepted, never counted.
   */
  except?: { rule: string; within: string; why: string }[];
}

const isExcepted = (opts: AuditOptions, r: { id: string; targets: string[] }) => (opts.except ?? []).some((x) => x.rule === r.id && r.targets.every((t) => t.includes(x.within)));

export async function audit(page: Page, info: TestInfo, screen: string, opts: AuditOptions = {}) {
  const failures: string[] = [];
  // The turn's night, fading, is not part of a screen (it is audited on its own).
  if (!opts.include?.includes("turn-passage")) await expect(page.getByTestId("turn-passage")).toHaveCount(0, { timeout: 30_000 });
  for (const theme of opts.themes ?? ["dark", "light"]) {
    await page.emulateMedia({ colorScheme: theme });
    let axe = new AxeBuilder({ page }).withTags(TAGS);
    if (opts.include) axe = axe.include(opts.include);
    for (const x of opts.exclude ?? []) axe = axe.exclude(x);
    const result = await axe.analyze();
    const rows = result.violations.map((v) => ({
      id: v.id,
      impact: v.impact ?? "minor",
      nodes: v.nodes.length,
      targets: v.nodes.slice(0, 4).map((n) => n.target.join(" ")),
      // What was measured (a contrast's colours and ratio, a target's size), for reading the log.
      data: v.nodes.slice(0, 4).map((n) => JSON.stringify(n.any[0]?.data ?? null).slice(0, 160)),
    }));
    await info.attach(`axe-${screen}-${theme}.json`, { body: JSON.stringify(rows, null, 1), contentType: "application/json" });
    const log = process.env.A11Y_LOG;
    if (log) {
      mkdirSync(log, { recursive: true });
      appendFileSync(`${log}/axe.jsonl`, JSON.stringify({ project: info.project.name, screen, theme, rows, excepted: rows.filter((r) => isExcepted(opts, r)).map((r) => r.id) }) + "\n");
    }
    for (const r of rows) {
      if (isExcepted(opts, r)) continue;
      if (r.impact === "serious" || r.impact === "critical") failures.push(`${screen} (${theme}): ${r.id} ×${r.nodes} ${r.targets.join(" | ")}`);
    }
  }
  await page.emulateMedia({ colorScheme: null });
  // Touch targets under 44 px (the app's own bar, DEC-048), logged for reading: controls in view only.
  const logDir = process.env.A11Y_LOG;
  if (logDir) {
    const small = await page.evaluate((scope) => {
      const root = scope ? document.querySelector(scope) : document.body;
      if (!root) return [];
      return [...root.querySelectorAll<HTMLElement>("button, a[href], input, select, summary, [role='button'], [role='tab']")]
        .filter((el) => !el.closest("[aria-hidden='true'], .visually-hidden, .town-map-layer, .interior-labels, .hub-labels"))
        .map((el) => ({ el, r: (el.closest("label") ?? el).getBoundingClientRect() }))
        .filter(({ r }) => r.width > 0 && r.height > 0 && r.bottom > 0 && r.top < innerHeight && (r.height < 43.5 || r.width < 23.5))
        .map(({ el, r }) => `${el.tagName.toLowerCase()}.${[...el.classList].join(".")} "${(el.getAttribute("aria-label") ?? el.textContent ?? "").trim().slice(0, 30)}" ${Math.round(r.width)}×${Math.round(r.height)}`);
    }, opts.include ?? null);
    appendFileSync(`${logDir}/targets.jsonl`, JSON.stringify({ project: info.project.name, screen, small }) + "\n");
  }
  if (!process.env.A11Y_SOFT) expect(failures, failures.join("\n")).toEqual([]);
}
