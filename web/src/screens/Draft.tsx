// The draft as front pages (DEC-101 §3; STAGED_ARCS §6.6, §15; the owner's
// queue of 2026-11-26): each opening is its town's own paper on the day play
// would begin. Its masthead (the town's paper and the date), the matter's
// line as the headline and its standfirst, a still of the town's centre drawn
// from its real layout, the people in the story, and "Your seat" at the foot.
// On a phone the papers are a carousel (scroll-snap, a sliver of the next
// showing, dots, no auto-rotate; swipe, the keyboard and a screen reader all
// work: it is a list); on a desktop they lie side by side. While the engine
// auditions the world the presses roll and blank sheets land as its forks are
// played. Everything shown comes from the engine's `DraftView`; the screen
// computes nothing. Under the papers, the challenger's start (DEC-101,
// amended 2026-12-09): no seat, running for one at the next election, to be
// chosen outright when it is not one of the papers.
import { useCallback, useEffect, useRef, useState } from "react";
import { useGame } from "../state/gameStore";
import { reducedMotion } from "../state/settings";
import { formatDate } from "../i18n/format";
import type { Translator } from "../i18n/fluent";
import type { DraftView } from "../engine/protocol/DraftView";
import type { OpeningView } from "../engine/protocol/OpeningView";
import { Portrait } from "../components/portrait/Portrait";
import { lookVariant } from "../components/portrait/look";
import "./front.css";

/**
 * The words of an opening's tag (what the next draft is varied against): the
 * matter (an industry's sector, else a hazard), the town's class and the post.
 * Labels only; the tag itself is the engine's.
 */
export function tagWords(tr: Translator, o: OpeningView): string[] {
  const m = o.tag.matter;
  const matter = m.includes(".") ? m.replace(".", "-") : `hazard-${m}`;
  return [matter, `class-${o.tag.town_class}`, o.post?.role_key ?? ""].filter((k) => k !== "" && tr.has(k)).map((k) => tr.t(k));
}

/** The seat the player would hold, in the post's own words (its role word, and its district when it has one). */
export function seatLine(tr: Translator, o: OpeningView): string | null {
  if (!o.post) return null;
  const role = tr.t(o.post.role_key);
  return o.post.constituency_number !== null ? tr.t("ui-draft-seat-district", { role, n: String(o.post.constituency_number) }) : tr.t("ui-draft-seat", { role });
}

/** The paper's name: the engine's outlet for the town (its own, else its region's). */
export function paperName(tr: Translator, o: OpeningView): string {
  return o.paper ? tr.t(o.paper.name_key, { outlet_place: o.paper.place }) : tr.t("ui-paper-fallback", { town: o.town_name });
}

/**
 * Where the story is (the opening's picture: its works, its hall, its
 * neighbourhood), else the town's centre, drawn once the paper is on screen
 * (the renderer is a chunk of its own). The caption is the story's own line
 * once its spot is drawn, else the centre's. `data-pictured` is set once
 * drawn: until then the caption is the centre's, as a fallback's would be.
 */
