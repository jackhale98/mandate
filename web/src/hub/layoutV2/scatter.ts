// Town layout v2: the town's dressing (pixel art round 10): parked cars, post
// boxes, shelters, café tables, washing lines, flower beds, hay, sheep, beach
// huts, ducks. Cosmetic only.
//
// `scatterOf(plan)` is a pure function of the plan (its own keyed hashes, no
// shared stream): what could stand where, in a fixed order. `placeScatter`
// keeps what the town's state leaves room for: the dress pass calls it last,
// so faults, disasters, laws' works and pitches take their ground first, and
// nothing they do moves the rest or adds to it. It never stands on a plot, a
// roof's shade, a doorstep, a street end, a crossing or another prop, and what
// blocks walking never closes a way, whatever stands on the plots
// (`opensAround`).
import { mix } from "../rng";
import { Terrain, type PropKind, type TownProp } from "../townLayout";
import { spotCells } from "./dressing";
import { valueNoise } from "./imath";
import type { TownPlan } from "./plan";
import { WaterKind } from "./work";

interface Scatter {
  prop: TownProp;
  /** Cells it covers, west to east. */
  cells: number[];
}

/** Rows above a plot its building can cover (the dressing's `ROOF_HIDES`). */
const ROOF_HIDES = 3;

/** Kinds a walker passes over or through (low, on the ground); every other kind blocks its cells. */
const FLAT = new Set<PropKind>(["flowers", "bush", "rock", "flower_bed", "cat", "pigeons", "ducks", "buoy", "boat"]);

/** How many spots of each kind the engine asks for (`faults.jsonc` `spot.slots`; a law's stops and greens come after a fault's). */
const SPOT_SLOTS: Readonly<Record<string, readonly number[]>> = { pavement: [6], kerb: [4], road: [5], stop: [1, 2, 3], green: [3, 7] };

/** Ground dressed cell by cell (the streets' furniture and the cars have their own passes). */
const DRESSED = new Set<number>([Terrain.Park, Terrain.Grass, Terrain.Field, Terrain.Yard, Terrain.Quay, Terrain.Sand, Terrain.Water]);

/** Colours of the parked cars (`car` lists each facing left, a van last, then the same facing right). */
const CARS = 5;
const CAR_KINDS = CARS + 1;

/** The dressing of a plan, and its ground as the dressing found it (1: blocked, plots included). */
interface Dressing {
  all: Scatter[];
  ground: Uint8Array;
}
const scattered = new WeakMap<TownPlan, Dressing>();

/** What dresses the town, in the order it is placed. */
export const scatterOf = (plan: TownPlan): readonly Scatter[] => dressingOf(plan).all;

function dressingOf(plan: TownPlan): Dressing {
  const hit = scattered.get(plan);
  if (hit) return hit;
  // What blocks walking stands only where the ground round it joins up both with every plot built and with every plot open.
  const { width: W, height: H } = plan;
  const open = groundSolid(plan, plan.terrain);
  const ground = open.slice();
  for (const p of plan.plots) for (let y = p.y; y < p.y + p.h; y++) for (let x = p.x; x < p.x + p.w; x++) ground[y * W + x] = 1;
  const built = ground.slice();
  const all = scatter(plan).filter((s) => {
    if (!s.prop.blocks) return true;
    if (s.cells.some((c) => built[c] || open[c]) || !opensAround(built, s.cells, W, H) || !opensAround(open, s.cells, W, H)) return false;
    for (const c of s.cells) built[c] = open[c] = 1;
    return true;
  });
  const out = { all, ground };
  scattered.set(plan, out);
  return out;
}

/** The cells of a town's ground that block walking (1), from its terrain now and what its plan stands on it. */
export function groundSolid(plan: TownPlan, terrain: ArrayLike<number>): Uint8Array {
  const { width: W, height: H } = plan;
  const solid = new Uint8Array(W * H);
  for (let c = 0; c < W * H; c++) {
    const t = terrain[c] as number;
    const wk = plan.water[c] as number;
    const wet = (wk === WaterKind.River || wk === WaterKind.Sea || wk === WaterKind.Lake) && t !== Terrain.Bridge && t !== Terrain.Pier;
    solid[c] =
      t === Terrain.Building ||
      t === Terrain.Door ||
      t === Terrain.Water ||
      t === Terrain.Creek ||
      t === Terrain.Rock ||
      t === Terrain.Embankment ||
      t === Terrain.Rail ||
      t === Terrain.Pit ||
      wet ||
      plan.blocked[c]
        ? 1
        : 0;
  }
  // Viaducts carry the railway, not walkers.
  for (const k of plan.connectors) if (k.kind === "viaduct") for (let y = k.y; y < k.y + k.h; y++) for (let x = k.x; x < k.x + k.w; x++) if (terrain[y * W + x] === Terrain.Rail) solid[y * W + x] = 1;
  return solid;
}

