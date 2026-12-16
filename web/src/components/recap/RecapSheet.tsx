// The night's recap, "While you were away" (M6 checklist): one sheet after the
// night's animation saying what happened overnight and why. Everything in it is
// the engine's (`QueryDto::Recap`): the items come ranked, most important
// first, with their reasons; the sheet only groups them, keeps the first few
// and lets a tap go to the bill, the person or the place (walking there).
import { useEffect, useRef, useState } from "react";
import { useGame } from "../../state/gameStore";
import { routeFor } from "../../state/routing";
import { formatDate, formatWhole } from "../../i18n/format";
import { useSheetClose } from "../useSheetClose";
import { capital } from "../DecisionSheet";
import { WhyButton } from "../why/WhyButton";
import type { RecapView } from "../../engine/protocol/RecapView";
import type { RecapItemView } from "../../engine/protocol/RecapItemView";
import type { RecapVoteView } from "../../engine/protocol/RecapVoteView";
import type { RecapChangeView } from "../../engine/protocol/RecapChangeView";
import type { RecapTargetDto } from "../../engine/protocol/RecapTargetDto";
import type { Translator } from "../../i18n/fluent";
import "./recap.css";

/** How many items show before "more" (the phone's first screen). */
export const RECAP_SHOWN = 6;

/** The items in their groups, each group where its first item stood (the engine's order). */
export function grouped(items: RecapItemView[], shown: number): { group: string; items: RecapItemView[] }[] {
  const out: { group: string; items: RecapItemView[] }[] = [];
  for (const item of items.slice(0, shown)) {
    const g = out.find((x) => x.group === item.group);
    if (g) g.items.push(item);
    else out.push({ group: item.group, items: [item] });
  }
  return out;
}

function partyColour(colour: number | null): string {
  return colour === null ? "var(--party-none)" : `var(--party-${colour % 3})`;
}

/** A vote's count by party: each bloc's line and how it split, and who crossed. */
function VoteDetail({ v, tr }: { v: RecapVoteView; tr: Translator }) {
  if (v.blocs.length === 0 && v.needed === null) return null;
  return (
    <div className="recap-vote" data-testid="recap-vote" data-policy={v.policy} data-how={v.how}>
      <p className="muted small">
        {tr.t("ui-recap-tally", { yes: v.yes, no: v.no })}
        {v.needed !== null && <> · {tr.t("ui-recap-needed", { n: v.needed })}</>}
      </p>
      {v.blocs.length > 0 && (
        <ul className="plain-list recap-blocs" data-testid="recap-blocs">
          {v.blocs.map((b) => (
            <li key={b.party ?? "none"} className="recap-bloc">
              <span className="recap-swatch" style={{ background: partyColour(b.colour) }} aria-hidden="true" />
              <span className="recap-bloc-name">{b.party === null ? tr.t("ui-recap-independents") : b.short || b.name}</span>
              <span className="recap-bloc-count">{tr.t("ui-recap-tally", { yes: b.yes, no: b.no })}</span>
              {b.party !== null && <span className="muted">{tr.t(`ui-recap-line-${b.line}`)}</span>}
            </li>
          ))}
        </ul>
      )}
      {v.crossed.length > 0 && (
        <p className="small" data-testid="recap-crossed">
          {tr.t("ui-recap-crossed", { names: v.crossed.map((m) => m.name).join(", ") })}
        </p>
      )}
    </div>
  );
}

function Item({ item, go, tr }: { item: RecapItemView; go: (to: RecapTargetDto) => void; tr: Translator }) {
  const text = capital(tr.event(item.text.key, item.text.args));
  const to = item.to;
  return (
    <li className="recap-item" data-testid="recap-item" data-group={item.group} data-key={item.text.key}>
      <p className="recap-line">
        {to ? (
          <button type="button" className="link-btn" data-testid="recap-go" data-to={to.type} onClick={() => go(to)}>
            {text}
          </button>
        ) : (
          <span>{text}</span>
        )}{" "}
        <WhyButton event={item.event} about={text} inline />
      </p>
      {item.why.length > 0 && (
        <ul className="plain-list recap-why small" data-testid="recap-why">
          {item.why.map((w, i) => (
            <li key={i} data-key={w.key}>
              {capital(tr.event(w.key, w.args))}
            </li>
          ))}
        </ul>
      )}
      {item.vote && <VoteDetail v={item.vote} tr={tr} />}
    </li>
  );
}

