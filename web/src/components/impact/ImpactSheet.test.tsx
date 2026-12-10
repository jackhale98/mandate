/// <reference types="node" />
// A bill's full impact sheet (DEC-111, IMPACT_ESTIMATE §6, task 5) against a
// bill as the engine sends it (fixtures/proposal/bill.json, written by
// crates/mandate-wasm/tests/proposal_sheet.rs) and the town map layers view
// (townmap/fixture.ts). Walking mode reads one horizon at a time as the
// engine's sentences; quick mode lays every line out as tables. Every line the
// engine sends is shown once per horizon, in its order; nothing is computed,
// and no raw key or placeholder reaches the screen.
import { act, fireEvent, render, screen, waitFor, within } from "@testing-library/react";
import { readFileSync } from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";
import type { BillView } from "../../engine/protocol/BillView";
import type { ImpactView } from "../../engine/protocol/ImpactView";
import type { OfficeView } from "../../engine/protocol/OfficeView";
import { englishTranslator } from "../../i18n/englishLocale";
import { useGame } from "../../state/gameStore";
import { BillCard, ImpactLines, impactLine } from "../BillCard";
import { layersView } from "../townmap/fixture";
import { clearRequestedLayer, requestedLayer } from "../townmap/layerModel";
import { ImpactSheet, cellText } from "./ImpactSheet";
import { HORIZONS, SECTIONS, aboutArgs, impactRows, linesAt, rowsIn, sectionOf, stemOf, whereByClass } from "./impactModel";
import { useImpactSheet } from "./impactSheetStore";

const request = vi.fn();
vi.mock("../../engine/client", async (original) => ({
  ...(await original<typeof import("../../engine/client")>()),
  engine: () => ({ request }),
}));

const dir = path.join(path.dirname(fileURLToPath(import.meta.url)), "../fixtures/proposal");
const engineBill = JSON.parse(readFileSync(path.join(dir, "bill.json"), "utf8")) as BillView;
const tr = englishTranslator();
// The fixture's bill, under the id the layers fixture has a choice for.
const bill: BillView = { ...engineBill, id: 41 };
const impact = bill.impact as ImpactView;

function office(bills: BillView[]): OfficeView {
  return { bills, catalog: [], town: { wards: [], neighborhoods: [] } } as unknown as OfficeView;
}

