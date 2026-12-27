// The upper half of a big moment's screen (DEC-121): the conversation view's
// portrait and speech bubble (../talk), over whatever box the screen puts
// below it. Drawn for the eyes only: every screen that uses it also says the
// words in its box, for a screen reader.
import { useCallback, useEffect, useState, type KeyboardEvent as ReactKeyboardEvent } from "react";
import type { PersonRefView } from "../../engine/protocol/PersonRefView";
import { useGame } from "../../state/gameStore";
import { reducedMotion } from "../../state/settings";
import { Portrait } from "../portrait/Portrait";
import { lookOf } from "../portrait/look";
import { Bubble } from "../talk/Bubble";
import "../talk/talk.css";
import "../exchange/exchange.css";
import "./moment.css";

/** The typewriter: characters a tick, and the tick (ms), as in a conversation. */
const TYPE_STEP = 2;
const TYPE_MS = 28;

/** The line being said, a few characters at a time; all at once with reduced motion or in quick mode. `finish` shows the rest. */
export function useTyped(text: string | null): { typed: number; typing: boolean; finish: () => void } {
  const quick = useGame((s) => s.quickMode);
  const atOnce = quick || reducedMotion();
  const [at, setAt] = useState<{ text: string | null; n: number }>({ text, n: 0 });
  // Another line starts over (set while rendering, so no frame shows the old count).
  if (at.text !== text) setAt({ text, n: 0 });
  const n = atOnce ? Infinity : at.text === text ? at.n : 0;
  const typing = text !== null && n < text.length;
  useEffect(() => {
    if (!typing) return;
    const id = window.setTimeout(() => setAt((a) => (a.text === text ? { text, n: a.n + TYPE_STEP } : a)), TYPE_MS);
    return () => window.clearTimeout(id);
  }, [typing, n, text]);
  const finish = useCallback(() => setAt({ text, n: Infinity }), [text]);
  return { typed: n, typing, finish };
}

export interface StageTopProps {
  /** Who is shown; none: the bubble alone. */
  face: PersonRefView | null;
  /** What they say (`who`: the player's own line sits on the right). */
  said: string | null;
  who?: "person" | "player";
  typed: number;
  /** A tap on the scene: the rest of the line, or the next one. */
  onAdvance?: (() => void) | undefined;
  more?: boolean;
  testId?: string;
}

export function StageTop({ face, said, who = "person", typed, onAdvance, more = false, testId }: StageTopProps) {
  return (
    <div className="scn-stage mom-stage" aria-hidden="true" onClick={onAdvance}>
      <div className="scn-stage-row">
        {face && <Portrait variant={lookOf(face)} className="dlg-face scn-face" />}
        <div className="scn-bubbles mom-bubbles">{said && <Bubble who={who} page={said} typed={typed} more={more} side={who === "person"} {...(onAdvance ? { onAdvance } : {})} {...(testId ? { testId } : {})} />}</div>
      </div>
    </div>
  );
}

/** Arrow keys, Home and End move along the choices of a box (Enter and Space press them, as buttons do). */
export function onChoiceKey(e: ReactKeyboardEvent<HTMLElement>) {
  if (!["ArrowDown", "ArrowUp", "Home", "End"].includes(e.key)) return;
  const all = [...e.currentTarget.querySelectorAll<HTMLElement>("button.dlg-choice:enabled")];
  const at = all.indexOf(document.activeElement as HTMLElement);
  if (all.length === 0 || (at < 0 && e.key !== "ArrowDown")) return;
  e.preventDefault();
  const to = e.key === "Home" ? 0 : e.key === "End" ? all.length - 1 : Math.max(0, Math.min(all.length - 1, at + (e.key === "ArrowDown" ? 1 : -1)));
  all[to]?.focus();
}