function scatter(plan: TownPlan): Scatter[] {
  const W = plan.width;
  const H = plan.height;
  const N = W * H;
  const out: Scatter[] = [];
  const at = (x: number, y: number) => (x < 0 || y < 0 || x >= W || y >= H ? -1 : (plan.terrain[y * W + x] as number));
  /** 0..999 for a cell and a purpose. */
  const pm = (x: number, y: number, salt: number) => mix(plan.seed, 0x5ca7, salt, x, y) % 1000;
  const pick = (x: number, y: number, salt: number) => mix(plan.seed, 0x9d1c, salt, x, y) & 0xffff;

  // ---- ground nothing here may take
  const taken = new Uint8Array(N);
  const mark = (x: number, y: number, w: number, h: number) => {
    for (let yy = Math.max(0, y); yy < Math.min(H, y + h); yy++) for (let xx = Math.max(0, x); xx < Math.min(W, x + w); xx++) taken[yy * W + xx] = 1;
  };
  for (const p of plan.plots) {
    mark(p.x, p.y - ROOF_HIDES, p.w, p.h + p.setback + ROOF_HIDES);
    // The doorstep and a step either side of it (people stop there).
    mark((p.front % W) - 1, Math.floor(p.front / W), 3, 1);
  }
  for (const e of plan.streetEnds) mark(e.x - 1, e.y - 1, e.w + 2, e.h + 2);
  for (const k of plan.connectors) mark(k.x - 1, k.y - 1, k.w + 2, k.h + 2);
  for (const d of plan.districts) mark((d.street % W) - 1, Math.floor(d.street / W) - 1, 3, 3);
  for (let c = 0; c < N; c++) if (plan.blocked[c]) taken[c] = 1;
  for (const p of plan.props) taken[p.y * W + p.x] = 1;
  // The spots faults and laws' marks may come to: a fault never sweeps a post box off its corner.
  for (const d of plan.districts) for (const [kind, counts] of Object.entries(SPOT_SLOTS)) for (const n of counts) for (const c of spotCells(plan, d.index, kind, n)) taken[c] = 1;

  const wet = (c: number) => {
    const k = plan.water[c] as number;
    return k === WaterKind.River || k === WaterKind.Sea || k === WaterKind.Lake;
  };
  const free = (x: number, y: number, w: number, ...ts: number[]) => {
    for (let i = 0; i < w; i++) {
      const c = y * W + x + i;
      if (x + i < 0 || x + i >= W || y < 0 || y >= H || taken[c] || !ts.includes(plan.terrain[c] as number)) return false;
    }
    return true;
  };
  /** Stand a prop `w` cells wide with its left cell at (x, y), keeping `gap` cells round it clear of the rest. */
  const put = (kind: PropKind, x: number, y: number, w: number, variant: number, gap = 0) => {
    const cells = Array.from({ length: w }, (_, i) => y * W + x + i);
    out.push({ prop: { kind, x, y, blocks: !FLAT.has(kind), variant }, cells });
    mark(x - gap, y - gap, w + 2 * gap, 1 + 2 * gap);
  };
  const kindOf = (c: number) => plan.districts[plan.district[c] as number]?.kind ?? "";
  const countryside = (c: number) => (plan.district[c] as number) < 0 || kindOf(c) === "rural";
  const built = (c: number) => {
    const k = kindOf(c);
    return k === "core" || k === "inner";
  };
  /** Pavement straight along a road: the side of it the road is on, or null (a corner, a crossing of two streets). */
  const kerb = (x: number, y: number): "n" | "s" | "e" | "w" | null => {
    if (at(x, y) !== Terrain.Pavement) return null;
    const n = at(x, y - 1) === Terrain.Road;
    const s = at(x, y + 1) === Terrain.Road;
    const e = at(x + 1, y) === Terrain.Road;
    const w = at(x - 1, y) === Terrain.Road;
    if (Number(n) + Number(s) + Number(e) + Number(w) !== 1) return null;
    return n ? "n" : s ? "s" : e ? "e" : "w";
  };

  // ---- the streets' furniture, a neighbourhood at a time: its shelter, its post box, its phone box, in the first free
  // places nearest its middle street, then bins and bicycles along the kerbs
  const kerbs = new Map<number, { x: number; y: number; k: number; side: string }[]>();
  for (let y = 1; y < H - 1; y++) {
    for (let x = 1; x < W - 1; x++) {
      const c = y * W + x;
      const d = plan.district[c] as number;
      if (d < 0 || taken[c] || plan.terrain[c] !== Terrain.Pavement) continue;
      const side = kerb(x, y);
      if (!side) continue;
      const s = plan.districts[d]?.street ?? 0;
      const list = kerbs.get(d) ?? [];
      list.push({ x, y, k: Math.abs(x - (s % W)) + Math.abs(y - Math.floor(s / W)), side });
      kerbs.set(d, list);
    }
  }
  for (const d of plan.districts) {
    const list = (kerbs.get(d.index) ?? []).sort((a, b) => a.k - b.k || a.y - b.y || a.x - b.x);
    if (d.kind === "rural" || list.length < 12) continue;
    // A shelter: two kerb cells along an east–west street with the road in front of it, on a main road where there is one.
    const stops = list.filter((c) => c.side === "s" && kerb(c.x + 1, c.y) === "s" && free(c.x, c.y, 2, Terrain.Pavement));
    const stop = stops.find((c) => plan.mainRoad[(c.y + 1) * W + c.x]) ?? stops[0];
    if (stop) put("shelter", stop.x, stop.y, 2, 0, 1);
    const single = (kind: PropKind, from: number, variant = 0) => {
      const spot = list.slice(Math.min(from, list.length >> 1)).find((c) => free(c.x, c.y, 1, Terrain.Pavement));
      if (spot) put(kind, spot.x, spot.y, 1, variant, 1);
    };
    single("post_box", 6 + (pick(d.index, 1, 1) % 10));
    if (d.kind === "core" || (d.kind === "inner" && pick(d.index, 2, 2) % 2 === 0)) single("phone_box", 18 + (pick(d.index, 3, 3) % 12));
    if (d.kind === "core") single("notice_board", 10);
    for (const c of list) {
      if (!free(c.x, c.y, 1, Terrain.Pavement)) continue;
      const r = pm(c.x, c.y, 11);
      if (r < 22) put("bin", c.x, c.y, 1, 0, 1);
      else if (r < (built(c.y * W + c.x) ? 40 : 28)) put("bicycles", c.x, c.y, 1, pick(c.x, c.y, 12), 1);
    }
  }

  // ---- café tables beside the doors of the diner, the hotel and some shops
  for (const p of plan.plots) {
    const fx = p.front % W;
    const fy = Math.floor(p.front / W);
    const always = p.kind === "diner" || p.kind === "hotel";
    if (!always && !(p.kind === "shop" && pm(fx, fy, 21) < 220)) continue;
    let set = 0;
    for (const x of [fx + 2, fx - 2]) {
      if (set >= (always ? 2 : 1)) break;
      if (x < p.x || x >= p.x + p.w || !free(x, fy, 1, Terrain.Pavement, Terrain.Plaza, Terrain.Yard)) continue;
      put("cafe", x, fy, 1, pick(fx, fy, 22));
      set++;
    }
  }

  // ---- parked cars: along straight kerbs, away from corners and doors, one to a stretch
  for (let y = 2; y < H - 2; y++) {
    for (let x = 2; x < W - 3; x++) {
      const c = y * W + x;
      if (plan.terrain[c] !== Terrain.Road || taken[c] || plan.streetAxis[c]) continue;
      const main = plan.mainRoad[c] ? 0.4 : 1;
      const busy = countryside(c) ? 15 : 70;
      if (pm(x, y, 31) >= busy * main) continue;
      const road = (dx: number, dy: number) => at(x + dx, y + dy) === Terrain.Road;
      const pave = (dx: number, dy: number) => at(x + dx, y + dy) === Terrain.Pavement;
      const s = [-1, 0, 1, 2].every((dx) => pave(dx, 1)) && [-1, 0, 1, 2].every((dx) => road(dx, -1) && road(dx, 0));
      const n = !s && [-1, 0, 1, 2].every((dx) => pave(dx, -1)) && [-1, 0, 1, 2].every((dx) => road(dx, 1) && road(dx, 0));
      if ((s || n) && free(x, y, 2, Terrain.Road)) {
        // A van now and then, more by the works. Each side of the road faces its own way.
        const van = pick(x, y, 32) % (kindOf(c) === "industrial" ? 2 : 7) === 0;
        put("car", x, y, 2, (van ? CARS : pick(x, y, 33) % CARS) + (s ? CAR_KINDS : 0), 2);
        continue;
      }
      const side = (dx: number) => [-1, 0, 1].every((dy) => pave(dx, dy)) && [-1, 0, 1].every((dy) => road(-dx, dy) && road(0, dy));
      if ((side(1) || side(-1)) && free(x, y, 1, Terrain.Road)) put("car_end", x, y, 1, pick(x, y, 34) % CARS, 2);
    }
  }

  // ---- parks: swings and a slide in each one large enough, flower beds, flowers, a cat
  const seen = new Uint8Array(N);
  for (let s = 0; s < N; s++) {
    if (seen[s] || plan.terrain[s] !== Terrain.Park) continue;
    const q = [s];
    seen[s] = 1;
    for (let i = 0; i < q.length; i++) {
      const c = q[i] as number;
      const x = c % W;
      for (const n of [x > 0 ? c - 1 : -1, x < W - 1 ? c + 1 : -1, c - W, c + W]) {
        if (n < 0 || n >= N || seen[n] || plan.terrain[n] !== Terrain.Park) continue;
        seen[n] = 1;
        q.push(n);
      }
    }
    if (q.length < 24) continue;
    const start = pick(s % W, Math.floor(s / W), 41) % q.length;
    const inside = (c: number) => at(c % W, Math.floor(c / W) - 1) === Terrain.Park && at(c % W, Math.floor(c / W) + 1) === Terrain.Park;
    const spot = (w: number) => {
      for (let i = 0; i < q.length; i++) {
        const c = q[(start + i) % q.length] as number;
        if (inside(c) && free(c % W, Math.floor(c / W), w, Terrain.Park)) return c;
      }
      return -1;
    };
    for (const kind of ["swings", "slide"] as const) {
      const c = spot(2);
      if (c >= 0) put(kind, c % W, Math.floor(c / W), 2, pick(c, 0, 42), 1);
    }
  }

  // ---- the green, the fields, the yards, the sand and the water, cell by cell
  const flock = (plan.seed ^ 0xf10c) >>> 0;
  const meadow = (plan.seed ^ 0x3ead0) >>> 0;
  for (let y = 1; y < H - 1; y++) {
    for (let x = 1; x < W - 1; x++) {
      const c = y * W + x;
      if (taken[c]) continue;
      const t = plan.terrain[c] as number;
      if (!DRESSED.has(t)) continue;
      const r = pm(x, y, 51);
      // Over every bar below (the highest is a beach hut's): the ground stays bare.
      if (r >= 420) continue;
      const v = pick(x, y, 52);
      switch (t) {
        case Terrain.Park:
          if (r < 45) put("flower_bed", x, y, 1, v, 1);
          else if (r < 95) put("flowers", x, y, 1, v);
          else if (r < 135) put("bush", x, y, 1, v);
          else if (r < 140) put("cat", x, y, 1, v, 2);
          break;
        case Terrain.Grass: {
          if (wet(c)) break;
          if (countryside(c)) {
            // Sheep and cows in loose flocks (a kind to a field), flowers where the meadow is thick, scrub and stones elsewhere.
            const f = valueNoise(flock, x, y, 9);
            const m = valueNoise(meadow, x, y, 5);
            if (f > 700 && r < 170 && at(x + 1, y) === Terrain.Grass && at(x - 1, y) === Terrain.Grass) put(valueNoise(flock + 1, x, y, 40) > 540 ? "cow" : "sheep", x, y, 1, v, 1);
            else if (m > 690 && r < 150) put("flowers", x, y, 1, v);
            else if (r < 25) put("bush", x, y, 1, v);
            else if (r < 34) put("rock", x, y, 1, v);
            break;
          }
          // Behind the homes: washing on the line, bushes, flowers, a cat asleep.
          if (r < 60 && at(x, y - 1) !== Terrain.Road && at(x, y + 1) !== Terrain.Pavement && free(x, y, 2, Terrain.Grass)) put("washing", x, y, 2, v, 2);
          else if (r < 130) put("bush", x, y, 1, v);
          else if (r < 200) put("flowers", x, y, 1, v);
          else if (r < 208) put("cat", x, y, 1, v, 3);
          break;
        }
        case Terrain.Field:
          if (r < 26) put("hay", x, y, 1, v, 2);
          else if (r < 31) put("scarecrow", x, y, 1, 0, 4);
          break;
        case Terrain.Yard:
          if (kindOf(c) === "industrial" || kindOf(c) === "waterfront") {
            if (r < 60) put("crates", x, y, 1, v, 1);
          } else if (r < 14) put("crates", x, y, 1, v, 1);
          else if (r < 26) put("bicycles", x, y, 1, v, 1);
          else if (r < 34) put("cat", x, y, 1, v, 3);
          else if (r < 60) put("bush", x, y, 1, v, 1);
          break;
        case Terrain.Quay:
          if (r < 70) put("crates", x, y, 1, v, 1);
          break;
        case Terrain.Sand: {
          // Huts along the top of the beach, parasols below, boats drawn up between them.
          const back = ![at(x, y - 1), at(x, y - 2), at(x - 1, y), at(x + 1, y), at(x, y + 1)].includes(Terrain.Water);
          const inland = at(x, y - 1) !== Terrain.Sand;
          if (back && inland && r < 420) put("beach_hut", x, y, 1, v);
          else if (back && r < 110 && free(x, y, 2, Terrain.Sand)) put("parasol", x, y, 1, v, 1);
          else if (r < 140 && free(x, y, 2, Terrain.Sand)) put("rowboat", x, y, 1, v, 2);
          else if (r < 170) put("rock", x, y, 1, v);
          break;
        }
        case Terrain.Water: {
          const land = [1, 2].some((k) => [at(x - k, y), at(x + k, y), at(x, y - k), at(x, y + k)].some((n) => n !== Terrain.Water && n >= 0));
          const sea = plan.water[c] === WaterKind.Sea;
          if (land) {
            if (!sea && r < 22) put("ducks", x, y, 1, v, 3);
          } else if (sea ? r < 5 : plan.water[c] === WaterKind.Lake && r < 4) put("boat", x, y, 1, v, 4);
          else if (sea && r < 7) put("buoy", x, y, 1, 0, 4);
          break;
        }
        default:
          break;
      }
    }
  }
  return out;
}

