// A bill's full impact sheet (DEC-111; IMPACT_ESTIMATE §6 and §10 task 5):
// every outcome the engine estimates at one, three and five years, the money,
// who gains and who loses, where (the bill-impact layer's reading of each
// neighbourhood, with "Show on the map"), and when and how sure. Opened from a
// bill's card ("See it in full") or the chamber's whip count.
//
// Walking mode reads one horizon at a time as sentences, the card's horizon
// first; quick mode (and the List view's habit) lays the same lines out as
// tables, the three horizons side by side (IMPACT_ESTIMATE §6: "Quick mode and
// the List view show ... the sheet as tables"). The sheet's own switch flips
// between the two for this sheet, as a scene's does (EXCHANGE_SCENES §7.3). Either way every figure is
// the engine's, already rounded: nothing here computes, ranks or drops a line
// (DEC-054). Sizes are shown as the view sends them, at the level it labels
// them (DEC-091; the knowledge gating of task 4 is the engine's to add).
import { useEffect, useId, useRef, useState, type KeyboardEvent } from "react";
import { engine, expectKind } from "../../engine/client";
import type { BillView } from "../../engine/protocol/BillView";
import type { ImpactLine } from "../../engine/protocol/ImpactLine";
import type { ImpactView } from "../../engine/protocol/ImpactView";
import type { TownMapLayersView } from "../../engine/protocol/TownMapLayersView";
import type { Translator } from "../../i18n/fluent";
import { formatMoney } from "../../i18n/format";
import { useGame } from "../../state/gameStore";
import { costText, impactLine, impactSize, roomText, whenText } from "../BillCard";
import { billName } from "../proposal/ProposalSheet";
import { hoodName, isLoss, requestLayer, shadeColours } from "../townmap/layerModel";
import { useSheetClose } from "../useSheetClose";
import { HORIZONS, HORIZON_KEYS, SECTIONS, billOption, impactRows, inTime, linesAt, rowsIn, whereByClass, type ImpactRow, type Section } from "./impactModel";
import { useImpactSheet } from "./impactSheetStore";
import "./impactSheet.css";

const SECTION_KEYS: Record<Section, string> = {
  own: "ui-impact-sec-own",
  reach: "ui-impact-sec-reach",
  tradeoff: "ui-impact-sec-tradeoff",
  approval: "ui-impact-sec-approval",
};

/** A line's size in a table cell: the engine's direction and form in words, its sizes formatted with their unit. */
export function cellText(tr: Translator, l: ImpactLine | null): string {
  if (!l) return tr.t("ui-impact-cell-none");
  const size = (v: number | null) => {
    if (v === null) return "";
    if (l.unit === "percent") return tr.t("ui-impact-pct", { n: impactSize(v, l.unit) });
    if (l.unit === "points") return tr.t("ui-impact-points", { n: impactSize(v, l.unit) });
    return impactSize(v, l.unit);
  };
  return tr.t("ui-impact-cell", { form: l.form, direction: l.direction, lo: size(l.lo), hi: size(l.hi) });
}

/** A row's name: its key with the line's arguments (a sector or a class), keys among them rendered first. */
export function rowName(tr: Translator, r: ImpactRow): string {
  return tr.event(r.labelKey, r.labelArgs);
}

// --- Walking mode: one horizon at a time, as sentences ------------------------------------