/** A figure on its own scale: approval as signed net points (the Notebook's), the rest out of 100. */
function fig(figure: string, v: number): string {
  return figure.startsWith("approval") && v > 0 ? `+${formatWhole(v)}` : formatWhole(v);
}

function Change({ c, tr }: { c: RecapChangeView; tr: Translator }) {
  return (
    <li className="recap-change" data-testid="recap-change" data-figure={c.figure}>
      <span>
        {tr.t(c.label_key)}: {fig(c.figure, c.before)} → <strong>{fig(c.figure, c.after)}</strong>{" "}
        <span className="muted small" data-testid="recap-scale">
          ({tr.t(c.scale_key)})
        </span>
      </span>
      {c.reasons.length > 0 && (
        <ul className="plain-list recap-why small">
          {c.reasons.map((w, i) => (
            <li key={i} data-key={w.key}>
              {capital(tr.event(w.key, w.args))}
            </li>
          ))}
        </ul>
      )}
    </li>
  );
}

/** The recap's body (the sheet, and the newspaper's front). */
export function RecapBody({ r, go, onNight }: { r: RecapView; go: (to: RecapTargetDto) => void; onNight?: (turn: number) => void }) {
  const tr = useGame((s) => s.tr);
  const [all, setAll] = useState(false);
  const shown = all ? r.items.length : RECAP_SHOWN;
  const hidden = r.items.length - Math.min(shown, r.items.length);
  const changed = r.changes.filter((c) => c.before !== c.after);
  const earlier = r.nights.filter((t) => t !== r.turn);
  return (
    <>
      {r.items.length === 0 && changed.length === 0 ? (
        <p className="muted" data-testid="recap-quiet">
          {tr.t("ui-recap-quiet")}
        </p>
      ) : (
        grouped(r.items, shown).map((g) => (
          <section key={g.group} className="recap-group" data-testid={`recap-group-${g.group}`}>
            <h3 className="sub">{tr.t(`ui-recap-group-${g.group}`)}</h3>
            <ul className="plain-list">
              {g.items.map((item, i) => (
                <Item key={i} item={item} go={go} tr={tr} />
              ))}
            </ul>
          </section>
        ))
      )}
      {(hidden > 0 || all) && r.items.length > RECAP_SHOWN && (
        <button type="button" className="btn btn-sm btn-ghost" data-testid="recap-more" onClick={() => setAll(!all)}>
          {all ? tr.t("ui-recap-less") : tr.t("ui-recap-more", { n: hidden })}
        </button>
      )}
      {changed.length > 0 && (
        <section className="recap-group" data-testid="recap-changes">
          <h3 className="sub">{tr.t("ui-recap-changes")}</h3>
          <ul className="plain-list">
            {changed.map((c) => (
              <Change key={c.figure} c={c} tr={tr} />
            ))}
          </ul>
        </section>
      )}
      {onNight && earlier.length > 0 && (
        <p className="recap-nights small">
          <span className="muted">{tr.t("ui-recap-earlier")}: </span>
          {earlier.map((t) => (
            <button key={t} type="button" className="link-btn link-btn-target" data-testid={`recap-night-${t}`} onClick={() => onNight(t)}>
              {tr.t("ui-recap-night", { turn: t })}
            </button>
          ))}
        </p>
      )}
    </>
  );
}

/** Going to what an item names: a bill where it is voted on, a person's sheet, a place (walking there). */
export function useRecapGo(before: () => void): (to: RecapTargetDto) => void {
  const visit = useGame((s) => s.visit);
  const openCharacter = useGame((s) => s.openCharacter);
  const openArc = useGame((s) => s.openArc);
  const openDecision = useGame((s) => s.openDecision);
  const openPocket = useGame((s) => s.openPocket);
  return (to) => {
    before();
    switch (to.type) {
      case "bill": {
        const route = routeFor(useGame.getState().pocket, { action: "vote", lateNight: false, neighborhood: null });
        if (route?.to) void visit(route.to.location);
        else openPocket("policies");
        return;
      }
      case "person":
        void openCharacter(to.character);
        return;
      case "place":
        void visit(to.location);
        return;
      case "arc":
        void openArc(to.run);
        return;
      case "decision":
        void openDecision(to.id);
        return;
    }
  };
}

