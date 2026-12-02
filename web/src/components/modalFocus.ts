// The keyboard in a modal dialog (DEC-051; WCAG 2.4.3, 2.1.2): while it is
// open, Tab and Shift+Tab go round its controls and never behind it; when it
// opens the focus goes in (to `initial`, else its first control) unless it is
// inside already; when it closes the focus goes back to what opened it, if
// that is still there and the focus has not been put somewhere else.
// Presentation only.
import { useEffect, type RefObject } from "react";

const FOCUSABLE = "button:not([disabled]), [href], input:not([disabled]), select:not([disabled]), textarea:not([disabled]), [tabindex]:not([tabindex='-1'])";

/** The controls Tab stops at inside `box`, in order (hidden ones left out). */
export function tabStops(box: HTMLElement): HTMLElement[] {
  return [...box.querySelectorAll<HTMLElement>(FOCUSABLE)].filter((el) => !el.closest("[inert], [hidden]") && el.getClientRects().length > 0);
}

/** `fallback`: where the keyboard goes back to when what opened the dialog has gone (a menu that closed). */
export function useModalFocus(box: RefObject<HTMLElement | null>, open: boolean, initial?: RefObject<HTMLElement | null>, fallback?: () => HTMLElement | null) {
  useEffect(() => {
    if (!open) return;
    const active = document.activeElement;
    const opener = active instanceof HTMLElement && active !== document.body ? active : null;
    const el = box.current;
    if (el && !el.contains(document.activeElement)) (initial?.current ?? tabStops(el)[0] ?? el).focus();
    const onKey = (e: KeyboardEvent) => {
      const b = box.current;
      if (e.key !== "Tab" || !b || b.getAttribute("aria-modal") === "false") return;
      const stops = tabStops(b);
      const first = stops[0];
      const last = stops[stops.length - 1];
      if (!first || !last) return;
      const at = document.activeElement;
      if (e.shiftKey && (at === first || !b.contains(at))) {
        e.preventDefault();
        last.focus();
      } else if (!e.shiftKey && (at === last || !b.contains(at))) {
        e.preventDefault();
        first.focus();
      }
    };
    document.addEventListener("keydown", onKey, true);
    return () => {
      document.removeEventListener("keydown", onKey, true);
      const now = document.activeElement;
      const lost = !now || now === document.body || !now.isConnected || (el?.contains(now) ?? false);
      if (!lost) return;
      const back = opener?.isConnected ? opener : (fallback?.() ?? null);
      back?.focus({ preventScroll: true });
    };
  }, [open, box, initial, fallback]);
}
