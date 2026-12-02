import { useEffect } from "react";
import { useGame } from "../state/gameStore";
import { announce } from "./Announcer";

/** Result of the last player action (the engine supplies the key and args). */
export function Toast() {
  const tr = useGame((s) => s.tr);
  const toast = useGame((s) => s.toast);
  const dismiss = useGame((s) => s.dismissToast);
  useEffect(() => {
    if (!toast) return;
    const id = window.setTimeout(dismiss, 5000);
    return () => window.clearTimeout(id);
  }, [toast, dismiss]);
  // Read out by the page's live region (./Announcer): this card arrives with its words and goes in five seconds.
  const text = toast ? tr.event(toast.key, toast.args) : null;
  useEffect(() => {
    if (text) announce(text);
  }, [toast, text]);
  if (!toast) return null;
  return (
    <div className="toast" data-testid="toast">
      {/* `*_key` arguments are keys (an ask's title names its cast). */}
      <span>{text}</span>
      <button type="button" className="btn btn-sm btn-ghost" onClick={dismiss} aria-label={tr.t("ui-dismiss")}>
        ×
      </button>
    </div>
  );
}
