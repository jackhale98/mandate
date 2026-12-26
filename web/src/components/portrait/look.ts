// A person's look (the pixel-art character the street draws), as one number
// (tools/pixelkit art/mandate/dress): who they are, what their work has them
// wear, and whether they have gone grey. The face is a stable pick from the
// key the UI knows them by (`c<id>` for someone stored, `a<slot>` for a
// passer-by) and the run's seed, so it is theirs for the whole run, in the
// street, in a room, on the map and in every portrait, and another run's
// people look like others. Their work and their age are the engine's
// (`role_key`, `elder`): someone who wins a seat dresses for it. The engine
// stores no appearance (PIXEL_ART_TOOL §3.5). A passer-by met becomes someone
// stored under a new key; the street keeps the walker, and `keepLook` tells
// everything else so, for this run. Presentation only.
import { dressOf, lookNumber, PERSONS } from "../../../../tools/pixelkit/art/mandate/dress";

/** What a look is drawn from: the part of `PersonRefView` (or a notebook row, or an opening's cast) that shows. */
export interface Seen {
  id: number | null;
  ambient_slot?: number | null;
  role_key: string;
  elder: boolean;
}

/** A stable small hash of a string (FNV-1a). */
function hash(s: string): number {
  let h = 0x811c9dc5;
  for (let i = 0; i < s.length; i++) {
    h ^= s.charCodeAt(i);
    h = Math.imul(h, 0x01000193) >>> 0;
  }
  // The low bits are what is used: fold the high ones in.
  h ^= h >>> 15;
  h = Math.imul(h, 0x85ebca6b) >>> 0;
  return (h ^ (h >>> 13)) >>> 0;
}

/** The run's seed: its people are its own. */
let run = "";
/** Whose face someone keeps instead of their key's: the passer-by they were when met. */
const kept = new Map<string, number>();

/** The run (or the draft of one) on screen; another one starts with nobody met. */
export function setLookRun(seed: string) {
  if (seed === run) return;
  run = seed;
  kept.clear();
}

/** The person behind a key: the low part of every look of theirs. */
const faceOf = (key: string): number => kept.get(key) ?? hash(`${run}:${key}`) % PERSONS;

/** The key for a person in the engine's terms (a stored id, or a passer-by's slot). */
export function personKey(p: { id: number | null; ambient_slot?: number | null }): string | null {
  return p.id !== null ? `c${p.id}` : p.ambient_slot != null ? `a${p.ambient_slot}` : null;
}

/** How someone looks (the renderer's walker `variant`, a number for `lookFromSeed`). */
export function lookOf(p: Seen): number {
  return lookNumber(faceOf(personKey(p) ?? "nobody"), dressOf(p.role_key), p.elder);
}

/** Someone nobody can know or talk to, filling a room or a street. */
export function extraLook(key: string): number {
  return lookNumber(faceOf(key));
}

/** Someone now known by `key` keeps the face in `look` (a passer-by met). */
export function keepLook(key: string, look: number) {
  if (look >= 0 && look % PERSONS !== faceOf(key)) kept.set(key, look % PERSONS);
}

/** Tests only: forget kept looks and the run. */
export function resetLooks() {
  kept.clear();
  run = "";
}