/** The eight cells round a block of cells in order, so that neighbours in the list touch by a side. */
function ring(cells: readonly number[], W: number, H: number): number[] {
  const x0 = (cells[0] as number) % W;
  const y = Math.floor((cells[0] as number) / W);
  const x1 = x0 + cells.length - 1;
  const at = (x: number, yy: number) => (x < 0 || yy < 0 || x >= W || yy >= H ? -1 : yy * W + x);
  const out: number[] = [];
  for (let x = x0 - 1; x <= x1 + 1; x++) out.push(at(x, y - 1));
  out.push(at(x1 + 1, y));
  for (let x = x1 + 1; x >= x0 - 1; x--) out.push(at(x, y + 1));
  out.push(at(x0 - 1, y));
  return out;
}

/** Whether the open ground round some cells still joins up without them: its open cells make one unbroken run of the ring. */
export function opensAround(solid: Uint8Array, cells: readonly number[], W: number, H: number): boolean {
  const open = ring(cells, W, H).map((c) => c >= 0 && !solid[c]);
  let breaks = 0;
  for (let i = 0; i < open.length; i++) if (open[i] && !open[(i + 1) % open.length]) breaks++;
  return breaks <= 1;
}

/**
 * The dressing a town's state leaves room for: none on a cell in `used` (faults, disasters, laws, works, pitches), and
 * nothing that blocks walking beside what the state blocks (an open hole's cordon) where the two would close the way.
 * Marks what it blocks in `solid`, and says which cells those are.
 */
export function placeScatter(plan: TownPlan, solid: Uint8Array, used: (cell: number) => boolean): { props: TownProp[]; blocked: Uint8Array } {
  const { all, ground } = dressingOf(plan);
  const { width: W, height: H } = plan;
  const props: TownProp[] = [];
  const blocked = new Uint8Array(W * H);
  for (const s of all) {
    if (s.cells.some(used)) continue;
    if (s.prop.blocks) {
      if (s.cells.some((c) => solid[c])) continue;
      const beside = ring(s.cells, W, H).some((c) => c >= 0 && solid[c] && !ground[c] && !blocked[c]);
      if (beside && !opensAround(solid, s.cells, W, H)) continue;
      for (const c of s.cells) solid[c] = blocked[c] = 1;
    }
    props.push(s.prop);
  }
  return { props, blocked };
}