function Horizons({ impact }: { impact: ImpactView }) {
  const tr = useGame((s) => s.tr);
  const id = useId();
  const [months, setMonths] = useState(impact.horizon_months);
  const tabs = useRef<(HTMLButtonElement | null)[]>([]);
  const at = linesAt(impact, months);
  const any = SECTIONS.some((s) => at[s].length > 0);
  const onKey = (e: KeyboardEvent, i: number) => {
    const to = e.key === "ArrowRight" ? i + 1 : e.key === "ArrowLeft" ? i - 1 : e.key === "Home" ? 0 : e.key === "End" ? HORIZONS.length - 1 : null;
    if (to === null) return;
    e.preventDefault();
    const n = (to + HORIZONS.length) % HORIZONS.length;
    setMonths(HORIZONS[n] as number);
    tabs.current[n]?.focus();
  };
  return (
    <section className="is-sec" aria-labelledby={`${id}-h`}>
      <h3 id={`${id}-h`} className="sub">
        {tr.t("impact-heading")}
      </h3>
      <div className="is-tabs" role="tablist" aria-label={tr.t("ui-impact-horizons")}>
        {HORIZONS.map((m, i) => (
          <button
            key={m}
            ref={(el) => {
              tabs.current[i] = el;
            }}
            type="button"
            role="tab"
            id={`${id}-t${m}`}
            aria-selected={m === months}
            aria-controls={`${id}-p`}
            tabIndex={m === months ? 0 : -1}
            className={m === months ? "is-tab on" : "is-tab"}
            onClick={() => setMonths(m)}
            onKeyDown={(e) => onKey(e, i)}
            data-testid="impact-horizon-tab"
            data-months={m}
            data-in-time={inTime(impact, m) ? "true" : "false"}
          >
            {tr.t(HORIZON_KEYS[m] as string)}
            {inTime(impact, m) && <span className="is-tab-mark">✓ {tr.t("ui-impact-in-time-mark")}</span>}
          </button>
        ))}
      </div>
      <div id={`${id}-p`} role="tabpanel" aria-labelledby={`${id}-t${months}`} className="is-panel" data-testid="impact-horizon-panel" data-months={months}>
        {!any && <p className="muted small">{tr.t("ui-impact-none-here")}</p>}
        {SECTIONS.map((s) =>
          at[s].length === 0 ? null : (
            <div key={s} className={`is-group is-group-${s}`} data-section={s}>
              <h4 className="is-group-title">{tr.t(SECTION_KEYS[s])}</h4>
              <ul className="plain is-lines">
                {at[s].map((l, i) => (
                  <li key={i} className={l.lead ? "is-line is-lead" : "is-line"}>
                    {impactLine(tr, l)}
                  </li>
                ))}
              </ul>
            </div>
          ),
        )}
      </div>
    </section>
  );
}

// --- Quick mode: the same lines as a table, the horizons side by side ---------------------

function OutcomeTable({ impact }: { impact: ImpactView }) {
  const tr = useGame((s) => s.tr);
  const rows = impactRows(impact);
  return (
    <section className="is-sec">
      <h3 className="sub">{tr.t("impact-heading")}</h3>
      <table className="is-table is-outcomes" data-testid="impact-table">
        <caption className="visually-hidden">{tr.t("ui-impact-table-caption")}</caption>
        <thead>
          <tr>
            <th scope="col">{tr.t("ui-impact-table-what")}</th>
            {HORIZONS.map((m) => (
              <th key={m} scope="col" data-in-time={inTime(impact, m) ? "true" : "false"}>
                {tr.t(HORIZON_KEYS[m] as string)}
                {inTime(impact, m) && <span className="is-col-mark">✓ {tr.t("ui-impact-in-time-mark")}</span>}
              </th>
            ))}
          </tr>
        </thead>
        {SECTIONS.map((s) => {
          const these = rowsIn(rows, s);
          if (these.length === 0) return null;
          return (
            <tbody key={s} data-section={s}>
              <tr className="is-rowgroup">
                <th scope="rowgroup" colSpan={HORIZONS.length + 1}>
                  {tr.t(SECTION_KEYS[s])}
                </th>
              </tr>
              {these.map((r) => (
                <tr key={r.id} className={r.lead ? "is-lead" : undefined} data-testid="impact-row">
                  <th scope="row">{rowName(tr, r)}</th>
                  {r.at.map((l, i) => (
                    <td key={i}>{cellText(tr, l)}</td>
                  ))}
                </tr>
              ))}
            </tbody>
          );
        })}
      </table>
    </section>
  );
}

function MoneyTable({ impact }: { impact: ImpactView }) {
  const tr = useGame((s) => s.tr);
  const c = impact.cost;
  const pct = (n: number) => tr.t("ui-impact-pct", { n });
  const rows: [string, string][] = [
    ["ui-impact-money-yearly", c.yearly > 0 ? formatMoney(c.yearly) : tr.t("impact-cost-none")],
    ...(c.yearly > 0 ? ([["ui-impact-money-share", pct(c.budget_pct)]] as [string, string][]) : []),
    ...(c.raised > 0 ? ([["ui-impact-money-raised", formatMoney(c.raised)]] as [string, string][]) : []),
    ...(c.paid_key ? ([["ui-impact-money-paid", tr.t(c.paid_key, { funded: c.funded_later_pct, borrowed: c.borrowed_pct })]] as [string, string][]) : []),
    ...(c.room ? ([["ui-impact-money-first", pct(c.room.funded_pct)]] as [string, string][]) : []),
    ...(c.yearly > 0 ? ([["ui-impact-money-later", pct(c.funded_later_pct)]] as [string, string][]) : []),
    ...(c.borrowed_pct > 0 ? ([["ui-impact-money-borrowed", pct(c.borrowed_pct)]] as [string, string][]) : []),
  ];
  const room = roomText(tr, c);
  return (
    <section className="is-sec">
      <h3 className="sub">{tr.t("ui-impact-sec-money")}</h3>
      <table className="is-table is-pairs" data-testid="impact-money-table">
        <caption className="visually-hidden">{tr.t("ui-impact-money-caption")}</caption>
        <tbody>
          {rows.map(([k, v]) => (
            <tr key={k}>
              <th scope="row">{tr.t(k)}</th>
              <td>{v}</td>
            </tr>
          ))}
        </tbody>
      </table>
      {room && <p className="small">{room}</p>}
    </section>
  );
}

