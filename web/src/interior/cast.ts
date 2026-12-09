// Who stands where inside (DEC-088, DEC-079): the engine's place view says who
// is present and how (`here_as`: presiding, member, works, visitor); the
// recipe's `cast` maps that to spot roles in order of preference, and people
// take the first free spot of a role in the recipe's order. Nobody is placed
// by office or name (DEC-098). Extra people stand on free floor near the
// door, as many as fit with room to walk (a crowd never rings the door; the
// rest are in the room's list); staff roles nobody present takes (`extras`:
// the clerk, the cook) are drawn as scenery, like the street's townsfolk: no
// name, no conversation.
// Presentation only: this decides where people stand, never who is there.
import type { Facing, HotspotDef, InteriorRecipe, SpotDef } from "../../../tools/pixelkit/art/mandate/interiorsRecipes";

import { BLOCKED, playerSeat, seatedSpots, seatRoute } from "./seat";

export { BLOCKED };

export interface CastPerson {
  /** `c<id>` for someone stored, `a<slot>` for a passer-by. */
  key: string;
  /** The place view's `here_as` for them. */
  hereAs: string;
}

export interface Placement {
  /** The person's key, or `x:<spot id>` for a scenery extra. */
  key: string;
  /** The spot they took, or null for someone standing on free floor. */
  spot: string | null;
  role: string;
  x: number;
  y: number;
  facing: Facing;
  pose: "stand" | "sit";
  /** Scenery staff (not a person the engine knows). */
  extra: boolean;
}

export interface CastRoom {
  cols: number;
  rows: number;
  walk: Uint8Array;
  door: { x: number; y: number };
  spots: readonly SpotDef[];
  hotspots: readonly HotspotDef[];
}

export interface CastOptions {
  /** Fill every staff spot nobody took with scenery (by day); otherwise the first of each extra role only (evening). */
  fullStaff?: boolean;
}

/**
 * The order people take spots in (stable otherwise): whoever has a word to have with the player here (an arc's
 * talk beat, the place view's `talks_here`) first, so they take the first spot of their kind (the steward's
 * corner, which its talk hotspot faces); then whoever has something for the player (the "!"), so a crowd too
 * large to draw never leaves them out.
 */
export function rankCast(people: readonly CastPerson[], talks: ReadonlySet<string>, news: ReadonlySet<string>): CastPerson[] {
  const rank = (key: string) => (talks.has(key) ? 2 : 0) + (news.has(key) ? 1 : 0);
  return [...people].sort((a, b) => rank(b.key) - rank(a.key));
}

/**
 * Place the people present on the room's spots (`recipe.cast`, in the
 * recipe's spot order), then the scenery staff, then anyone left over on
 * free floor nearest the door, as many as stand there comfortably: the door
 * and the tiles round it, hotspot stands and the way to the player's desk kept
 * clear, room round each, and every floor tile still reachable from the door.
 * Those who do not fit are not drawn (the list has them). Deterministic for
 * the same inputs.
 */
