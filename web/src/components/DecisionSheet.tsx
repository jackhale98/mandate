import { useEffect, useLayoutEffect, useRef, useState } from "react";
import type { DecisionView } from "../engine/protocol/DecisionView";
import type { EffectLineView } from "../engine/protocol/EffectLineView";
import type { BeatView } from "../engine/protocol/BeatView";
import { useGame } from "../state/gameStore";
import type { Translator } from "../i18n/fluent";
import { formatDate } from "../i18n/format";
import { placeName } from "../places/labels";
import { useSheetClose } from "./useSheetClose";
import { memoryText, quoteKey, roleText } from "./CharacterSheet";
import { WhyButton } from "./why/WhyButton";
import { ImpactLines } from "./BillCard";
import { splitLong } from "./talk/dialogueModel";
import { StageTop, onChoiceKey, useTyped } from "./moment/Stage";

/** One trade-off or aftermath line (facts and Fluent keys from the engine). */
function Line({ l }: { l: EffectLineView }) {
  const tr = useGame((s) => s.tr);
  return <li className={`effect effect-${l.tone}`}>{tr.event(l.key, l.args)}</li>;
}

/** A line of dialogue: the speaker may quote a memory ("You promised the bridge in '31"). */
function beatText(tr: Translator, d: DecisionView, b: BeatView): string {
  const args: Record<string, string> = { ...d.args };
  if (b.quote) args.memory = memoryText(tr, quoteKey(b.quote.key), b.quote);
  return tr.event(b.key, args);
}

/** Titles are noun phrases (memories quote them); headings start with a capital. */
export function capital(s: string): string {
  return s.charAt(0).toUpperCase() + s.slice(1);
}

/** The deadline, in days, with the date; one settled as this turn ends
 * (0 days left) reads "Decide this turn", with no date before the bar's. */
export function deadlineText(tr: Translator, d: DecisionView): string {
  if (d.days_left === 0) return tr.t("ui-decide-this-turn");
  return `${tr.t("ui-decide-by", { date: formatDate(tr, d.deadline) })} · ${tr.t("ui-decide-days", { n: d.days_left })}`;
}

/** A page of the asker's side of it: one line, or a part of a long one, and who says it (nobody: the player). */
interface Said {
  text: string;
  by: BeatView;
}

/**
 * A decision (DEC-077 §4), put to the player by whoever asks (DEC-121): their
 * portrait, and what they say (where it happens, DEC-079, or wherever the
 * player is when they come with it), over the conversation's box. In the box: the situation, each option with its costs
 * and gains before it is chosen (DEC-073), the deadline and what happens
 * without an answer; after choosing, what each effect did. It can be answered
 * from anywhere; away from the scene, a choice goes to meet them.
 */
export function DecisionSheet() {
  const d = useGame((s) => s.decision);
  return d ? <Decision key={d.id} d={d} /> : null;
}