// --- Both modes -----------------------------------------------------------------------------

function Money({ impact }: { impact: ImpactView }) {
  const tr = useGame((s) => s.tr);
  const room = roomText(tr, impact.cost);
  return (
    <section className="is-sec">
      <h3 className="sub">{tr.t("ui-impact-sec-money")}</h3>
      <p className="small" data-testid="impact-sheet-cost">
        {costText(tr, impact.cost)}
      </p>
      {room && <p className="small">{room}</p>}
    </section>
  );
}

function Who({ impact }: { impact: ImpactView }) {
  const tr = useGame((s) => s.tr);
  if (impact.groups.length === 0) return null;
  return (
    <section className="is-sec">
      <h3 className="sub">{tr.t("ui-impact-sec-who")}</h3>
      <ul className="plain is-lines" data-testid="impact-sheet-groups">
        {impact.groups.map((g) => (
          <li key={g.key}>{tr.t(g.key)}</li>
        ))}
      </ul>
    </section>
  );
}

/** Where: each neighbourhood by what people there would feel from it (the map layer's reading), and the way to the map. */
function Where({ bill, layers, onMap }: { bill: number; layers: TownMapLayersView | null | "none"; onMap: () => void }) {
  const tr = useGame((s) => s.tr);
  const option = layers === null || layers === "none" ? null : billOption(layers, bill);
  const colours = option ? shadeColours(option) : [];
  return (
    <section className="is-sec" data-testid="impact-where">
      <h3 className="sub">{tr.t("ui-impact-sec-where")}</h3>
      {layers === null ? (
        <p className="muted small">{tr.t("ui-impact-where-loading")}</p>
      ) : !option || layers === "none" ? (
        <p className="muted small">{tr.t("ui-impact-where-none")}</p>
      ) : (
        <>
          <table className="is-table is-pairs is-where" data-testid="impact-where-table">
            <caption className="visually-hidden">{tr.t("ui-impact-where-caption")}</caption>
            <thead>
              <tr>
                <th scope="col">{tr.t("ui-impact-where-class")}</th>
                <th scope="col">{tr.t("ui-impact-where-hoods")}</th>
              </tr>
            </thead>
            <tbody>
              {whereByClass(layers, option).map((w) => (
                <tr key={w.cls} data-class={w.cls}>
                  <th scope="row">
                    <span className={isLoss(option, w.cls) ? "is-swatch is-loss" : "is-swatch"} style={{ backgroundColor: colours[w.cls] }} aria-hidden="true" />
                    {w.labelKey ? tr.t(w.labelKey) : ""}
                  </th>
                  <td>{w.hoods.map((h) => hoodName(tr, h)).join(", ")}</td>
                </tr>
              ))}
            </tbody>
          </table>
          <p className="muted small">
            {tr.t("town-map-layer-bill-impact-unit")}
            {option.note && <> · {tr.event(option.note.key, option.note.args)}</>}
          </p>
        </>
      )}
      <button type="button" className="btn btn-sm is-map" onClick={onMap} data-testid="impact-show-map">
        <span aria-hidden="true">🗺️ </span>
        {tr.t("ui-impact-show-map")}
      </button>
    </section>
  );
}

function When({ impact }: { impact: ImpactView }) {
  const tr = useGame((s) => s.tr);
  return (
    <section className="is-sec">
      <h3 className="sub">{tr.t("ui-impact-sec-when")}</h3>
      <ul className="plain is-lines" data-testid="impact-sheet-when">
        {whenText(tr, impact).map((t, i) => (
          <li key={i}>{t}</li>
        ))}
      </ul>
    </section>
  );
}

