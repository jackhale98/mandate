import { useEffect, useMemo, useRef, type CSSProperties } from "react";
import { useGame } from "../../state/gameStore";
import { useSheetClose } from "../useSheetClose";
import { WhyBars } from "../ElectionCharts";
import type { FactorView } from "../../engine/protocol/FactorView";
import type { AccountView } from "../../engine/protocol/AccountView";
import { ClaimLines } from "../BillCard";
import { cellText } from "../impact/ImpactSheet";
import { layoutWhy, type RootKind } from "./whyModel";
import { useWhy, type WhyFactors } from "./whyStore";
import "./why.css";

/** A mark before each kind of start (decoration: the line says what it is). */
const ROOT_MARK: Record<RootKind, string> = {
  player: "⚑",
  actor: "☺",
  process: "⚙",
  pressure: "⚖",
  exogenous: "☁",
  history: "⌛",
  forgotten: "…",
  unknown: "?",
};

/**
 * "Why?" (the causal spine, DEC-108): what led to an outcome, as the engine
 * recorded it. The event asked about is at the top; under it each earlier
 * step in one sentence with its date, joined by how it led on, and under a
 * step what it names as a start (the player's own act, someone's choice, a
 * standing rule, a pressure, an outside shock). A line at the top says when
 * something the player did is behind it. For a race the engine's factor
 * decomposition is shown beside the chain, as the result gave it. The panel
 * lays out the engine's answer and computes nothing.
 */
export function WhyPanel() {
  const tr = useGame((s) => s.tr);
  const w = useWhy((s) => s.open);
  const close = useWhy((s) => s.close);
  const further = useWhy((s) => s.further);
  const [closing, requestClose, sheetRef] = useSheetClose(close);
  const title = useRef<HTMLHeadingElement>(null);
  const event = w?.event ?? null;
  // The keyboard goes to the panel when it opens (and comes back to the control on close); nothing holds it there.
  useEffect(() => {
    if (event !== null) title.current?.focus({ preventScroll: true });
  }, [event]);
  // The panel goes with the game screen.
  useEffect(() => () => useWhy.setState({ open: null }), []);
  const view = w?.view ?? null;
  const layout = useMemo(() => (view ? layoutWhy(tr, view) : null), [tr, view]);
  if (!w) return null;
  // A race's factors: as the result card gave them, else the engine's for the result event (asked from a recap, a
  // skip's summary or the record: playtest of 2026-12-15, "You won" cited only the calendar).
  const factors: WhyFactors | null = w.factors ?? (view?.race ? { factors: view.race.factors, sign: view.race.sign < 0 ? -1 : 1 } : null);
  // On a wide screen it sits beside what it was opened from, so that list stays in view (./whyModel `placeWhy`).
  const place = w.place;
  const cls = ["sheet", "why-sheet", `why-at-${place.at}`, place.at === "start" && place.shift ? "why-shift" : "", closing ? "sheet-closing" : ""].filter(Boolean).join(" ");
  const style = place.at === "beside" ? ({ "--why-left": `${place.left}px` } as CSSProperties) : undefined;
  return (
    <>
      <div className={closing ? "sheet-scrim why-scrim sheet-closing" : "sheet-scrim why-scrim"} onClick={requestClose} aria-hidden="true" />
      <aside ref={sheetRef} className={cls} style={style} aria-labelledby="why-title" data-testid="why-panel" data-event={w.event} data-place={place.at}>
        <div className="sheet-head">
          <h2 id="why-title" ref={title} tabIndex={-1} className="why-title">
            {tr.t("ui-why-title")}
          </h2>
          <button type="button" className="btn btn-ghost" onClick={requestClose} aria-label={tr.t("ui-close")}>
            ✕
          </button>
        </div>
        <div className="sheet-body" aria-busy={w.busy}>
          {!layout && w.busy && (
            <p className="muted" role="status">
              {tr.t("ui-why-loading")}
            </p>
          )}
          {w.gone && (
            <p className="note" role="status" data-testid="why-gone">
              {tr.t("ui-why-gone")}
            </p>
          )}
          {layout?.player && (
            <p className="why-player" data-testid="why-player">
              <strong>{tr.t("ui-why-player")}</strong> {layout.player.text}
              {layout.player.date && <span className="muted small"> · {layout.player.date}</span>}
            </p>
          )}
          {layout && (
            <ol className="why-chain" aria-label={tr.t("ui-why-chain")} data-testid="why-chain">
              {layout.rows.map((r) => (
                <li key={r.id} className="why-step" data-testid="why-step" data-depth={r.depth}>
                  {r.join !== null && (
                    <p className="why-join" data-testid="why-join">
                      {r.from !== null && <span className="why-from">{tr.t("ui-why-branch", { step: r.from })} </span>}
                      {r.join}
                    </p>
                  )}
                  <div className="why-card">
                    <time className="muted small">{r.date}</time>
                    <p className="why-text">{r.text}</p>
                    {r.roots.length > 0 && (
                      <ul className="why-roots">
                        {r.roots.map((x) => (
                          <li key={x.text} className={`why-root why-root-${x.kind}`} data-testid="why-root" data-kind={x.kind}>
                            <span className="why-mark" aria-hidden="true">
                              {ROOT_MARK[x.kind]}
                            </span>
                            <span>{x.text}</span>
                          </li>
                        ))}
                      </ul>
                    )}
                  </div>
                </li>
              ))}
            </ol>
          )}
          {layout?.more && (
            <div className="why-more" data-testid="why-more">
              <p className="muted small">{tr.t("ui-why-more")}</p>
              {layout.further && (
                <button type="button" className="btn btn-sm" disabled={w.busy} onClick={() => void further()} data-testid="why-further">
                  {tr.t("ui-why-further")}
                </button>
              )}
            </div>
          )}
          {layout && view && view.decided && view.decided.length > 0 && (
            <section className="card" data-testid="why-decided">
              <h3 className="sub">{tr.t("ui-why-decided")}</h3>
              <ul className="plain-list small">
                {view.decided.map((d, i) => (
                  <li key={i} data-key={d.key}>
                    {tr.t(d.key, d.args)}
                  </li>
                ))}
              </ul>
            </section>
          )}
          {layout && factors && factors.factors.length > 0 && <Factors f={factors} />}
          {layout && view?.account && <Account a={view.account} />}
        </div>
      </aside>
    </>
  );
}

