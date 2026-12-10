// What the player believes (FALLIBLE_ANSWERS §4, §6.5; POWER_SHAPES §4): on
// who runs things, the rival's plans and gossip about a person, the engine's
// belief with its confidence word, and every claim heard beside it: who said
// it, how well placed they are to know, and when. Claims an action showed wrong
// are struck through with what showed it (never revealing the truth). The
// player never sees a number (§10.2): three words. Presentation only: the
// engine derives the belief, the confidence and the shape; the truth is never
// in these views.
import type { BeliefView } from "../../engine/protocol/BeliefView";
import type { ClaimSourceView } from "../../engine/protocol/ClaimSourceView";
import type { ConfidenceDto } from "../../engine/protocol/ConfidenceDto";
import type { HeardClaimView } from "../../engine/protocol/HeardClaimView";
import type { Translator } from "../../i18n/fluent";
import { useGame } from "../../state/gameStore";
import { roleText } from "../CharacterSheet";
import { personName } from "../Knowing";
import { shortDate } from "./rows";

/** The confidence in words ("One person says", "People agree", "You have seen it"). */
export function confidenceText(tr: Translator, c: ConfidenceDto): string {
  return tr.t(`confidence-${c}`);
}

/** The confidence word, as a small tag beside what it qualifies. */
export function ConfidenceWord({ c }: { c: ConfidenceDto }) {
  const tr = useGame((s) => s.tr);
  return (
    <span className={`belief-conf belief-conf-${c}`} data-testid="belief-confidence" data-confidence={c}>
      {confidenceText(tr, c)}
    </span>
  );
}

/** What a claim says ("Ada Hale", "Nobody runs things", "Will run for your seat in ward 3", "Owes Bo Lind"). */
export function claimText(tr: Translator, c: HeardClaimView): string {
  return tr.event(c.key, c.args);
}

/** Where a claim came from: who said it (their role, how well placed they are to know) or how it was learned, and when. */
export function sourceText(tr: Translator, s: ClaimSourceView): string {
  const what = s.person
    ? tr.t("ui-belief-said-by", { who: personName(tr, s.person.name), role: roleText(tr, s.person), closeness: s.closeness ? tr.t(`closeness-${s.closeness}`) : "" })
    : tr.event(s.key, s.args);
  return tr.t("ui-belief-said-on", { what, date: shortDate(tr, s.on) });
}

/** One claim: what it says with its confidence (or, refuted, struck through with what showed it), then its sources. */
function ClaimItem({ c }: { c: HeardClaimView }) {
  const tr = useGame((s) => s.tr);
  const text = claimText(tr, c);
  return (
    <li className="belief-claim" data-testid="belief-claim" data-believed={c.believed ? "true" : undefined} data-refuted={c.refuted ? "true" : undefined}>
      <div className="belief-claim-head">
        {c.refuted ? (
          <s data-testid="belief-claim-text">{text}</s>
        ) : (
          <strong data-testid="belief-claim-text">{text}</strong>
        )}
        {c.believed && <span className="visually-hidden">, {tr.t("ui-belief-you-believe")}</span>}
        {!c.refuted && <ConfidenceWord c={c.confidence} />}
      </div>
      {c.refuted && (
        <p className="belief-refuted" data-testid="belief-refuted">
          {tr.t(c.refuted.key)} · {shortDate(tr, c.refuted.on)}
        </p>
      )}
      <ul className="belief-sources">
        {c.sources.length === 0 ? (
          <li data-testid="belief-source">{tr.t("ui-belief-no-sources")}</li>
        ) : (
          c.sources.map((s, i) => (
            <li key={i} data-testid="belief-source" data-closeness={s.closeness ?? undefined}>
              {sourceText(tr, s)}
            </li>
          ))
        )}
      </ul>
    </li>
  );
}

/** Every claim heard on a subject, the belief first; "People disagree" when another claim stands beside it. */
export function BeliefList({ b, testId = "belief" }: { b: BeliefView; testId?: string }) {
  const tr = useGame((s) => s.tr);
  return (
    <div className="belief" data-testid={testId}>
      {b.disagree && (
        <p className="belief-disagree" data-testid="belief-disagree">
          {tr.t("ui-belief-disagree")}
        </p>
      )}
      <ul className="belief-claims">
        {b.claims.map((c, i) => (
          <ClaimItem key={i} c={c} />
        ))}
      </ul>
    </div>
  );
}

/** Everything a belief says, for the search box. */
export function beliefText(tr: Translator, b: BeliefView): string {
  return b.claims.map((c) => [claimText(tr, c), ...c.sources.map((s) => sourceText(tr, s))].join(" ")).join(" ");
}
