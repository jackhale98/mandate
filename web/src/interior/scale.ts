// How big a room is drawn (M6 checklist, "Interiors: the room fills the phone"). A room is about square and a
// phone's view tall, so the room fits the width; it used to be drawn at a whole number of device pixels per
// art pixel no larger than the whole room allows, which on a 390 px phone at 2.625 device px per CSS px is 4
// (about three-quarters of the width). Now:
//
// - The side bands (the dark frame either side of the walls, `BAND.side` art px) may be cropped: the floor and
//   the walls are what must show. A whole number that fits them is used when it fills at least `INTEGER_SHARE`
//   of what the whole room could (the crispest: every art pixel the same number of device pixels). On that
//   phone it is 5, the room edge to edge with a pixel and a half of the frame cropped each side.
// - Otherwise, on a screen of two or more device px per CSS px, the room is drawn at the scale that fits it
//   exactly, sampled nearest-neighbour (./interiorView draws the room at one art pixel a pixel and scales that
//   once, so no seams). An art pixel is then N or N + 1 device pixels, a difference of half a CSS px or less,
//   which is not seen; the street already draws at CSS px scaled by such a ratio. At one device px per CSS px
//   (a desktop) the difference would show (a 1-and-2 px stripe), so there it stays a whole number.
// - Never more than `MAX_CSS_PER_ART` CSS px per art pixel: on a large desktop the room keeps a sensible size.
//
// Pure (sizes in, a scale out), so it is unit-tested.

export interface Size {
  w: number;
  h: number;
}

/** A whole-number scale is used when it fills at least this share of the room's exact fit. */
export const INTEGER_SHARE = 0.95;
/** At most this many CSS px per art pixel (a 208 px wide room: 832 CSS px). */
export const MAX_CSS_PER_ART = 4;
/** Below this many device px per CSS px a scale is always a whole number. */
const SMOOTH_DPR = 2;

/**
 * Device px per art pixel for a room `room` (art px) in a view `view` (device px) at `dpr` device px per CSS
 * px. `side` is the art px either side of the room that may be cropped (the frame beside the walls).
 */
export function roomZoom(view: Size, room: Size, dpr: number, side = 0): number {
  const cap = MAX_CSS_PER_ART * dpr;
  // The whole room, exactly.
  const fit = Math.min(view.w / room.w, view.h / room.h, cap);
  // The floor and walls (the side bands may be cropped), at a whole number.
  const whole = Math.floor(Math.min(view.w / Math.max(1, room.w - 2 * side), view.h / room.h, cap));
  if (whole >= 1 && whole >= fit * INTEGER_SHARE) return whole;
  if (dpr >= SMOOTH_DPR && fit >= 1) return fit;
  return Math.max(1, whole);
}
