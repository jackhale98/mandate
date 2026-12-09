// Which bill's full impact sheet is open (DEC-111, IMPACT_ESTIMATE §6). A
// small store of its own so a bill's card, the chamber's whip count and any
// later caller open it with one call; the sheet reads the bill from the
// office view the engine last sent, so it never shows an old estimate.
import { create } from "zustand";

interface ImpactSheetState {
  /** The bill (`BillView.id`) whose sheet is open, or null. */
  bill: number | null;
  open(bill: number, opener?: HTMLElement | null): void;
  close(): void;
}

let opener: HTMLElement | null = null;

export const useImpactSheet = create<ImpactSheetState>((set) => ({
  bill: null,
  open(bill, from) {
    opener = from ?? (document.activeElement instanceof HTMLElement ? document.activeElement : null);
    set({ bill });
  },
  close() {
    set({ bill: null });
    // The keyboard goes back to what opened the sheet, if it is still there.
    const back = opener;
    opener = null;
    if (back?.isConnected) requestAnimationFrame(() => back.focus());
  },
}));
