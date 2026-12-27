// Fluent rendering (DEC-054). The engine emits keys + args; text lives in the
// content pack's .ftl files, fetched from the engine (single source, offline).
import { FluentBundle, FluentResource, type FluentVariable } from "@fluent/bundle";
import { formatMoney } from "./format";

/**
 * Arguments that hold a label made of digits, not a quantity: a year, a
 * seed, an id, a house or ward number, a clock. They are shown as written
 * (no thousands separator: "2031", never "2,031").
 */
export function isLabelArg(name: string): boolean {
  return name === "year" || name.endsWith("_year") || name === "seed" || name === "id" || name.endsWith("_id") || name === "number" || name.startsWith("clock_") || name === "date";
}

const WHOLE = /^-?(0|[1-9]\d*)$/;

/** Arguments that hold a sum of money from the engine (`money`, `…_money`): shown in the game's money format. */
export function isMoneyArg(name: string): boolean {
  return name === "money" || name.endsWith("_money");
}

/**
 * Arguments as Fluent formats them: a count or an amount (a whole number,
 * whether it came as a number or, from the engine, as a string of digits)
 * is passed as a number, so Fluent formats it for the locale (grouping:
 * "16,857" in English) and plurals select on it; a label of digits
 * (`isLabelArg`) is passed as text. Strings that are not plain whole numbers
 * (money already formatted, "+3", "4.5") pass as they are, so nothing is
 * formatted twice. A sum of money (`isMoneyArg`) takes the game's money
 * format (`formatMoney`).
 */
export function fluentArgs(args: Record<string, FluentVariable> | undefined): Record<string, FluentVariable> | null {
  if (!args) return null;
  const out: Record<string, FluentVariable> = {};
  for (const [k, v] of Object.entries(args)) {
    if (isLabelArg(k)) out[k] = typeof v === "number" ? String(v) : v;
    else if (isMoneyArg(k) && (typeof v === "number" || (typeof v === "string" && WHOLE.test(v)))) out[k] = formatMoney(Number(v));
    else if (typeof v === "string" && WHOLE.test(v) && Number.isSafeInteger(Number(v))) out[k] = Number(v);
    else out[k] = v;
  }
  return out;
}

/** Key arguments nested at most this deep render whole (`Translator.event`). */
const KEY_DEPTH = 5;

export class Translator {
  private bundle: FluentBundle;
  readonly errors: string[] = [];

  constructor(locale: string, ftl: string) {
    this.bundle = new FluentBundle(locale, { useIsolating: false });
    const errs = this.bundle.addResource(new FluentResource(ftl));
    for (const e of errs) this.errors.push(String(e));
  }

  has(key: string): boolean {
    return this.bundle.hasMessage(key);
  }

  /** Format an engine event: args named `*_key` are Fluent keys, translated
   * first and passed without the suffix (DEC-054). */
  event(key: string, args: Record<string, string>): string {
    const resolved: Record<string, FluentVariable> = {};
    // Counts select plural variants and take the locale's grouping, as numbers (`fluentArgs`).
    // An argument written `law.hood` is `law_key`'s own: its name reads it,
    // nothing else does (a speech in one neighborhood names rent relief for
    // another).
    const own: Record<string, Record<string, string>> = {};
    for (const [k, v] of Object.entries(args)) {
      const dot = k.indexOf(".");
      if (dot > 0) (own[k.slice(0, dot)] ??= {})[k.slice(dot + 1)] = v;
    }
    for (const [k, v] of Object.entries(fluentArgs(args) ?? {})) if (!k.endsWith("_key") && !k.includes(".")) resolved[k] = v;
    // Keys see the plain arguments too (an outlet's name takes its place),
    // and the other keys' text: a retold headline (`headline_key`) names a
    // policy of its own (`policy_key`), and an arc's title names a plant
    // whose name names its works (`title_key` → `plant_key` → `works_key`).
    // Each pass renders every key with the last pass's text, so a key nested
    // n deep is whole after n passes; it stops once nothing changes.
    const plain = { ...resolved };
    let text: Record<string, FluentVariable> = {};
    for (let pass = 0; pass < KEY_DEPTH; pass++) {
      const next: Record<string, FluentVariable> = {};
      let changed = false;
      for (const [k, v] of Object.entries(args)) {
        if (!k.endsWith("_key") || k.includes(".")) continue;
        const name = k.slice(0, -4);
        next[name] = own[name] ? this.event(v, own[name]) : this.t(v, { ...plain, ...text });
        if (next[name] !== text[name]) changed = true;
      }
      text = next;
      if (!changed) break;
    }
    Object.assign(resolved, text);
    // A policy family's text names a keyed slot by its full argument
    // (`$hazard_key`, `$industry_talk_key`: the content check's rule), so
    // each key's text is under that name too.
    for (const [name, v] of Object.entries(text)) resolved[`${name}_key`] = v;
    return this.t(key, resolved);
  }

  /** Format a message; unknown keys render as `⟦key⟧` so gaps are visible. */
  t(key: string, args?: Record<string, FluentVariable>): string {
    const msg = this.bundle.getMessage(key);
    if (!msg?.value) return `⟦${key}⟧`;
    const errors: Error[] = [];
    const out = this.bundle.formatPattern(msg.value, fluentArgs(args), errors);
    return out;
  }
}

/** Fallback used before the engine has delivered locale text. */
export const EMPTY_TRANSLATOR = new Translator("en", "");