function TownPrint({ o }: { o: OpeningView }) {
  const town = o.town;
  const name = o.town_name;
  const tr = useGame((s) => s.tr);
  const seed = useGame((s) => s.draftSeed);
  const canvas = useRef<HTMLCanvasElement>(null);
  const [drawn, setDrawn] = useState(false);
  const [pictured, setPictured] = useState(false);
  const focus = o.picture;
  const focusKind = focus?.kind ?? null;
  const focusId = focus?.id ?? null;
  useEffect(() => {
    const c = canvas.current;
    // Unit tests have no canvas to draw on.
    if (!c || seed === null || import.meta.env.MODE === "test") return;
    let live = true;
    setDrawn(false);
    setPictured(false);
    const at = focusKind !== null && focusId !== null ? { kind: focusKind, id: focusId } : null;
    void import("./draft/townPrintDraw")
      .then(({ printTown }) => (live ? printTown(c, seed, town, at) : undefined))
      .then((shown) => {
        if (!live) return;
        setPictured(shown === true);
        setDrawn(true);
      })
      .catch(() => {
        // No picture (the worker failed): the paper runs without one.
      });
    return () => {
      live = false;
    };
  }, [seed, town, focusKind, focusId]);
  const caption = pictured && o.picture_caption_key ? tr.event(o.picture_caption_key, o.args) : tr.t("ui-paper-photo", { town: name });
  return (
    <figure className="paper-photo" data-testid="paper-photo" data-drawn={drawn ? "1" : "0"} data-pictured={drawn ? (pictured ? "1" : "0") : undefined}>
      <canvas ref={canvas} className="paper-canvas" role="img" aria-label={caption} />
      <figcaption>{caption}</figcaption>
    </figure>
  );
}

/** One opening as its town's front page, dated the day play would begin there. */
function FrontPage({ o, index, count, onChoose, busy }: { o: OpeningView; index: number; count: number; onChoose: (i: number) => void; busy: boolean }) {
  const tr = useGame((s) => s.tr);
  const seat = seatLine(tr, o);
  const opens = formatDate(tr, o.opens);
  const head = `paper-${index}-head`;
  return (
    <li className="paper" data-testid="draft-opening" data-template={o.template} data-town={o.town} data-stands={o.stands ? "1" : "0"} aria-labelledby={head} aria-posinset={index + 1} aria-setsize={count}>
      <header className="paper-mast">
        <p className="paper-name" data-testid="paper-name">
          {paperName(tr, o)}
        </p>
        <p className="paper-dateline">
          <span>{opens}</span>
          <span data-testid="paper-town">{o.town_name}</span>
        </p>
      </header>
      <p className="paper-kicker">{tr.event(o.title_key, o.args)}</p>
      <h2 className="paper-headline" id={head} data-testid="draft-pitch">
        {o.pitch_key ? tr.event(o.pitch_key, o.args) : tr.event(o.title_key, o.args)}
      </h2>
      {o.standfirst_key && (
        <p className="paper-standfirst" data-testid="draft-standfirst">
          {tr.event(o.standfirst_key, o.args)}
        </p>
      )}
      <TownPrint o={o} />
      {o.cast.length > 0 && (
        <ul className={o.cast.length > 4 ? "paper-cast many" : "paper-cast"} aria-label={tr.t("ui-paper-cast")} data-testid="paper-cast">
          {o.cast.map((c) => (
            <li key={`${c.role}-${c.id}`} className="paper-person">
              <Portrait variant={lookVariant(`c${c.id}`)} className="paper-face" />
              <span className="paper-person-name">{c.name}</span>
              <span className="paper-person-role">{tr.t(c.role_key)}</span>
            </li>
          ))}
        </ul>
      )}
      <ul className="paper-tags" aria-label={tr.t("ui-draft-tags")}>
        {tagWords(tr, o).map((w) => (
          <li key={w}>{w}</li>
        ))}
      </ul>
      <footer className="paper-foot">
        {seat && (
          <p className="paper-seat" data-testid="draft-seat">
            {tr.t(o.stands ? "ui-paper-stands" : "ui-paper-seat", { seat })}
          </p>
        )}
        <button type="button" className={index === 0 ? "btn btn-primary btn-block" : "btn btn-block"} disabled={busy} onClick={() => onChoose(index)} data-testid="draft-choose">
          {tr.t("ui-draft-choose", { town: o.town_name })}
        </button>
      </footer>
    </li>
  );
}

/** Which paper is in view in a scroller: the one whose left edge is nearest the scroll position. Presentation only. */
function inView(list: HTMLElement): number {
  const items = Array.from(list.children) as HTMLElement[];
  const first = items[0]?.offsetLeft ?? 0;
  let best = 0;
  let gap = Infinity;
  items.forEach((el, i) => {
    const d = Math.abs(el.offsetLeft - first - list.scrollLeft);
    if (d < gap) {
      gap = d;
      best = i;
    }
  });
  return best;
}