/** The sheet: after a turn whose night held something, or opened from the paper or the Notebook. */
export function RecapSheet() {
  const tr = useGame((s) => s.tr);
  const r = useGame((s) => s.recap);
  const open = useGame((s) => s.recapOpen);
  const close = useGame((s) => s.closeRecap);
  const openRecap = useGame((s) => s.openRecap);
  const [closing, requestClose, sheetRef] = useSheetClose(close);
  const go = useRecapGo(close);
  if (!r || !open) return null;
  return (
    <>
      <div className={closing ? "sheet-scrim recap-scrim sheet-closing" : "sheet-scrim recap-scrim"} onClick={requestClose} aria-hidden="true" />
      <aside
        ref={sheetRef}
        className={closing ? "sheet story-sheet recap-sheet sheet-closing" : "sheet story-sheet recap-sheet"}
        aria-labelledby="recap-title"
        data-testid="recap"
        data-turn={r.turn}
      >
        <div className="sheet-head">
          <div>
            {r.outlet && <p className="recap-masthead">{tr.t("ui-recap-edition", { outlet: tr.t(r.outlet.name_key, { outlet_place: r.outlet.place }) })}</p>}
            <h2 id="recap-title">{tr.t("ui-recap-title")}</h2>
            <p className="muted small">{tr.t("ui-recap-span", { from: formatDate(tr, r.from), to: formatDate(tr, r.to) })}</p>
          </div>
          <button type="button" className="btn btn-ghost" onClick={requestClose} aria-label={tr.t("ui-close")}>
            ✕
          </button>
        </div>
        <div className="sheet-body">
          <RecapBody key={r.turn} r={r} go={go} onNight={(t) => void openRecap(t)} />
          <button type="button" className="btn btn-primary" onClick={requestClose} data-testid="recap-close">
            {tr.t("ui-recap-continue")}
          </button>
        </div>
      </aside>
    </>
  );
}

/** The latest recap, fetched once if the store has none yet (the paper and the Notebook). */
function useLatestRecap(): RecapView | null {
  const r = useGame((s) => s.recap);
  const load = useGame((s) => s.loadRecap);
  const asked = useRef(false);
  useEffect(() => {
    if (r === null && !asked.current) {
      asked.current = true;
      void load();
    }
  }, [r, load]);
  return r;
}

/** The newspaper's front (its home): last night's top lines, and the whole recap a tap away. */
export function RecapFront() {
  const tr = useGame((s) => s.tr);
  const openRecap = useGame((s) => s.openRecap);
  const r = useLatestRecap();
  if (!r) return null;
  const top = r.items.slice(0, 3);
  return (
    <section className="recap-front" data-testid="recap-front" data-turn={r.turn}>
      <h3 className="sub">{tr.t("ui-recap-front")}</h3>
      {top.length === 0 ? (
        <p className="muted small">{tr.t("ui-recap-quiet")}</p>
      ) : (
        <ul className="plain small">
          {top.map((item, i) => (
            <li key={i} data-key={item.text.key}>
              {capital(tr.event(item.text.key, item.text.args))}
            </li>
          ))}
        </ul>
      )}
      <button type="button" className="btn btn-sm" data-testid="recap-open" onClick={() => void openRecap(r.turn)}>
        {tr.t("ui-recap-open")}
      </button>
    </section>
  );
}

/** The Notebook's way back to it (Town tab). */
export function RecapLink() {
  const tr = useGame((s) => s.tr);
  const openRecap = useGame((s) => s.openRecap);
  const r = useLatestRecap();
  if (!r) return null;
  return (
    <button type="button" className="btn btn-sm" data-testid="notebook-recap" onClick={() => void openRecap(r.turn)}>
      {tr.t("ui-recap-open")}
    </button>
  );
}
