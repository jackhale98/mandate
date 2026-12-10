// Settings (M6 checklist; DEC-088, DEC-091, DEC-051): how this device shows
// the game. Device-local presentation choices, never game state: they do not
// reach the engine, a save or a hash. Each is kept in localStorage, best
// effort (every access guarded; storage may be blocked in a private window,
// and then the defaults apply for the visit).
//
// - Motion: follow the device's `prefers-reduced-motion` (the default), or
//   always reduce, or always move. `reducedMotion()` is what the app asks; the
//   stylesheets read the override from `data-motion` on <html>.
// - Battery saver: the street draws fewer frames, with fewer people out, and
//   rests sooner when nobody touches it; rooms draw fewer frames while
//   someone walks (`powerProfile()`).
// - Local knowledge: where "Start with local knowledge" (DEC-091) starts under
//   "Set up your country" (off, as the owner chose, until changed here).
// - The night's recap ("While you were away", M6): whether it opens by itself
//   after a turn in which something happened (on by default); it is always
//   in the newspaper and the Notebook. Browser tests get it only when they
//   ask for it ("1"), as with the quick-mode offer.
// - Quick mode itself stays in the game store (`quickMode`, `mandate.quickMode`);
//   this store holds its first-run offer (DEC-088): once, on the first career
//   started on this device.
import { create } from "zustand";

/** Motion: follow the device, or always reduce, or always move. */
export type MotionPref = "system" | "reduce" | "full";
export const MOTION_PREFS: readonly MotionPref[] = ["system", "reduce", "full"];

const MOTION_KEY = "mandate.motion";
const BATTERY_KEY = "mandate.batterySaver";
const LOCAL_KEY = "mandate.localKnowledge";
const QUICK_KEY = "mandate.quickMode";
/** "1": the night's recap opens after a turn; "0": only from the paper and the Notebook. */
export const RECAP_KEY = "mandate.recapAfterTurn";
/** "1" once the quick-mode offer was answered; "0" asks for it (even under automation, for its own test). */
export const OFFERED_KEY = "mandate.quickOffered";

function read(key: string): string | null {
  try {
    return typeof localStorage === "undefined" ? null : localStorage.getItem(key);
  } catch {
    return null;
  }
}

function write(key: string, value: string) {
  try {
    localStorage.setItem(key, value);
  } catch {
    // Storage blocked: the choice lasts for this visit.
  }
}

function readMotion(): MotionPref {
  const v = read(MOTION_KEY);
  return v === "reduce" || v === "full" ? v : "system";
}

/** The device asks for less motion (`prefers-reduced-motion: reduce`). */
export function systemReducedMotion(): boolean {
  return typeof window !== "undefined" && window.matchMedia?.("(prefers-reduced-motion: reduce)").matches === true;
}

/**
 * Whether the quick-mode offer is still to be made: never answered, and quick mode never chosen on this
 * device (a player who has set it has chosen). Browser tests take the quick start without it
 * (`navigator.webdriver`, as the title's setup does), unless they ask for it ("0").
 */
function offerDue(): boolean {
  const v = read(OFFERED_KEY);
  if (v === "0") return true;
  if (v !== null || read(QUICK_KEY) !== null) return false;
  return !(typeof navigator !== "undefined" && navigator.webdriver === true);
}

/**
 * Whether the night's recap opens after a turn: the player's choice, else on. Browser tests that do not ask for it
 * ("1") play on without it (`navigator.webdriver`), so a turn's end leaves the screen as it was.
 */
function readRecap(): boolean {
  const v = read(RECAP_KEY);
  if (v === "1" || v === "0") return v === "1";
  return !(typeof navigator !== "undefined" && navigator.webdriver === true);
}

interface SettingsState {
  motion: MotionPref;
  batterySaver: boolean;
  /** The default of "Start with local knowledge" (DEC-091) for a new career. */
  localKnowledge: boolean;
  /** The night's recap opens by itself after a turn in which something happened. */
  recapAfterTurn: boolean;
  /** The Settings screen is open. */
  open: boolean;
  /** A career start waiting for the quick-mode offer's answer (DEC-088), or null. */
  offer: (() => void) | null;
  setMotion(m: MotionPref): void;
  setBatterySaver(on: boolean): void;
  setLocalKnowledge(on: boolean): void;
  setRecapAfterTurn(on: boolean): void;
  openSettings(open: boolean): void;
  /** Start a career: through the quick-mode offer the first time on this device, straight away after. */
  beginCareer(start: () => void): void;
  /** The offer answered: remembered, never asked again; the career it held starts. */
  answerOffer(): void;
}

export const useSettings = create<SettingsState>((set, get) => ({
  motion: readMotion(),
  batterySaver: read(BATTERY_KEY) === "1",
  localKnowledge: read(LOCAL_KEY) === "1",
  recapAfterTurn: readRecap(),
  open: false,
  offer: null,

  setMotion(motion) {
    write(MOTION_KEY, motion);
    set({ motion });
    applyMotion(motion);
  },
  setBatterySaver(on) {
    write(BATTERY_KEY, on ? "1" : "0");
    set({ batterySaver: on });
  },
  setLocalKnowledge(on) {
    write(LOCAL_KEY, on ? "1" : "0");
    set({ localKnowledge: on });
  },
  setRecapAfterTurn(on) {
    write(RECAP_KEY, on ? "1" : "0");
    set({ recapAfterTurn: on });
  },
  openSettings(open) {
    set({ open });
  },
  beginCareer(start) {
    if (offerDue()) set({ offer: start });
    else start();
  },
  answerOffer() {
    const start = get().offer;
    write(OFFERED_KEY, "1");
    set({ offer: null });
    start?.();
  },
}));

/** Whether the app moves less now: the setting, or the device's own preference when it follows the device. */
export function reducedMotion(): boolean {
  const m = useSettings.getState().motion;
  return m === "system" ? systemReducedMotion() : m === "reduce";
}

/**
 * The override for the stylesheets: `data-motion="reduce"` or `"full"` on <html>, none when following
 * the device (the stylesheets' `prefers-reduced-motion` queries then decide, at once, with no script).
 */
export function applyMotion(m: MotionPref = useSettings.getState().motion) {
  if (typeof document === "undefined") return;
  const root = document.documentElement;
  if (m === "system") delete root.dataset.motion;
  else root.dataset.motion = m;
}

/** What the canvases may draw (DEC-080 "Battery"): the defaults, or less with the battery saver on. */
export interface PowerProfile {
  /** The street's frame cap while only townsfolk move. */
  ambientFps: number;
  /** The frame cap while something walks or the camera moves (0: every frame the display gives). */
  maxFps: number;
  /** The street's idle sleep: ms without input before it stops drawing. */
  idleMs: number;
  /** The share of the street's townsfolk out at once (of those the time of day allows). */
  folkShare: number;
}

export const POWER_NORMAL: PowerProfile = { ambientFps: 15, maxFps: 0, idleMs: 20_000, folkShare: 1 };
export const POWER_SAVER: PowerProfile = { ambientFps: 8, maxFps: 30, idleMs: 8_000, folkShare: 0.5 };

export function powerProfile(saver: boolean = useSettings.getState().batterySaver): PowerProfile {
  return saver ? POWER_SAVER : POWER_NORMAL;
}
