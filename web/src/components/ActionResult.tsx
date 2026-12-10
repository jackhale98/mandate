// What an action came to, in the sheet it was done from (playtest fixes 1,
// bug 3): a sheet left as it was after "Do it" hid the toast behind it and
// kept the button live, so a slot was easy to spend twice. Every action
// sheet now shows the engine's outcome where the button was pressed, and
// the button is spent until the choice changes. The toast still comes (it
// is what the page's live region reads out), so the line here is not read
// a second time.
import { useCallback, useEffect, useRef, useState, type ReactNode } from "react";
import { useGame } from "../state/gameStore";

/** The outcome of the command a sheet just performed, and a way to run one. */
export function useActionResult() {
  const [result, setResult] = useState<string | null>(null);
  const live = useRef(true);
  useEffect(() => {
    live.current = true;
    return () => {
      live.current = false;
    };
  }, []);
  /** Await `p` (a `perform`); then the outcome as its toast has it (null: it failed, or the sheet is gone). */
  const run = useCallback(async (p: Promise<unknown>): Promise<string | null> => {
    setResult(null);
    await p;
    const g = useGame.getState();
    // Gone (the walk closed the sheet): the toast tells it on arrival.
    if (!live.current || g.error !== null) return null;
    const t = g.toast;
    const text = t ? g.tr.event(t.key, t.args) : g.tr.t("ui-action-done");
    setResult(text);
    return text;
  }, []);
  const reset = useCallback(() => setResult(null), []);
  return { result, run, reset };
}

/** The outcome, scrolled into view where the button was; `children`: more about it. */
export function ActionResult({ text, children }: { text: string; children?: ReactNode }) {
  const ref = useRef<HTMLDivElement>(null);
  useEffect(() => {
    ref.current?.scrollIntoView?.({ block: "nearest" });
  }, [text]);
  return (
    <div ref={ref} className="note action-result" data-testid="action-result">
      <p>{text}</p>
      {children}
    </div>
  );
}