/**
 * The challenger's start chosen outright (DEC-101, amended 2026-12-09): under the papers when none of them is it.
 * The race's headline as its paper would run it, where and what the player would run for, and when play begins.
 */
export function ChallengerOption({ draft, busy, onChoose }: { draft: DraftView; busy: boolean; onChoose: () => void }) {
  const tr = useGame((s) => s.tr);
  const c = draft.challenger;
  if (!c || draft.openings.some((o) => o.stands)) return null;
  const seat = seatLine(tr, c) ?? "";
  return (
    <section className="draft-challenger" aria-labelledby="draft-challenger-head" data-testid="draft-challenger" data-town={c.town}>
      <p className="front-kicker">{tr.t("ui-draft-challenger-kicker")}</p>
      <h2 id="draft-challenger-head" className="draft-challenger-head" data-testid="draft-challenger-pitch">
        {c.pitch_key ? tr.event(c.pitch_key, c.args) : tr.event(c.title_key, c.args)}
      </h2>
      <p className="muted small">{tr.t("ui-draft-challenger-help", { seat, town: c.town_name, date: formatDate(tr, c.opens) })}</p>
      <button type="button" className="btn" disabled={busy} onClick={onChoose} data-testid="draft-challenger-choose">
        {tr.t("ui-draft-challenger-choose", { town: c.town_name })}
      </button>
    </section>
  );
}

/** The openings once the audition is done: the front pages, best first. */
export function DraftOpenings({ draft, busy, onChoose }: { draft: DraftView; busy: boolean; onChoose: (i: number) => void }) {
  const tr = useGame((s) => s.tr);
  const list = useRef<HTMLOListElement>(null);
  const [current, setCurrent] = useState(0);
  const count = draft.openings.length;
  const reduced = reducedMotion();
  const show = useCallback(
    (i: number) => {
      const el = list.current?.children[i] as HTMLElement | undefined;
      el?.scrollIntoView?.({ behavior: reduced ? "auto" : "smooth", block: "nearest", inline: "start" });
      setCurrent(i);
    },
    [reduced],
  );
  if (count === 0) return <p className="muted" data-testid="draft-none">{tr.t("ui-draft-none")}</p>;
  const opens = formatDate(tr, draft.opens);
  return (
    <>
      <p className="muted small press-date" data-testid="draft-date">
        {tr.t("ui-draft-opens", { date: opens })}
      </p>
      <ol
        ref={list}
        className={`papers papers-${count}`}
        data-testid="draft-list"
        aria-label={tr.t("ui-papers")}
        tabIndex={0}
        onScroll={(e) => setCurrent(inView(e.currentTarget))}
        onKeyDown={(e) => {
          // Left and right turn the page (the browser's own scroll keys still work).
          if (e.target !== e.currentTarget) return;
          if (e.key === "ArrowRight" && current < count - 1) {
            e.preventDefault();
            show(current + 1);
          } else if (e.key === "ArrowLeft" && current > 0) {
            e.preventDefault();
            show(current - 1);
          }
        }}
      >
        {draft.openings.map((o, i) => (
          <FrontPage key={`${o.town}-${o.template}`} o={o} index={i} count={count} onChoose={onChoose} busy={busy} />
        ))}
      </ol>
      {count > 1 && (
        <div className="paper-dots" role="group" aria-label={tr.t("ui-paper-dots")} data-testid="paper-dots">
          {draft.openings.map((o, i) => (
            <button
              key={`${o.town}-${o.template}`}
              type="button"
              className="paper-dot"
              aria-label={tr.t("ui-paper-dot", { n: i + 1, count, town: o.town_name })}
              aria-current={i === current ? "true" : undefined}
              onClick={() => show(i)}
            >
              <span aria-hidden="true" />
            </button>
          ))}
        </div>
      )}
    </>
  );
}

