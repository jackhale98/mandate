import { readFileSync } from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";
import { describe, expect, it } from "vitest";

/* The game wears the landing page's look (theme.css). These hold the palette to the landing page's, its two light
   blocks to each other, and its text colours to WCAG AA on every ground text stands on (DEC-051). */
const here = path.dirname(fileURLToPath(import.meta.url));
const read = (p: string) => readFileSync(path.join(here, p), "utf8").replace(/\/\*[\s\S]*?\*\//g, "");
const theme = read("theme.css");
const landing = read("../landing/src/styles.css");

type Palette = Record<string, string>;
/** The custom properties of the first rule that opens with `head`. */
function block(css: string, head: string): Palette {
  const at = css.indexOf(head);
  if (at < 0) throw new Error(`no rule: ${head}`);
  const body = css.slice(at + head.length, css.indexOf("}", at));
  return Object.fromEntries([...body.matchAll(/(--[\w-]+):\s*([^;]+);/g)].map(([, name = "", value = ""]) => [name, value.trim()]));
}
const LIGHT = "@media (prefers-color-scheme: light) {";
const after = (css: string, mark: string) => css.slice(css.indexOf(mark) + mark.length);

const dark = block(theme, ":root {");
const light = block(after(theme, LIGHT), ':root:not([data-theme="dark"]) {');
const lightForced = block(theme, ':root[data-theme="light"] {');
const landingDark = block(landing, ":root {");
const landingLight = block(after(landing, LIGHT), ":root {");

function luminance(hex: string): number {
  const channel = (i: number) => {
    const v = parseInt(hex.slice(i, i + 2), 16) / 255;
    return v <= 0.04045 ? v / 12.92 : ((v + 0.055) / 1.055) ** 2.4;
  };
  return 0.2126 * channel(1) + 0.7152 * channel(3) + 0.0722 * channel(5);
}
function contrast(a = "", b = ""): number {
  const [x, y] = [luminance(a), luminance(b)];
  return (Math.max(x, y) + 0.05) / (Math.min(x, y) + 0.05);
}

describe("the shared look", () => {
  it.each([
    ["dark", dark, landingDark],
    ["light", light, landingLight],
  ])("has the landing page's %s palette", (_, game, page) => {
    const shared = Object.keys(page).filter((k) => k in game);
    expect(shared).toEqual(expect.arrayContaining(["--paper", "--paper-2", "--ink", "--ink-2", "--rule", "--gold", "--gold-text", "--button", "--button-ink", "--focus"]));
    expect(Object.fromEntries(shared.map((k) => [k, game[k]]))).toEqual(Object.fromEntries(shared.map((k) => [k, page[k]])));
  });

  it("gives the same light edition whether the device or the setting asks for it", () => {
    expect(lightForced).toEqual(light);
    expect(Object.keys(light).sort()).toEqual(Object.keys(dark).filter((k) => k in light).sort());
  });

  it.each([
    ["dark", dark],
    ["light", light],
  ])("keeps %s text at 4.5:1 or more on every ground", (_, p) => {
    const low: string[] = [];
    for (const ground of ["--paper", "--paper-2", "--paper-3"]) {
      for (const text of ["--ink", "--ink-2", "--gold-text", "--good", "--bad", "--danger"]) {
        const c = contrast(p[text], p[ground]);
        if (!(c >= 4.5)) low.push(`${text} on ${ground}: ${c.toFixed(2)}`);
      }
    }
    for (const [text, ground] of [[p["--button-ink"], "--button"], ["#ffffff", "--danger-fill"]] as const) {
      const c = contrast(text, p[ground]);
      if (!(c >= 4.5)) low.push(`${text} on ${ground}: ${c.toFixed(2)}`);
    }
    expect(low).toEqual([]);
  });
});
