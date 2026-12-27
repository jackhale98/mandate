// Election night for someone on the ballot (DEC-121): the player's own race
// counted in parts, then the result with what the opponent says to their
// face, then a word from the player's party. The whole night's results wait
// behind it (../CampaignCards `ElectionNight`). The parts, the votes, who
// speaks and every line are the engine's (`ResultView.count`,
// `CampaignView.night`); this only shows them in order.
import { useEffect, useRef, useState } from "react";
import type { CampaignView } from "../../engine/protocol/CampaignView";
import type { ResultView } from "../../engine/protocol/ResultView";
import { formatWhole } from "../../i18n/format";
import { useGame } from "../../state/gameStore";
import { PartyChip, partyColour } from "../ElectionCharts";
import { roleText } from "../CharacterSheet";
import { useModalFocus } from "../modalFocus";
import { postTitle } from "../posts";
import { Portrait } from "../portrait/Portrait";
import { lookOf } from "../portrait/look";
import { StageTop, onChoiceKey, useTyped } from "./Stage";

interface Row {
  name: string;
  party: number | null;
  me: boolean;
  votes: number;
  share: number;
}

/** How many screens the night has before its results: each part of the count, then each person who speaks (at least the result itself). */
export function nightSteps(r: ResultView, c: CampaignView): number {
  return (r.count?.steps.length ?? 0) + Math.max(1, c.night.length);
}

export function NightStage({ r, c, onDone }: { r: ResultView; c: CampaignView; onDone: () => void }) {
  const tr = useGame((s) => s.tr);
  const [at, setAt] = useState(0);
  const box = useRef<HTMLDivElement>(null);
  const go = useRef<HTMLButtonElement>(null);
  const steps = r.count?.steps ?? [];
  const counting = at < steps.length ? steps[at] : undefined;
  const spoken = counting ? undefined : c.night[at - steps.length];
  const line = spoken ? tr.event(spoken.line.key, spoken.line.args) : null;
  const { typed, typing, finish } = useTyped(line);
  useModalFocus(box, true, go);
  const latest = useRef(onDone);
  useEffect(() => {
    latest.current = onDone;
  });
  useEffect(() => {
    const onKey = (e: KeyboardEvent) => {
      if (e.key !== "Escape" || e.defaultPrevented) return;
      e.preventDefault();
      latest.current();
    };
    document.addEventListener("keydown", onKey);
    return () => document.removeEventListener("keydown", onKey);
  }, []);

  // The rows keep the count's order to the end, so the bars move and the names do not.
  const order = r.count?.rows.map((w) => ({ name: w.name, me: w.is_player, party: w.party })) ?? r.candidates.map((x) => ({ name: x.name, me: x.is_player, party: x.party }));
  const rows: Row[] = order.map((o, i) => {
    const final = r.candidates.find((x) => x.name === o.name && x.is_player === o.me && x.party === o.party);
    return { ...o, votes: counting ? (counting.votes[i] ?? 0) : (final?.votes ?? 0), share: counting ? (counting.shares[i] ?? 0) : (final?.share ?? 0) };
  });
  const post = postTitle(tr, r.post);
  const outcome = c.seat_outcome;
  const next = () => (at + 1 < nightSteps(r, c) ? setAt(at + 1) : onDone());
  const advance = () => (typing ? finish() : next());
  const last = at === steps.length - 1;
  const them = c.night.find((n) => n.who === "opponent")?.person ?? null;
  const name = spoken ? spoken.person.name || tr.t(spoken.person.role_key) : null;
  const verdict = tr.t(r.player_won ? "ui-night-won" : "ui-night-lost", { post });
  const heading = counting ? tr.t("ui-night-counted", { pct: counting.counted }) : verdict;
  return (
    <div
      ref={box}
      className="scn-layer dlg-layer dlg-portrait mom-layer mom-modal"
      role="dialog"
      aria-modal="true"
      aria-labelledby="night-stage-title"
      data-testid="night-stage"
      data-phase={counting ? "count" : (spoken?.who ?? "result")}
      data-step={at}
    >
      {counting ? (
        // The two of them, waiting for it.
        <div className="scn-stage mom-stage" aria-hidden="true" onClick={next}>
          <div className="scn-stage-row mom-versus">
            <Portrait variant={0} player className="dlg-face scn-face" />
            {them && <Portrait variant={lookOf(them)} className="dlg-face scn-face mom-facing" />}
          </div>
        </div>
      ) : (
        <StageTop face={spoken?.person ?? null} said={line} typed={typed} onAdvance={advance} testId="night-bubble" />
      )}
      <div className="scn-box-wrap mom-box-wrap">
        <div className="dlg-plate dlg-frame">
          <p className="dlg-name" data-testid="night-plate">
            {name ?? tr.t("ui-election-night")}
          </p>
        </div>
        <section className="dlg-box dlg-frame scn-box">
          <header className="dlg-head">
            <p className="dlg-sub">{spoken?.person.name ? roleText(tr, spoken.person) : post}</p>
            <button type="button" className="dlg-close" onClick={onDone} aria-label={tr.t("ui-night-details")} data-testid="night-x">
              ✕
            </button>
          </header>
          <div className="dlg-body mom-body">
            <div aria-live="polite">
              <h2 id="night-stage-title" className="mom-title" data-testid="night-heading" data-won={counting ? undefined : r.player_won ? "1" : "0"}>
                {heading}
              </h2>
              <p className="mom-text" data-testid="night-status">
                {counting ? tr.event(counting.status.key, counting.status.args) : outcome && outcome.key !== "ui-seat-held" ? tr.t(outcome.key, { post: postTitle(tr, outcome.post), winner: outcome.winner ?? "" }) : null}
              </p>
              {line && <p className="visually-hidden">{name ? tr.t("ui-dlg-says", { name, line }) : line}</p>}
            </div>
            {spoken?.who !== "party" && (
              <ul className="mom-count" data-testid="night-count">
                {rows.map((w, i) => (
                  <li key={i} className={w.me ? "mom-count-row mom-count-me" : "mom-count-row"} data-player={w.me ? "1" : "0"}>
                    <span className="mom-count-name">
                      {w.me ? tr.t("ui-night-you", { name: w.name }) : w.name} <PartyChip parties={c.parties} party={w.party} />
                    </span>
                    <span className="mom-count-figure">{tr.t("ui-night-figure", { votes: formatWhole(w.votes), share: (w.share * 100).toFixed(1) })}</span>
                    <span className="mom-count-bar" aria-hidden="true">
                      <span style={{ width: `${Math.min(100, w.share * 100)}%`, background: partyColour(c.parties, w.party) }} />
                    </span>
                  </li>
                ))}
              </ul>
            )}
            <ul className="dlg-choices" onKeyDown={onChoiceKey}>
              <li className="dlg-item dlg-item-continue">
                <button ref={go} type="button" className="dlg-choice" onClick={advance} data-testid="night-next">
                  {tr.t(counting ? (last ? "ui-night-last" : "ui-night-more") : "ui-continue-game")}
                </button>
              </li>
              {counting && (
                <li className="dlg-item dlg-item-bye">
                  <button type="button" className="dlg-choice" onClick={() => setAt(steps.length)} data-testid="night-skip">
                    {tr.t("ui-night-skip")}
                  </button>
                </li>
              )}
            </ul>
          </div>
        </section>
      </div>
    </div>
  );
}