/** Nothing the engine named is shown raw. */
function expectWords(el: HTMLElement) {
  expect(el.textContent ?? "").not.toMatch(/⟦|\{\s*\$|\bimpact-|\bui-|town-map-|policy-/);
}

beforeEach(() => {
  request.mockReset();
  request.mockResolvedValue({ kind: "town_map_layers", payload: layersView });
  useImpactSheet.setState({ bill: null });
  useGame.setState({ tr, office: office([bill]), quickMode: false });
});

describe("the sheet's model (pure)", () => {
  it("has the engine's lines at three horizons, and groups each outcome into one row", () => {
    expect(impact.lines.length).toBeGreaterThan(HORIZONS.length);
    const rows = impactRows(impact);
    // Every line lands in exactly one row, at its own horizon.
    let placed = 0;
    for (const r of rows) for (const l of r.at) if (l) placed++;
    expect(placed).toBe(impact.lines.length);
    for (const l of impact.lines) {
      const r = rows.find((x) => x.at.includes(l));
      expect(r, l.key).toBeDefined();
      expect(r?.at[HORIZONS.indexOf(l.horizon_months as 12 | 36 | 60)]).toBe(l);
      expect(r?.labelKey).toBe(`ui-impact-row-${stemOf(l).replace(/^impact-/, "")}`);
      expect(r?.labelArgs).toEqual(aboutArgs(l));
    }
    // The card's lines lead, as the engine sorts them.
    expect(rows[0]?.lead).toBe(true);
  });

  it("puts each line at a horizon under its own section there", () => {
    for (const m of HORIZONS) {
      const at = linesAt(impact, m);
      const all = Object.values(at).flat();
      expect(all.length).toBe(impact.lines.filter((l) => l.horizon_months === m).length);
      for (const [s, ls] of Object.entries(at)) for (const l of ls) expect(sectionOf(l)).toBe(s);
    }
  });

  it("names every row and cell in words", () => {
    for (const r of impactRows(impact)) {
      expect(tr.event(r.labelKey, r.labelArgs)).not.toMatch(/⟦|\{\s*\$/);
      for (const l of r.at) expect(cellText(tr, l)).not.toMatch(/⟦|\{\s*\$/);
    }
    const l = impact.lines[0];
    if (!l) throw new Error("no line");
    expect(cellText(tr, { ...l, form: "range", direction: "up", lo: 110, hi: 190, unit: "count" })).toBe("up 110 to 190");
    expect(cellText(tr, { ...l, form: "about", direction: "down", lo: 2, hi: null, unit: "percent" })).toBe("down about 2%");
    expect(cellText(tr, { ...l, form: "words", direction: "flat", lo: null, hi: null })).toBe("no clear change");
    expect(cellText(tr, { ...l, form: "exact", direction: "up", lo: 580, hi: null, unit: "count" })).toBe("580");
    expect(cellText(tr, null)).toBe("—");
  });

  it("lists the neighbourhoods of each class, most gain first, empty classes left out", () => {
    const l = layersView.layers.find((x) => x.source === "bill_impact");
    if (l?.data.kind !== "shaded") throw new Error("fixture");
    const o = l.data.options[0];
    if (!o) throw new Error("fixture");
    expect(whereByClass(layersView, o).map((w) => [w.labelKey, w.hoods.map((h) => h.id)])).toEqual([
      ["town-map-impact-gains-much", [10]],
      ["town-map-impact-even", [11]],
      ["town-map-impact-loses", [12]],
    ]);
  });
});

describe("the full sheet", () => {
  it("opens from a bill's card, on the card's horizon, with every line there as the engine's sentence", async () => {
    render(
      <>
        <BillCard bill={bill} template={undefined} town={{ wards: [], neighborhoods: [] } as never} />
        <ImpactSheet />
      </>,
    );
    fireEvent.click(screen.getByTestId("impact-open"));
    const sheet = await screen.findByTestId("impact-sheet");
    expect(sheet).toHaveAttribute("data-mode", "sentences");
    expect(within(sheet).getByRole("heading", { level: 2 })).toHaveTextContent(/\S/);
    const tabs = within(sheet).getAllByRole("tab");
    expect(tabs.map((t) => t.getAttribute("data-months"))).toEqual(["12", "36", "60"]);
    const chosen = tabs.find((t) => t.getAttribute("aria-selected") === "true");
    expect(chosen).toHaveAttribute("data-months", String(impact.horizon_months));
    const panel = within(sheet).getByTestId("impact-horizon-panel");
    const want = impact.lines.filter((l) => l.horizon_months === impact.horizon_months).map((l) => impactLine(tr, l));
    const got = [...panel.querySelectorAll("li")].map((li) => li.textContent);
    expect(got.slice().sort()).toEqual(want.slice().sort());
    // Another horizon from the keyboard: its own lines.
    act(() => (chosen as HTMLElement).focus());
    fireEvent.keyDown(chosen as HTMLElement, { key: "End" });
    expect(within(sheet).getByTestId("impact-horizon-panel")).toHaveAttribute("data-months", "60");
    const at60 = impact.lines.filter((l) => l.horizon_months === 60).map((l) => impactLine(tr, l));
    expect([...within(sheet).getByTestId("impact-horizon-panel").querySelectorAll("li")].map((li) => li.textContent).sort()).toEqual(at60.sort());
    // Money, who, when: the engine's sentences.
    expect(within(sheet).getByTestId("impact-sheet-cost").textContent).toMatch(/^Costs .+ a year|^Costs nothing/);
    expect(within(sheet).getByTestId("impact-sheet-when")).toHaveTextContent(/estimate|figure/);
    // Where: the layer's reading, by class.
    const where = await within(sheet).findByTestId("impact-where-table");
    expect(where).toHaveTextContent("Gains a lot");
    expect(where).toHaveTextContent("Ashford town center");
    expect(where).toHaveTextContent("Loses");
    expect(where).toHaveTextContent("Riverside");
    expectWords(sheet);
  });

  it("is tables in quick mode: every line once, the three horizons side by side", async () => {
    useGame.setState({ quickMode: true });
    useImpactSheet.getState().open(41);
    render(<ImpactSheet />);
    const sheet = await screen.findByTestId("impact-sheet");
    expect(sheet).toHaveAttribute("data-mode", "tables");
    const table = within(sheet).getByTestId("impact-table");
    const heads = [...table.querySelectorAll("thead th")].map((th) => th.textContent ?? "");
    expect(heads.slice(1).map((h) => h.replace(/✓.*/, "").trim())).toEqual(["After a year", "After three years", "After five years"]);
    const rows = within(table).getAllByTestId("impact-row");
    expect(rows).toHaveLength(impactRows(impact).length);
    const inOrder = SECTIONS.flatMap((sec) => rowsIn(impactRows(impact), sec));
    for (const [i, r] of inOrder.entries()) {
      const cells = [...(rows[i] as HTMLElement).querySelectorAll("td")].map((td) => td.textContent);
      expect(cells).toEqual(r.at.map((l) => cellText(tr, l)));
    }
    expect(within(sheet).getByTestId("impact-money-table")).toHaveTextContent("Yearly cost");
    await within(sheet).findByTestId("impact-where-table");
    expectWords(sheet);
  });

  it("shows the bill on the map: the layer and this bill are asked for, and the map opens", async () => {
    const openMap = vi.fn();
    useGame.setState({ openMap } as never);
    useImpactSheet.getState().open(41);
    render(<ImpactSheet />);
    fireEvent.click(await screen.findByTestId("impact-show-map"));
    expect(requestedLayer()).toEqual({ key: "bill_impact", param: "41" });
    expect(openMap).toHaveBeenCalledWith("town");
    await waitFor(() => expect(screen.queryByTestId("impact-sheet")).toBeNull());
    clearRequestedLayer();
  });

  it("says so when the map has no reading for the bill", async () => {
    useGame.setState({ office: office([{ ...bill, id: 7 }]) });
    useImpactSheet.getState().open(7);
    render(<ImpactSheet />);
    const where = await screen.findByTestId("impact-where");
    await waitFor(() => expect(where).toHaveTextContent("The map has no figures for this bill."));
  });

  it("offers no full sheet where there is no bill to open it on", () => {
    render(<ImpactLines impact={impact} />);
    expect(screen.queryByTestId("impact-open")).toBeNull();
  });
});
