import { useLayoutEffect, useRef } from "react";
import { useGame } from "../state/gameStore";
import { placeIcon, placeName } from "../places/labels";

/** A click this soon after the card shows is the tap that started the walk (a finger's tap on the town map
 * lands on whatever is under it once the map closes), not a skip. */
const TAP_THROUGH_MS = 400;

/** The short, skippable walk shown while an auto-routed action runs (DEC-079 rule 2). */
export function Walking() {
  const tr = useGame((s) => s.tr);
  const to = useGame((s) => s.walking);
  const skip = useGame((s) => s.skipWalk);
  const shown = useRef(0);
  // Before the browser can deliver an event to the new card.
  useLayoutEffect(() => {
    if (to) shown.current = performance.now();
  }, [to]);
  if (!to) return null;
  const onSkip = () => {
    if (performance.now() - shown.current >= TAP_THROUGH_MS) skip();
  };
  return (
    <div className="walking" role="status" data-testid="walking">
      <button type="button" className="walking-card" onClick={onSkip} aria-label={tr.t("ui-skip-walk")}>
        <span className="walking-icon" aria-hidden="true">
          {placeIcon(to.kind_key)}
        </span>
        <span className="walking-text">{tr.t("ui-walking-to", { place: placeName(tr, to) })}</span>
        <span className="walking-track" aria-hidden="true">
          <span className="walking-dot" />
        </span>
        <span className="muted small">{tr.t("ui-tap-to-skip")}</span>
      </button>
    </div>
  );
}
