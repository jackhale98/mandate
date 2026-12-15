// What a screen reader is told as it happens (DEC-051; WCAG 4.1.3): the
// turn's passage, an action's result. One polite live region that is always
// on the page, so that what is put in it is read (a region that arrives with
// its words is often not); a card that is shown for a few seconds is told
// here and stays readable after it has gone. The words are the UI's own
// rendering of the engine's facts; nothing is decided here.

let timer: number | undefined;

/** Tell the screen reader `text` (politely: after what it is reading). The same words twice are told twice. */
export function announce(text: string) {
  if (typeof document === "undefined") return;
  const el = document.getElementById("a11y-announcer");
  if (!el) return;
  // Emptied first, then filled a moment later: a region whose words do not change is not read again.
  el.textContent = "";
  window.clearTimeout(timer);
  timer = window.setTimeout(() => {
    el.textContent = text;
  }, 60);
}

/** Empty the region (a run left: what was told of it is not read, or shown, in the next). */
export function clearAnnouncer() {
  window.clearTimeout(timer);
  if (typeof document === "undefined") return;
  const el = document.getElementById("a11y-announcer");
  if (el) el.textContent = "";
}

export function Announcer() {
  return <div id="a11y-announcer" className="visually-hidden" role="status" aria-live="polite" aria-atomic="true" data-testid="announcer" />;
}