/** What moved the votes: the engine's decomposition of the race, as its result card shows it. */
function Factors({ f }: { f: WhyFactors }) {
  const tr = useGame((s) => s.tr);
  const factors: FactorView[] = f.factors;
  return (
    <section className="card" data-testid="why-factors">
      <h3 className="sub">{tr.t("ui-why-result")}</h3>
      <p className="hint">{tr.t(f.sign < 0 ? "ui-why-lost-help" : "ui-why-result-help")}</p>
      <WhyBars factors={factors} sign={f.sign} />
    </section>
  );
}

/** A law's account beside its chain (DEC-111 §3, §6): what the bill said at enactment, at the horizon nearest its
 *  age, beside what its ledger holds now; why the two differ; and the claims made on it, scored. The engine's figures,
 *  sized as the player knows them; nothing is computed here. */
function Account({ a }: { a: AccountView }) {
  const tr = useGame((s) => s.tr);
  return (
    <section className="card why-account" data-testid="why-account">
      <h3 className="sub">{tr.t("account-heading")}</h3>
      <p className="small">
        <strong>{tr.event(a.name_key, a.args)}</strong>
      </p>
      <p className="hint">{tr.t("account-in-force", { months: a.months, horizon: a.horizon_months })}</p>
      {a.rows.length > 0 && (
        <table className="why-account-table" data-testid="why-account-table">
          <thead>
            <tr>
              <th scope="col">
                <span className="visually-hidden">{tr.t("ui-impact-table-what")}</span>
              </th>
              <th scope="col">{tr.t("account-then")}</th>
              <th scope="col">{tr.t("account-now")}</th>
            </tr>
          </thead>
          <tbody>
            {a.rows.map((r, i) => (
              <tr key={i} data-kind={r.kind}>
                <th scope="row">{tr.event(r.label_key, r.label_args)}</th>
                <td>{cellText(tr, r.then)}</td>
                <td>
                  {cellText(tr, r.now)} <span className="muted">· {tr.t(`account-${r.kind}`)}</span>
                </td>
              </tr>
            ))}
          </tbody>
        </table>
      )}
      {a.gaps.length > 0 && (
        <ul className="plain small" data-testid="why-account-gaps">
          {a.gaps.map((g, i) => (
            <li key={i}>{tr.event(g.key, g.args)}</li>
          ))}
        </ul>
      )}
      <p className="small muted">
        {tr.t(`impact-sure-${a.sureness}`)} {tr.event(a.source.key, a.source.args)}
      </p>
      <ClaimLines claims={a.claims} />
    </section>
  );
}
