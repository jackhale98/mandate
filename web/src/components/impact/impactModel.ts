// The bill's full impact sheet (DEC-111, IMPACT_ESTIMATE §6, §10 task 5):
// how the engine's estimate (`ImpactView`) is laid out as tables. Pure:
// nothing here computes a figure. The engine sends every line at the three
// horizons, already rounded, with its direction, form and unit; this groups
// the lines that are one outcome across the horizons (a table's row), sorts
// them into the sheet's sections in the engine's order, and picks the words
// a cell is written in. No line is dropped, merged or re-ranked.
import type { ImpactLine } from "../../engine/protocol/ImpactLine";
import type { ImpactView } from "../../engine/protocol/ImpactView";
import type { TownMapLayersView } from "../../engine/protocol/TownMapLayersView";
import type { TownShadeOptionView } from "../../engine/protocol/TownShadeOptionView";

/** The three horizons the engine reads every outcome at (months), in its order. */
export const HORIZONS = [12, 36, 60] as const;
/** Fluent key of each horizon's heading (the engine's own). */
export const HORIZON_KEYS: Record<number, string> = { 12: "impact-horizon-y1", 36: "impact-horizon-y3", 60: "impact-horizon-y5" };

/** The sheet's sections, in order: the bill's own arithmetic, what reaches the place, its costs beside its purpose, and approval. */
export type Section = "own" | "reach" | "tradeoff" | "approval";
export const SECTIONS: readonly Section[] = ["own", "reach", "tradeoff", "approval"];

export function sectionOf(l: Pick<ImpactLine, "outcome" | "tradeoff">): Section {
  if (l.outcome === "target") return l.tradeoff ? "tradeoff" : "own";
  if (l.outcome.startsWith("approval")) return "approval";
  return l.tradeoff ? "tradeoff" : "reach";
}

/** The sentence key without its direction (`impact-homes-up` → `impact-homes`); a direct count's key has none. */
export function stemOf(l: Pick<ImpactLine, "key" | "outcome">): string {
  return l.outcome === "target" ? l.key : l.key.replace(/-(up|down|flat)$/, "");
}

/** The arguments that name what a line is about (a sector, a class, a hazard), not how it moved. */
export function aboutArgs(l: Pick<ImpactLine, "args">): Record<string, string> {
  const out: Record<string, string> = {};
  for (const [k, v] of Object.entries(l.args)) if (k !== "direction") out[k] = v;
  return out;
}

/** One outcome across the horizons: a row of the table. */
export interface ImpactRow {
  /** Stable: the stem and what it is about. */
  id: string;
  /** Fluent key of the row's name (`ui-impact-row-…`), and its arguments (the line's, `*_key` ones rendered by `tr.event`). */
  labelKey: string;
  labelArgs: Record<string, string>;
  section: Section;
  /** The line at each horizon, in `HORIZONS` order; null where the engine sent none. */
  at: (ImpactLine | null)[];
  /** One of the lines the bill's card shows. */
  lead: boolean;
}

/** Group the engine's lines into rows (first seen first: the card's lines lead, as the engine sorts them). */
export function impactRows(v: Pick<ImpactView, "lines">): ImpactRow[] {
  const rows = new Map<string, ImpactRow>();
  for (const l of v.lines) {
    const stem = stemOf(l);
    const about = aboutArgs(l);
    const id = `${stem}|${JSON.stringify(Object.entries(about).sort(([a], [b]) => (a < b ? -1 : 1)))}`;
    let r = rows.get(id);
    if (!r) {
      r = { id, labelKey: `ui-impact-row-${stem.replace(/^impact-/, "")}`, labelArgs: about, section: sectionOf(l), at: HORIZONS.map(() => null), lead: false };
      rows.set(id, r);
    }
    const h = HORIZONS.indexOf(l.horizon_months as (typeof HORIZONS)[number]);
    if (h >= 0) r.at[h] = l;
    if (l.lead) r.lead = true;
    // A row that is a trade-off at any horizon is read with the trade-offs.
    if (l.tradeoff && r.section !== "approval") r.section = "tradeoff";
  }
  return [...rows.values()];
}

/** The rows of one section, in the engine's order. */
export function rowsIn(rows: readonly ImpactRow[], s: Section): ImpactRow[] {
  return rows.filter((r) => r.section === s);
}

/** The lines at one horizon, by their own section there, in the engine's order (the sheet's sentences). */
export function linesAt(v: Pick<ImpactView, "lines">, months: number): Record<Section, ImpactLine[]> {
  const out: Record<Section, ImpactLine[]> = { own: [], reach: [], tradeoff: [], approval: [] };
  for (const r of impactRows(v)) {
    const l = r.at[HORIZONS.indexOf(months as (typeof HORIZONS)[number])];
    if (l) out[sectionOf(l)].push(l);
  }
  return out;
}

/** Whether a horizon falls before the next election (the engine marks each line). */
export function inTime(v: Pick<ImpactView, "lines">, months: number): boolean {
  return v.lines.some((l) => l.horizon_months === months && l.in_time);
}

/** The bill-impact layer's choice for a bill, if the engine serves one. */
export function billOption(view: TownMapLayersView | null, bill: number): TownShadeOptionView | null {
  const l = view?.layers.find((x) => x.source === "bill_impact");
  if (!l || l.data.kind !== "shaded") return null;
  return l.data.options.find((o) => o.id === String(bill)) ?? null;
}

export type LayerHood = TownMapLayersView["hoods"][number];

/** The neighbourhoods in each of a choice's classes, the scale's top first (most gain to most loss); empty classes left out. */
export function whereByClass(view: Pick<TownMapLayersView, "hoods">, o: TownShadeOptionView): { cls: number; labelKey: string | null; hoods: LayerHood[] }[] {
  const out: { cls: number; labelKey: string | null; hoods: LayerHood[] }[] = [];
  for (let cls = o.bins.length - 1; cls >= 0; cls--) {
    const hoods = view.hoods.filter((_, i) => o.cells[i]?.class === cls);
    if (hoods.length > 0) out.push({ cls, labelKey: o.bins[cls]?.label_key ?? null, hoods });
  }
  return out;
}