function Decision({ d }: { d: DecisionView }) {
  const tr = useGame((s) => s.tr);
  const open = useGame((s) => s.openDecision);
  const answer = useGame((s) => s.answer);
  const visit = useGame((s) => s.visit);
  const openCharacter = useGame((s) => s.openCharacter);
  const busy = useGame((s) => s.busy);
  const sheet = useRef<HTMLElement>(null);
  const body = useRef<HTMLDivElement>(null);
  const [closing, requestClose, sheetRef] = useSheetClose(() => void open(null), sheet);
  useLayoutEffect(() => {
    if (body.current) body.current.scrollTop = 0;
  }, [d.status]);
  // The answer given: the option pressed is gone, so the keyboard goes to what happened (and it is read there).
  const after = useRef<HTMLHeadingElement>(null);
  const answered = d.aftermath?.event ?? null;
  useEffect(() => {
    const at = document.activeElement;
    if (answered === null || !(at === document.body || at === null || sheet.current?.contains(at))) return;
    after.current?.focus({ preventScroll: true });
  }, [answered]);

  const pending = d.status === "pending";
  // What is said, page by page, until it is answered: where it happens, or by whoever comes to the player with it.
  const said: Said[] = pending ? d.scene.beats.flatMap((b) => splitLong(beatText(tr, d, b)).map((text) => ({ text, by: b }))) : [];
  const [page, setPage] = useState(0);
  const now = said[Math.min(page, said.length - 1)];
  const more = page + 1 < said.length;
  const { typed, typing, finish } = useTyped(now?.text ?? null);
  const advance = () => {
    if (typing) finish();
    else if (more) setPage(page + 1);
  };
  const asker = d.scene.speaker;
  // Whose face: the one talking; the player's own line keeps the other side on screen.
  const face = now?.by.person ?? asker;
  const name = face ? face.name || tr.t(face.role_key) : null;
  const fallback = d.options.find((o) => o.id === d.default_option);
  const title = capital(tr.event(d.title_key, d.args));
  const place = d.scene.place;
  return (
    <div className={`scn-layer dlg-layer dlg-portrait mom-layer mom-decision${closing ? " sheet-closing" : ""}`} data-testid="decision-layer">
      <StageTop face={face} said={now?.text ?? null} who={now && !now.by.speaker ? "player" : "person"} typed={typed} more={more} onAdvance={said.length > 0 ? advance : undefined} testId="decision-bubble" />
      <aside ref={sheetRef} className="scn-box-wrap mom-box-wrap" aria-labelledby="decision-title" data-testid="decision-sheet">
        {face && (
          <div className="dlg-plate dlg-frame">
            <p className="dlg-name" data-testid="decision-speaker">
              {name}
            </p>
          </div>
        )}
        <div className="dlg-box dlg-frame scn-box">
          <header className="dlg-head" data-sheet-head>
            <p className="dlg-sub">
              {face?.name && <>{roleText(tr, face)} · </>}
              {tr.t(`ui-decision-kind-${d.kind}`)}
              {d.storyline_key && <> · {tr.event(d.storyline_key, d.storyline_args)}</>}
            </p>
            {pending && (
              <p className="dlg-cost mom-deadline" data-testid="decision-deadline">
                {deadlineText(tr, d)}
              </p>
            )}
            <button type="button" className="dlg-close" onClick={requestClose} aria-label={tr.t("ui-close")}>
              ✕
            </button>
          </header>
          <div ref={body} className="dlg-body mom-body" data-sheet-scroll>
            <h2 id="decision-title" className="mom-title" tabIndex={-1}>
              {title}
            </h2>
            {d.aftermath && (
              <section className="mom-after" data-testid="decision-aftermath">
                <h3 ref={after} tabIndex={-1}>
                  {tr.t("ui-aftermath")}
                </h3>
                <p>
                  <strong>{d.aftermath.by_default ? tr.t("ui-aftermath-default") : tr.event(d.aftermath.label_key, d.args)}</strong>
                </p>
                <p>
                  {capital(tr.event(d.aftermath.key, d.args))} <WhyButton event={d.aftermath.event} about={title} inline />
                </p>
                {d.aftermath.lines.length > 0 && (
                  <ul className="effect-list">
                    {d.aftermath.lines.map((l, i) => (
                      <Line key={i} l={l} />
                    ))}
                  </ul>
                )}
              </section>
            )}
            {/* A sentence starts with a capital, even when it starts with a name ("the Kesbridge smelter"). */}
            <p className="mom-text" data-testid="decision-situation">
              {capital(tr.event(d.situation_key, d.args))}
            </p>
            {/* What is said in the bubble, for a screen reader: all of it, in order. */}
            {said.length > 0 && (
              <ul className="visually-hidden" data-testid="decision-scene">
                {d.scene.beats.map((b, i) => (
                  <li key={i}>{b.speaker ? tr.t("ui-dlg-says", { name: b.speaker, line: beatText(tr, d, b) }) : beatText(tr, d, b)}</li>
                ))}
              </ul>
            )}
            {pending && (
              <div data-testid="decision-options">
                <ul className="dlg-choices mom-options" aria-label={tr.t("ui-choose")} onKeyDown={onChoiceKey}>
                  {more && (
                    <li className="dlg-item dlg-item-continue">
                      <button type="button" className="dlg-choice" data-testid="decision-more" onClick={advance}>
                        {tr.t("ui-dlg-continue", { n: page + 1, total: said.length })}
                      </button>
                    </li>
                  )}
                  {d.options.map((o) => (
                    <li key={o.id} className="dlg-item option">
                      <button type="button" className="dlg-choice" disabled={busy || o.unavailable_key !== null} aria-describedby={`option-${o.id}-trade`} onClick={() => void answer(d.id, o.id)} data-testid={`option-${o.id}`}>
                        <span className="dlg-choice-label">{tr.event(o.label_key, d.args)}</span>
                      </button>
                      <div className="mom-trade" id={`option-${o.id}-trade`}>
                        {o.unavailable_key && <p className="dlg-status-out">{tr.t(o.unavailable_key)}</p>}
                        <div className="mom-trade-lists">
                          <Trade title={tr.t("ui-gains")} lines={o.gains} />
                          <Trade title={tr.t("ui-costs")} lines={o.costs} />
                          {/* What cuts both ways: once, under its own heading. */}
                          <Trade title={tr.t("ui-cuts-both-ways")} lines={o.mixed} testId={`option-${o.id}-mixed`} />
                        </div>
                        {/* An option that drafts or decides a bill: the estimate of what it would do (DEC-111, task 8). */}
                        <ImpactLines impact={o.impact} />
                      </div>
                    </li>
                  ))}
                  {place && !d.scene.here && (
                    <li className="dlg-item dlg-item-go">
                      <button type="button" className="dlg-choice" disabled={busy} onClick={() => void visit(place.location, () => open(d.id))} data-testid="decision-go" aria-describedby="decision-go-hint">
                        <span className="dlg-choice-label">{tr.t(asker ? "ui-scene-go-hear" : "ui-scene-go", { name: asker?.name || (asker ? tr.t(asker.role_key) : ""), place: placeName(tr, place) })}</span>
                      </button>
                      <p className="dlg-costs" id="decision-go-hint">
                        {tr.t("ui-scene-hint")}
                      </p>
                    </li>
                  )}
                </ul>
                {fallback && <p className="dlg-hint">{tr.t("ui-if-you-dont", { option: tr.event(fallback.label_key, d.args) })}</p>}
              </div>
            )}
            {(d.people.length > 0 || d.reasons.length > 0) && (
              <details className="mom-more" data-testid="decision-more-about">
                <summary>{tr.t("ui-decision-about")}</summary>
                {d.people.length > 0 && (
                  <>
                    <h3 className="scn-label">{tr.t("ui-who-involved")}</h3>
                    <ul className="people">
                      {d.people.map((p) => (
                        <li key={p.id ?? p.name}>
                          <button type="button" className="link-btn person" onClick={() => p.id !== null && void openCharacter(p.id)}>
                            <span>{p.name}</span>
                            <span className="muted small">{roleText(tr, p)}</span>
                          </button>
                        </li>
                      ))}
                    </ul>
                  </>
                )}
                {d.reasons.length > 0 && (
                  <>
                    <h3 className="scn-label">{tr.t("ui-why-these")}</h3>
                    <ul className="scn-notes">
                      {d.reasons.map((r, i) => (
                        <li key={i}>{tr.event(r.key, r.args)}</li>
                      ))}
                    </ul>
                  </>
                )}
              </details>
            )}
            {!pending && (
              <ul className="dlg-choices">
                <li className="dlg-item dlg-item-continue">
                  <button type="button" className="dlg-choice" onClick={requestClose} data-testid="decision-done">
                    {tr.t("ui-continue-game")}
                  </button>
                </li>
              </ul>
            )}
          </div>
        </div>
      </aside>
    </div>
  );
}

/** What an option gains, costs, or both: a heading and its lines. */
function Trade({ title, lines, testId }: { title: string; lines: EffectLineView[]; testId?: string }) {
  if (lines.length === 0) return null;
  return (
    <div data-testid={testId}>
      <h4>{title}</h4>
      <ul className="effect-list">
        {lines.map((l, i) => (
          <Line key={i} l={l} />
        ))}
      </ul>
    </div>
  );
}