function Body({ bill, layers, tables, onMap }: { bill: BillView; layers: TownMapLayersView | null | "none"; tables: boolean; onMap: () => void }) {
  const tr = useGame((s) => s.tr);
  const impact = bill.impact;
  if (!impact) return <p className="muted">{tr.t("ui-impact-no-estimate")}</p>;
  return (
    <>
      {tables ? <OutcomeTable impact={impact} /> : <Horizons key={bill.id} impact={impact} />}
      {tables ? <MoneyTable impact={impact} /> : <Money impact={impact} />}
      <Who impact={impact} />
      <Where bill={bill.id} layers={layers} onMap={onMap} />
      <When impact={impact} />
    </>
  );
}

export function ImpactSheet() {
  const tr = useGame((s) => s.tr);
  const billId = useImpactSheet((s) => s.bill);
  const close = useImpactSheet((s) => s.close);
  const [closing, requestClose, sheetRef] = useSheetClose(close);
  const title = useRef<HTMLHeadingElement>(null);
  const office = useGame((s) => s.office);
  const pocket = useGame((s) => s.pocket);
  const quick = useGame((s) => s.quickMode);
  // Tables or sentences: quick mode's choice unless flipped on this sheet (back to it when another bill opens).
  const [flip, setFlip] = useState<{ bill: number; tables: boolean } | null>(null);
  const tables = flip !== null && flip.bill === billId ? flip.tables : quick;
  const runId = useGame((s) => s.run?.runId ?? null);
  // The map layer's reading of each neighbourhood: asked for when the sheet opens and after every command.
  const [layers, setLayers] = useState<TownMapLayersView | null | "none">(null);
  useEffect(() => {
    if (billId === null) return;
    let live = true;
    engine()
      .request({ kind: "query", payload: { type: "town_map_layers" } })
      .then((b) => live && setLayers(expectKind(b, "town_map_layers")))
      .catch(() => live && setLayers("none"));
    return () => {
      live = false;
    };
  }, [billId, pocket]);
  // Another run: the sheet belongs to the last one.
  const lastRun = useRef(runId);
  useEffect(() => {
    if (lastRun.current !== runId) useImpactSheet.getState().close();
    lastRun.current = runId;
  }, [runId]);
  // Opening moves the keyboard to the title (the store gives it back on close).
  useEffect(() => {
    if (billId === null) return;
    const raf = requestAnimationFrame(() => title.current?.focus());
    return () => cancelAnimationFrame(raf);
  }, [billId]);
  if (billId === null) return null;
  const bill = office?.bills.find((b) => b.id === billId) ?? null;
  // "Show on the map": the town map opens on this bill's layer (the sheet closes; the card stays under the map).
  const onMap = () => {
    requestLayer("bill_impact", String(billId));
    useImpactSheet.getState().close();
    useGame.getState().openMap("town");
  };
  const head = bill?.impact ? [tr.t("ui-impact-sheet"), bill.impact.at.name].filter(Boolean).join(" · ") : tr.t("ui-impact-sheet");
  return (
    <>
      <div className={closing ? "sheet-scrim impact-scrim sheet-closing" : "sheet-scrim impact-scrim"} onClick={requestClose} aria-hidden="true" />
      <aside ref={sheetRef} className={closing ? "sheet impact-sheet sheet-closing" : "sheet impact-sheet"} aria-labelledby="impact-sheet-title" data-testid="impact-sheet" data-bill={billId} data-mode={tables ? "tables" : "sentences"}>
        <div className="sheet-head">
          <div>
            <p className="muted small">{head}</p>
            <h2 id="impact-sheet-title" ref={title} tabIndex={-1}>
              {bill ? billName(tr, bill) : tr.t("ui-impact-sheet")}
            </h2>
          </div>
          <button type="button" className="btn btn-ghost" onClick={requestClose} aria-label={tr.t("ui-close")} data-testid="impact-sheet-close">
            ✕
          </button>
        </div>
        <div className="sheet-body is-body">
          {bill?.impact && (
            <button type="button" className={tables ? "btn btn-sm is-switch on" : "btn btn-sm btn-ghost is-switch"} aria-pressed={tables} onClick={() => setFlip({ bill: billId, tables: !tables })} data-testid="impact-sheet-tables">
              <span aria-hidden="true">☰ </span>
              {tr.t("ui-impact-as-tables")}
            </button>
          )}
          {bill ? <Body bill={bill} layers={layers} tables={tables} onMap={onMap} /> : <p className="muted">{tr.t("ui-impact-no-estimate")}</p>}
        </div>
      </aside>
    </>
  );
}
