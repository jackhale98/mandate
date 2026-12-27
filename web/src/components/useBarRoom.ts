import { useLayoutEffect, type RefObject } from "react";

/** What the bar must never cut: the day played and the turn line. */
const KEPT = ".gamebar-date strong, .gamebar-sub";

/** Whether the bar's date or turn line is cut as things stand. */
const cut = (bar: HTMLElement) => [...bar.querySelectorAll<HTMLElement>(KEPT)].some((n) => n.scrollWidth > n.clientWidth);

/**
 * The bar's Skip ahead gives way to its date: `data-tight` is set on the bar while the two do not fit side by side
 * (a 320 px phone, a wide or enlarged font), and the button is not shown then. Today and the ⋯ menu still have it.
 * It follows the date's own size, which every badge, font and width moves.
 */
export function useBarRoom(ref: RefObject<HTMLElement | null>, shown: boolean): void {
  useLayoutEffect(() => {
    const bar = ref.current;
    const date = bar?.querySelector(".gamebar-date");
    if (!bar || !date || !shown) return;
    const measure = () => {
      bar.removeAttribute("data-tight");
      if (cut(bar)) bar.setAttribute("data-tight", "1");
    };
    measure();
    if (typeof ResizeObserver !== "function") return;
    const ro = new ResizeObserver(measure);
    ro.observe(date);
    return () => {
      ro.disconnect();
      bar.removeAttribute("data-tight");
    };
  }, [ref, shown]);
}
