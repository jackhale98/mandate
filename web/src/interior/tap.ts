// What a tap inside a room lands on, first among the hotspots and someone's figure (or name tag).
// A figure's box reaches above its tile (a standing figure is taller than the tile), and a name tag floats
// above the figure, so either can lie over a hotspot's tiles (a desk, the cabinet with the accounts). There the
// hotspot wins: a hotspot must always be reachable by a tap. A tap on someone's own tile still talks to them,
// and a tag over the thing they are at (the editor behind their desk, a caller at it) is still theirs. Pure
// (room pixels in, a target out), so it is unit-tested; ./interiorView calls it.
import { ANCHOR } from "../../../tools/pixelkit/art/mandate/pack";
import type { HotspotDef } from "../../../tools/pixelkit/art/mandate/interiorsRecipes";
import { isSeatHotspot, type SeatRoom } from "./seat";

/** A tile's size in room pixels. */
export const TILE_PX = 16;

export interface TapPerson {
  key: string;
  x: number;
  y: number;
  extra?: boolean;
}

export type TapTarget = { kind: "person"; key: string } | { kind: "hotspot"; id: string } | null;

/** Whether tile (tx, ty) is one of a hotspot's (or, for one against the back wall, the wall above it). */
function onHotspot(h: HotspotDef, tx: number, ty: number): boolean {
  if (tx < h.x || tx >= h.x + h.w) return false;
  return (ty >= h.y && ty < h.y + h.h) || (ty < 0 && h.y === 0);
}

/** Someone (not scenery) standing or sitting on tile (tx, ty). */
const standsOn = (people: readonly TapPerson[], tx: number, ty: number) => people.some((p) => !p.extra && Math.floor(p.x) === tx && Math.floor(p.y) === ty);

/**
 * The hotspot whose tile (tx, ty) is, unless somebody is on that very tile (a tap there is theirs). Your own
 * desk counts its seat too.
 */
function hotspotUnder(room: Pick<SeatRoom, "cols" | "walk">, hotspots: readonly HotspotDef[], people: readonly TapPerson[], tx: number, ty: number): string | null {
  if (standsOn(people, tx, ty)) return null;
  // Your own desk: its seat and the desk in front of it.
  const own = hotspots.find((h) => isSeatHotspot(room, h) && ((tx >= h.x && tx < h.x + h.w && ty >= h.y && ty < h.y + h.h) || (tx === h.stand.x && ty === h.stand.y)));
  if (own) return own.id;
  return hotspots.find((h) => onHotspot(h, tx, ty))?.id ?? null;
}

/**
 * `px`, `py` are room pixels from the floor's top-left corner. `people` are as drawn (tile units, fractional
 * while walking). Returns the hotspot or person the tap is on, or null (the door, the floor and things on the
 * wall are the view's own).
 */
export function tapTarget(room: Pick<SeatRoom, "cols" | "walk">, hotspots: readonly HotspotDef[], people: readonly TapPerson[], px: number, py: number): TapTarget {
  const tx = Math.floor(px / TILE_PX);
  const ty = Math.floor(py / TILE_PX);
  // A hotspot's tiles, unless somebody is on that very tile.
  const h = hotspotUnder(room, hotspots, people, tx, ty);
  if (h !== null) return { kind: "hotspot", id: h };
  // Someone: their figure's box (a seated one's upper half), the nearer (lower) figure first.
  for (const p of [...people].sort((a, b) => b.y - a.y)) {
    if (p.extra) continue;
    const x0 = p.x * TILE_PX;
    const top = p.y * TILE_PX + 14 - ANCHOR.y;
    if (px >= x0 + 2 && px < x0 + 14 && py >= top && py <= p.y * TILE_PX + 15) return { kind: "person", key: p.key };
  }
  return null;
}

/**
 * A tap on someone's name tag at room pixel (`px`, `py`): the tag is theirs, unless it lies over the tiles
 * of a hotspot they are not at (more than a tile from it), which then takes the tap. A tag never hides a
 * hotspot; the person stays tappable on the rest of the tag and on their own tile.
 */
export function tagTapTarget(room: Pick<SeatRoom, "cols" | "walk">, hotspots: readonly HotspotDef[], people: readonly TapPerson[], person: TapPerson, px: number, py: number): TapTarget {
  const tx = Math.floor(px / TILE_PX);
  const ty = Math.floor(py / TILE_PX);
  const id = hotspotUnder(room, hotspots, people, tx, ty);
  const h = id !== null ? hotspots.find((x) => x.id === id) : undefined;
  if (h) {
    const px0 = Math.floor(person.x);
    const py0 = Math.floor(person.y);
    const at = px0 >= h.x - 1 && px0 <= h.x + h.w && py0 >= h.y - 1 && py0 <= h.y + h.h;
    if (!at) return { kind: "hotspot", id: h.id };
  }
  return { kind: "person", key: person.key };
}