/** How many sheets have come off the press: one for each quarter of the forks played (none while the world is made or scanned). */
function landed(progress: { done: number; total: number } | null): number {
  if (!progress || progress.total === 0) return 0;
  return Math.min(3, Math.floor((progress.done / progress.total) * 4));
}

/**
 * The audition's wait: the presses rolling, blank sheets landing as the engine plays its forks. While it reads
 * the world ahead (a slice of the forward scan a message, no fork planned yet) the bar runs without a value.
 */
function Presses() {
  const tr = useGame((s) => s.tr);
  const progress = useGame((s) => s.draftProgress);
  const making = useGame((s) => s.progress);
  const n = landed(progress);
  const scanning = !making && (progress?.scanning ?? false);
  return (
    <section className="presses" role="status" aria-live="polite" data-testid="draft-progress" data-scanning={scanning ? "1" : "0"} data-months={progress?.months ?? 0}>
      <p className="presses-stage">{making ? tr.t(making.stage) : tr.t("progress-draft")}</p>
      {making ? <progress max={1} value={making.fraction} /> : scanning ? <progress /> : <progress max={Math.max(1, progress?.total ?? 1)} value={progress?.done ?? 0} />}
      <ol className="papers papers-3 papers-proof" aria-hidden="true" data-testid="press-sheets">
        {[0, 1, 2].map((i) => (
          <li key={i} className={i < n ? "paper proof landed" : "paper proof"} data-landed={i < n ? "1" : "0"}>
            <span className="proof-mast" />
            <span className="proof-rule" />
            <span className="proof-head" />
            <span className="proof-head short" />
            <span className="proof-photo" />
            <span className="proof-line" />
            <span className="proof-line" />
            <span className="proof-line short" />
          </li>
        ))}
      </ol>
    </section>
  );
}

/**
 * The draft (DEC-101 §3; STAGED_ARCS §6.6): the new world's openings, best first, each its town's front page.
 * The engine auditions them a slice of its scan or of a fork a message, so the presses roll while it works; it computes nothing itself.
 */
export function Draft() {
  const tr = useGame((s) => s.tr);
  const draft = useGame((s) => s.draft);
  const busy = useGame((s) => s.busy);
  const choose = useGame((s) => s.chooseOpening);
  const challenge = useGame((s) => s.chooseChallenger);
  const reroll = useGame((s) => s.rerollDraft);
  const leave = useGame((s) => s.leaveDraft);
  const working = draft === null;
  return (
    <main className="title front press" data-testid="draft">
      <header className="press-head">
        <p className="front-kicker">{tr.t(working ? "ui-press-world" : "ui-papers")}</p>
        <h1>{tr.t(working ? "ui-press-rolling" : "ui-draft-heading")}</h1>
        <p className="muted">{tr.t(working ? "ui-press-intro" : "ui-draft-intro")}</p>
      </header>
      {working ? <Presses /> : <DraftOpenings draft={draft} busy={busy} onChoose={(i) => void choose(i)} />}
      {!working && <ChallengerOption draft={draft} busy={busy} onChoose={() => void challenge()} />}
      <div className="draft-actions">
        {!working && draft.openings.length > 0 && (
          <button type="button" className="btn" disabled={busy} onClick={() => void choose(0)} data-testid="draft-surprise">
            {tr.t("ui-draft-surprise")}
          </button>
        )}
        <button type="button" className="btn" disabled={busy} onClick={() => void reroll()} data-testid="draft-reroll">
          {tr.t("ui-draft-reroll")}
        </button>
        <button type="button" className="btn btn-ghost" onClick={leave} data-testid="draft-back">
          {tr.t("ui-back")}
        </button>
      </div>
    </main>
  );
}