export function castRoom(room: CastRoom, recipe: Pick<InteriorRecipe, "cast" | "extras">, people: readonly CastPerson[], opts: CastOptions = {}): Placement[] {
  const free = seatedSpots(room).filter((s) => s.role !== "player");
  const taken = new Set<string>();
  const out: Placement[] = [];
  const over: CastPerson[] = [];
  const place = (key: string, s: SpotDef, extra: boolean) => {
    taken.add(s.id);
    out.push({ key, spot: s.id, role: s.role, x: s.x, y: s.y, facing: s.facing, pose: s.pose ?? "stand", extra });
  };
  for (const p of people) {
    const roles = recipe.cast[p.hereAs as keyof InteriorRecipe["cast"]] ?? recipe.cast.visitor ?? [];
    let spot: SpotDef | undefined;
    for (const role of roles) {
      spot = free.find((s) => s.role === role && !taken.has(s.id));
      if (spot) break;
    }
    if (spot) place(p.key, spot, false);
    else over.push(p);
  }
  for (const role of recipe.extras) {
    const open = free.filter((s) => s.role === role && !taken.has(s.id));
    const anyone = out.some((o) => o.role === role);
    const n = opts.fullStaff ? open.length : anyone ? 0 : Math.min(1, open.length);
    for (const s of open.slice(0, n)) place(`x:${s.id}`, s, true);
  }
  if (over.length > 0) {
    const { cols } = room;
    const used = new Set(out.map((o) => o.y * cols + o.x));
    // Kept clear: the door and the tiles round it (the way in), every spot and hotspot stand, and the way to
    // the player's desk.
    const keep = new Set<number>();
    for (let dy = -DOOR_CLEAR; dy <= DOOR_CLEAR; dy++) for (let dx = -DOOR_CLEAR; dx <= DOOR_CLEAR; dx++) keep.add((room.door.y + dy) * cols + room.door.x + dx);
    for (const s of room.spots) keep.add(s.y * cols + s.x);
    for (const h of room.hotspots) keep.add(h.stand.y * cols + h.stand.x);
    const ps = playerSeat(room);
    for (const t of ps ? seatRoute(room, ps.seat) : []) keep.add(t.y * cols + t.x);
    // A loose person stands with room round them (nobody else loose on the eight tiles about), never cuts off
    // any floor the player could reach from the door, and has a free tile beside them to be talked to from.
    // Whoever does not fit comfortably is not drawn: the room's list (DEC-051) still has everyone here.
    const loose: number[] = [];
    let reach = reachable(room, used);
    for (const i of floorFromDoor(room)) {
      if (loose.length >= over.length) break;
      if (used.has(i) || keep.has(i) || !reach[i]) continue;
      const x = i % cols;
      const y = (i - x) / cols;
      if (loose.some((j) => Math.max(Math.abs((j % cols) - x), Math.abs(Math.floor(j / cols) - y)) < 2)) continue;
      used.add(i);
      const after = reachable(room, used);
      const cut = reach.some((r, k) => r === 1 && !used.has(k) && after[k] === 0);
      const beside = NEIGHBOURS.some(([dx, dy]) => {
        const nx = x + dx;
        const ny = y + dy;
        return nx >= 0 && ny >= 0 && nx < cols && ny < room.rows && after[ny * cols + nx] === 1;
      });
      if (cut || !beside) {
        used.delete(i);
        continue;
      }
      loose.push(i);
      reach = after;
    }
    loose.forEach((i, k) => {
      const p = over[k] as CastPerson;
      out.push({ key: p.key, spot: null, role: "public", x: i % cols, y: Math.floor(i / cols), facing: "up", pose: "stand", extra: false });
    });
  }
  return out;
}

/** How far round the door (in tiles, every way) nobody stands loose. */
const DOOR_CLEAR = 1;
const NEIGHBOURS = [
  [0, -1],
  [-1, 0],
  [1, 0],
  [0, 1],
] as const;

/** The tiles the player can walk to from the door (1), with the `taken` tiles stood on. */
function reachable(room: Pick<CastRoom, "cols" | "rows" | "walk" | "door">, taken: ReadonlySet<number>): Uint8Array {
  const { cols, rows, walk } = room;
  const seen = new Uint8Array(cols * rows);
  const start = room.door.y * cols + room.door.x;
  seen[start] = 1;
  const queue = [start];
  for (let q = 0; q < queue.length; q++) {
    const i = queue[q] as number;
    const x = i % cols;
    const y = (i - x) / cols;
    for (const [dx, dy] of NEIGHBOURS) {
      const nx = x + dx;
      const ny = y + dy;
      if (nx < 0 || ny < 0 || nx >= cols || ny >= rows) continue;
      const j = ny * cols + nx;
      if (seen[j] || walk[j] === BLOCKED || taken.has(j)) continue;
      seen[j] = 1;
      queue.push(j);
    }
  }
  return seen;
}

/** Floor tiles (not seats, not blocked) in breadth-first order from the door. */
export function floorFromDoor(room: Pick<CastRoom, "cols" | "rows" | "walk" | "door">): number[] {
  const { cols, rows, walk } = room;
  const start = room.door.y * cols + room.door.x;
  const seen = new Uint8Array(cols * rows);
  const order: number[] = [];
  const queue = [start];
  seen[start] = 1;
  while (queue.length) {
    const i = queue.shift() as number;
    if (walk[i] === 1) order.push(i);
    const x = i % cols;
    const y = (i - x) / cols;
    for (const [dx, dy] of [
      [0, -1],
      [-1, 0],
      [1, 0],
      [0, 1],
    ] as const) {
      const nx = x + dx;
      const ny = y + dy;
      if (nx < 0 || ny < 0 || nx >= cols || ny >= rows) continue;
      const j = ny * cols + nx;
      if (seen[j] || walk[j] === BLOCKED) continue;
      seen[j] = 1;
      queue.push(j);
    }
  }
  return order;
}
