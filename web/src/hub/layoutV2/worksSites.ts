// Works sites on the plan (DEC-099; M6 checklist, "The player's impact",
// "make it visible"): where a works the engine reports stands, laid out for
// the works art kit (tools/pixelkit/art/mandate/worksCompose: `WorksSite`).
// The engine decides the works, its kind, its ground and its stage
// (`TownLawMarkView.works`, mandate-protocol `law_marks`); here a ground is
// a rule over the static plan, so a site never moves while its works lasts:
//   - bank: a straight run of land along the water's edge (river, sea or
//     lake) in its neighbourhood, up to six cells, where the flood reaches
//     (DEC-099): the run nearest the neighbourhood's lowest-lying homes, the
//     ones a flood marks first (`lowestFirst`, the order the disaster dress
//     marks doorsteps in), a longer run winning over a nearer short one
//     cell for cell; with no homes, nearest its streets; with no run there,
//     the nearest such run in town within a short walk of its streets. The
//     wall stands on the run; the yard, the board and the ribbon on the
//     land behind it.
//   - quay (berths): a run of bank as above, nearest the place the works
//     serves (the port's door), else the neighbourhood's streets; the apron,
//     bollards and boats on the water's side of it.
//   - plot: the place's own plot (a works at a place: the building stays
//     and the works stand round it), else the neighbourhood's first plot of
//     land kept for building by fill rank (the town's own growth order),
//     the building (or the park) rising in it; the yard beside it on open
//     land.
//   - basin (a reservoir): the nearest free rectangle of open, unpaved
//     ground (five by four cells, else smaller; never on the square, a
//     pavement or a path) to the place it serves (the farm's
//     door), else to the neighbourhood's streets; its embankment ring runs
//     round the middles of its edge cells, the yard beside it.
//   - road: a straight strip of carriageway (one lane closed) on the
//     neighbourhood's street nearest its streets' cell.
// No works stands on the plan's furniture (stalls, benches, lamps, trees).
// Where the plan has no such ground, `worksSite` gives null and the dress
// shows the works' cue on its green spot (the engine's fallback).
import type { WorksSite } from "../../../../tools/pixelkit/art/mandate/worksCompose";
import { rectPieces, type CentrePx, type LinePiece } from "../../../../tools/pixelkit/art/mandate/worksLines";
import { Terrain, type PlotState } from "../townLayout";
import type { TownPlan } from "./plan";
import { WaterKind, type PlanPlot } from "./work";

/** A works as the dress reads it (`TownLawMarkView.works`): only what the view says. */
export interface DressWorksSite {
  id: number;
  /** The works' own kind (the building a plot's works rises as). */
  kind: string;
  /** The kit's kind (`flood_wall`, `levee`, `civic`, `housing`, `road`, `park`, `reservoir`, `berths`). */
  form: string;
  /** `bank`, `road`, `plot`, `basin`, `quay`. */
  ground: string;
  /** `approved`, `building`, `open`, `stalled`, `abandoned`. */
  stage: string;
  progress: number;
  months: number;
  seed: number;
}

/** A works laid on the plan: the site the kit composes on, and the plot it stands on. */
export interface PlacedWorks {
  site: WorksSite;
  /** The plot it stands on (a building's), or null (a bank, a road). */
  plot: number | null;
  /** The plot is a place's own: its building stays, the works stand round it. */
  keeps: boolean;
  /** Cells the site takes (no other mark stands on them). */
  cells: number[];
}

/** At most this many cells of wall along a bank, and of road closed. */
export const MAX_RUN = 6;
const MAX_ROAD = 8;
/** How far from a neighbourhood's streets a bank outside it may be (cells, Manhattan). */
const BANK_REACH = 14;

const isWater = (plan: TownPlan, c: number) => {
  const wk = plan.water[c] as number;
  return wk === WaterKind.River || wk === WaterKind.Sea || wk === WaterKind.Lake || plan.terrain[c] === Terrain.Water;
};

/** Ground a yard, a board or a wall may stand on. */
const OPEN = new Set<number>([Terrain.Grass, Terrain.Park, Terrain.Path, Terrain.Yard, Terrain.Plaza, Terrain.Quay, Terrain.Sand, Terrain.Field, Terrain.Garden, Terrain.Dirt, Terrain.Reeds, Terrain.Pavement, Terrain.Embankment]);

/** The plan's cells as the works read them: plot footprints, connectors, furniture, water. */
interface Ground {
  plan: TownPlan;
  /** 1: a plot's footprint (built or not), a connector or its margin, a street end, a blocked cell. */
  hard: Uint8Array;
  /** Plot index by footprint cell (-1 none). */
  plotAt: Int32Array;
}

const grounds = new WeakMap<TownPlan, Ground>();
function groundOf(plan: TownPlan): Ground {
  const hit = grounds.get(plan);
  if (hit) return hit;
  const W = plan.width;
  const H = plan.height;
  const hard = new Uint8Array(W * H);
  const plotAt = new Int32Array(W * H).fill(-1);
  const mark = (x: number, y: number, w: number, h: number, v = 1) => {
    for (let yy = Math.max(0, y); yy < Math.min(H, y + h); yy++) for (let xx = Math.max(0, x); xx < Math.min(W, x + w); xx++) hard[yy * W + xx] = v;
  };
  plan.plots.forEach((p, i) => {
    mark(p.x, p.y, p.w, p.h);
    for (let yy = p.y; yy < p.y + p.h; yy++) for (let xx = p.x; xx < p.x + p.w; xx++) if (xx >= 0 && yy >= 0 && xx < W && yy < H) plotAt[yy * W + xx] = i;
    if (p.front >= 0 && p.front < W * H) hard[p.front] = 1;
  });
  for (const k of plan.connectors) mark(k.x - 1, k.y - 1, k.w + 2, k.h + 2);
  for (const e of plan.streetEnds) mark(e.x, e.y, e.w, e.h);
  for (let c = 0; c < W * H; c++) if (plan.blocked[c]) hard[c] = 1;
  // The plan's furniture (a square's stalls and benches, lamps, trees): a works never stands on it.
  for (const p of plan.props) if (p.x >= 0 && p.y >= 0 && p.x < W && p.y < H) hard[p.y * W + p.x] = 1;
  const g = { plan, hard, plotAt };
  grounds.set(plan, g);
  return g;
}

/** The plot kinds that are homes. */
export const HOMES = new Set(["house", "terrace", "farmhouse", "cottage"]);

/** A district's homes: its plots of a residential kind with a doorstep (not places or landmarks); a district with none, its other plain plots. */
export function homesOf(plan: TownPlan, district: number): number[] {
  const plain = plan.plots.flatMap((p, i) => (p.district === district && p.place === null && !p.landmark && p.front >= 0 && p.front < plan.width * plan.height ? [i] : []));
  const homes = plain.filter((i) => HOMES.has((plan.plots[i] as PlanPlot).kind));
  return homes.length ? homes : plain;
}

/** A district's homes, the lowest-lying first (a flood's order), then by cell: a function of the plan. */
export function lowestFirst(plan: TownPlan, homes: number[]): number[] {
  const lv = (i: number) => (plan.elevation?.[(plan.plots[i] as PlanPlot).front] as number | undefined) ?? 0;
  return [...homes].sort((a, b) => lv(a) - lv(b) || (plan.plots[a] as PlanPlot).front - (plan.plots[b] as PlanPlot).front);
}

/** How many of the lowest-lying homes a flood wall is sited for (the first a flood's doorstep marks fall on). */
const FLOOD_REACH = 3;

/** Where a flood reaches first in a district: the doorsteps of its lowest-lying homes. */
export function floodReach(plan: TownPlan, district: number): number[] {
  return lowestFirst(plan, homesOf(plan, district))
    .slice(0, FLOOD_REACH)
    .map((i) => (plan.plots[i] as PlanPlot).front);
}

const manhattan = (W: number, a: number, b: number) => Math.abs((a % W) - (b % W)) + Math.abs(Math.floor(a / W) - Math.floor(b / W));

/**
 * The nearest free rectangle of open ground (no plot, no water, no other
 * mark), trying the sizes in order, its cells all within `reach` (Chebyshev)
 * of `near`; `extra(c)` lets more cells count as free (land kept for building).
 */
function yardNear(g: Ground, used: ReadonlySet<number>, near: readonly number[], sizes: readonly (readonly [number, number])[], reach: number, extra: (c: number) => boolean = () => false): { x: number; y: number; w: number; h: number } | null {
  const { plan } = g;
  const W = plan.width;
  const H = plan.height;
  const free = (c: number) => !used.has(c) && !isWater(plan, c) && ((g.hard[c] === 0 && OPEN.has(plan.terrain[c] as number)) || extra(c));
  const xs = near.map((c) => c % W);
  const ys = near.map((c) => Math.floor(c / W));
  const x0 = Math.min(...xs);
  const x1 = Math.max(...xs);
  const y0 = Math.min(...ys);
  const y1 = Math.max(...ys);
  const mid = near[Math.floor(near.length / 2)] as number;
  for (const [w, h] of sizes) {
    let best: { x: number; y: number; k: number } | null = null;
    for (let y = Math.max(0, y0 - reach - h + 1); y <= Math.min(H - h, y1 + reach); y++) {
      for (let x = Math.max(0, x0 - reach - w + 1); x <= Math.min(W - w, x1 + reach); x++) {
        let ok = true;
        for (let yy = y; ok && yy < y + h; yy++) for (let xx = x; ok && xx < x + w; xx++) if (!free(yy * W + xx)) ok = false;
        if (!ok) continue;
        const k = manhattan(W, y * W + x, mid);
        if (!best || k < best.k || (k === best.k && y * W + x < best.y * W + best.x)) best = { x, y, k };
      }
    }
    if (best) return { x: best.x, y: best.y, w, h };
  }
  return null;
}

/** The cells of a rectangle. */
const cellsOf = (W: number, r: { x: number; y: number; w: number; h: number }) => {
  const out: number[] = [];
  for (let y = r.y; y < r.y + r.h; y++) for (let x = r.x; x < r.x + r.w; x++) out.push(y * W + x);
  return out;
};

// ---------------------------------------------------------------------------
// Bank

interface Run {
  cells: number[];
  /** The side the water is on. */
  water: "n" | "s" | "e" | "w";
}

/** Straight runs of land along the water in a district (or anywhere, district -1), each at most MAX_RUN cells. */
export function bankRuns(plan: TownPlan, district: number, used: ReadonlySet<number> = new Set()): Run[] {
  const g = groundOf(plan);
  const W = plan.width;
  const H = plan.height;
  const land = (c: number) => !isWater(plan, c) && g.hard[c] === 0 && !used.has(c) && OPEN.has(plan.terrain[c] as number) && (district < 0 || plan.district[c] === district);
  const wet = (x: number, y: number) => x >= 0 && y >= 0 && x < W && y < H && isWater(plan, y * W + x);
  const runs: Run[] = [];
  const sides: ["n" | "s" | "e" | "w", number, number][] = [
    ["n", 0, -1],
    ["s", 0, 1],
    ["w", -1, 0],
    ["e", 1, 0],
  ];
  for (const [side, dx, dy] of sides) {
    const along = dx === 0; // water north or south: the run goes east–west
    const bank = (x: number, y: number) => x >= 0 && y >= 0 && x < W && y < H && land(y * W + x) && wet(x + dx, y + dy);
    const seen = new Uint8Array(W * H);
    for (let y = 0; y < H; y++) {
      for (let x = 0; x < W; x++) {
        if (seen[y * W + x] || !bank(x, y)) continue;
        const cells: number[] = [];
        let cx = x;
        let cy = y;
        while (bank(cx, cy)) {
          seen[cy * W + cx] = 1;
          cells.push(cy * W + cx);
          if (along) cx++;
          else cy++;
        }
        for (let k = 0; k < cells.length; k += MAX_RUN) runs.push({ cells: cells.slice(k, k + MAX_RUN), water: side });
      }
    }
  }
  return runs;
}

/**
 * A run of bank and the land behind it. With `near` (the cells the works is
 * for: where a flood reaches, a place's door), the run nearest them, a
 * longer run winning cell for cell (distance less length); without, the
 * longest nearest the district's streets.
 */
function bankSite(plan: TownPlan, district: number, used: ReadonlySet<number>, near: readonly number[] = []): PlacedWorks | null {
  const W = plan.width;
  const d = plan.districts[district];
  if (!d) return null;
  const score = (r: Run) => Math.min(...r.cells.map((c) => manhattan(W, c, d.street)));
  const reach = (r: Run) => Math.min(...r.cells.flatMap((c) => near.map((n) => manhattan(W, c, n))));
  const byCell = (a: Run, b: Run) => (a.cells[0] as number) - (b.cells[0] as number);
  const pick = (runs: Run[]) =>
    runs
      .filter((r) => r.cells.length >= 2)
      .sort(near.length ? (a, b) => reach(a) - a.cells.length - (reach(b) - b.cells.length) || score(a) - score(b) || byCell(a, b) : (a, b) => b.cells.length - a.cells.length || score(a) - score(b) || byCell(a, b))[0];
  let run = pick(bankRuns(plan, district, used));
  if (!run) run = pick(bankRuns(plan, -1, used).filter((r) => score(r) <= BANK_REACH));
  if (!run) return null;
  const g = groundOf(plan);
  const ew = run.water === "n" || run.water === "s";
  const pieces: LinePiece[] = run.cells.map((c) => ({ x: c % W, y: Math.floor(c / W), a: ew ? "w" : "n", b: ew ? "e" : "s" }));
  // The land behind the wall: away from the water.
  const back = (c: number) => {
    const x = c % W;
    const y = Math.floor(c / W);
    const [bx, by] = run.water === "n" ? [x, y + 1] : run.water === "s" ? [x, y - 1] : run.water === "w" ? [x + 1, y] : [x - 1, y];
    return bx >= 0 && by >= 0 && bx < W && by < plan.height ? by * W + bx : -1;
  };
  const taken = new Set([...used, ...run.cells]);
  const yard = yardNear(g, taken, run.cells.map(back).filter((c) => c >= 0), [[4, 2], [3, 2], [3, 1], [2, 1], [1, 1]], 2) ?? { x: (run.cells[0] as number) % W, y: Math.floor((run.cells[0] as number) / W), w: 1, h: 1 };
  const yardCells = cellsOf(W, yard);
  const first = run.cells[0] as number;
  const last = run.cells[run.cells.length - 1] as number;
  const spot = (c: number, fallback: number) => {
    const b = back(c);
    return b >= 0 && !taken.has(b) && !yardCells.includes(b) && !isWater(plan, b) ? b : fallback;
  };
  const front = spot(first, yardCells[0] as number);
  const entrance = spot(last, front);
  const xy = (c: number) => [c % W, Math.floor(c / W)] as const;
  return {
    site: { pieces, water: run.water, yard, front: xy(front), entrance: xy(entrance) },
    plot: null,
    keeps: false,
    cells: [...new Set([...run.cells, ...yardCells, front, entrance])],
  };
}

/** The door of the place a works serves (its plot's front), else the district's streets' cell. */
function anchorOf(plan: TownPlan, district: number, place: number | null): number[] {
  const p = place !== null ? plan.plots.find((x) => x.place === place) : undefined;
  if (p && p.front >= 0 && p.front < plan.width * plan.height) return [p.front];
  const d = plan.districts[district];
  return d ? [d.street] : [];
}

// ---------------------------------------------------------------------------
// Basin

/** Basin sizes tried in order (cells, its ring included), and how far from what it serves it may lie. */
const BASINS: readonly (readonly [number, number])[] = [
  [5, 4],
  [4, 4],
  [5, 3],
  [4, 3],
];
const BASIN_REACH = 10;
/** Paved ground a basin is never dug in (a square, its pavements, paths): it takes green or bare land. */
const PAVED = new Set<number>([Terrain.Plaza, Terrain.Pavement, Terrain.Path, Terrain.Quay]);

function basinSite(plan: TownPlan, district: number, place: number | null, used: ReadonlySet<number>): PlacedWorks | null {
  const W = plan.width;
  const g = groundOf(plan);
  const near = anchorOf(plan, district, place);
  if (!near.length) return null;
  const paved = new Set(used);
  for (let c = 0; c < W * plan.height; c++) if (PAVED.has(plan.terrain[c] as number)) paved.add(c);
  const basin = yardNear(g, paved, near, BASINS, BASIN_REACH);
  if (!basin) return null;
  const basinCells = cellsOf(W, basin);
  const taken = new Set([...used, ...basinCells]);
  const yard = yardNear(g, taken, basinCells, [[4, 2], [3, 2], [2, 2], [2, 1], [1, 1]], 2) ?? { x: basin.x, y: basin.y + basin.h - 1, w: 1, h: 1 };
  const yardCells = cellsOf(W, yard);
  for (const c of yardCells) taken.add(c);
  // The ribbon and the plaque below the basin's south bank, the board by the yard: on open ground, else on the basin's own edge.
  const free = (x: number, y: number) => x >= 0 && y >= 0 && x < W && y < plan.height && !taken.has(y * W + x) && !isWater(plan, y * W + x) && g.hard[y * W + x] === 0 && OPEN.has(plan.terrain[y * W + x] as number);
  const mid = basin.x + (basin.w >> 1);
  const below = basin.y + basin.h;
  const entrance: [number, number] = free(mid, below) ? [mid, below] : [mid, basin.y + basin.h - 1];
  if (entrance[1] === below) taken.add(below * W + mid);
  const fy = yard.y + yard.h;
  const front: [number, number] = free(yard.x, fy) ? [yard.x, fy] : free(yard.x + yard.w, yard.y) ? [yard.x + yard.w, yard.y] : [yard.x, yard.y];
  return {
    site: { basin, pieces: rectPieces(basin.x, basin.y, basin.x + basin.w - 1, basin.y + basin.h - 1), yard, front, entrance },
    plot: null,
    keeps: false,
    cells: [...new Set([...basinCells, ...yardCells, front[1] * W + front[0], entrance[1] * W + entrance[0]])],
  };
}

// ---------------------------------------------------------------------------
// Plot

function plotSite(plan: TownPlan, district: number, place: number | null, used: ReadonlySet<number>, state: (i: number) => PlotState, held: ReadonlySet<number>): PlacedWorks | null {
  const W = plan.width;
  const g = groundOf(plan);
  let index = -1;
  if (place !== null) index = plan.plots.findIndex((p) => p.place === place);
  else {
    const land = plan.plots
      .map((p, i) => ({ p, i }))
      .filter((x) => x.p.district === district && x.p.place === null && !x.p.landmark && state(x.i) === "reserved" && !held.has(x.i) && x.p.front >= 0 && x.p.front < W * plan.height)
      .sort((a, b) => a.p.fillRank - b.p.fillRank || a.i - b.i);
    index = land[0]?.i ?? -1;
  }
  const p = plan.plots[index] as PlanPlot | undefined;
  if (!p || p.front < 0) return null;
  const slot = { x: p.x, y: p.y, w: p.w, h: p.h, doorX: p.doorX - p.x };
  const fy = Math.floor(p.front / W);
  // The yard beside the plot, on open ground or land kept for building (not the works' own plot).
  const reservedLand = (c: number) => {
    const i = g.plotAt[c] as number;
    return i >= 0 && i !== index && state(i) === "reserved" && !held.has(i) && plan.plots[i]?.place === null;
  };
  const beside: number[] = [];
  for (let y = p.y; y < p.y + p.h; y++) beside.push(y * W + p.x - 1, y * W + p.x + p.w);
  const slotCells = cellsOf(W, slot);
  const taken = new Set([...used, ...slotCells]);
  const yard =
    yardNear(g, taken, beside.filter((c) => c >= 0), [[3, Math.min(3, p.h)], [2, Math.min(3, p.h)], [2, 2], [2, 1], [1, 1]], 1, reservedLand) ??
    yardNear(g, taken, [p.front], [[2, 1], [1, 1]], 2) ?? { x: p.x, y: fy, w: Math.min(2, p.w), h: 1 };
  const yardCells = cellsOf(W, yard);
  const boardX = yard.x + yard.w <= p.x ? Math.max(yard.x, p.x - 1) : p.x;
  return {
    site: { slot, yard, front: [boardX, fy], entrance: [p.front % W, fy] },
    plot: index,
    keeps: place !== null,
    cells: [...new Set([...yardCells, fy * W + boardX, p.front])],
  };
}

// ---------------------------------------------------------------------------
// Road

function roadSite(plan: TownPlan, district: number, used: ReadonlySet<number>): PlacedWorks | null {
  const W = plan.width;
  const H = plan.height;
  const d = plan.districts[district];
  if (!d) return null;
  const road = (x: number, y: number) => x >= 0 && y >= 0 && x < W && y < H && plan.terrain[y * W + x] === Terrain.Road && plan.district[y * W + x] === district && !plan.streetAxis[y * W + x] && !used.has(y * W + x);
  const starts: number[] = [];
  for (let c = 0; c < W * H; c++) if (road(c % W, Math.floor(c / W))) starts.push(c);
  starts.sort((a, b) => manhattan(W, a, d.street) - manhattan(W, b, d.street) || a - b);
  const g = groundOf(plan);
  for (const s of starts.slice(0, 40)) {
    const sx = s % W;
    const sy = Math.floor(s / W);
    for (const along of ["x", "y"] as const) {
      const step = (k: number) => (along === "x" ? road(sx + k, sy) : road(sx, sy + k));
      let lo = 0;
      while (lo > -MAX_ROAD && step(lo - 1)) lo--;
      let hi = 0;
      while (hi - lo + 1 < MAX_ROAD && step(hi + 1)) hi++;
      if (hi - lo + 1 < 4) continue;
      const at = (k: number, off: number) => (along === "x" ? (sy + off) * W + sx + k : (sy + k) * W + sx + off);
      const lane = (off: number) => {
        for (let k = lo; k <= hi; k++) {
          const c = at(k, off);
          const x = c % W;
          const y = Math.floor(c / W);
          if (!road(x, y)) return false;
        }
        return true;
      };
      // Two lanes: this row and the next (south or east) one; the second is closed.
      const two = lane(1);
      const cells: [number, number][] = [];
      for (let k = lo; k <= hi; k++) for (const off of two ? [0, 1] : [0]) {
        const c = at(k, off);
        cells.push([c % W, Math.floor(c / W)]);
      }
      const closed = two ? 1 : 0;
      const a0 = (along === "x" ? sx : sy) + lo;
      const a1 = (along === "x" ? sx : sy) + hi + 1;
      // The line between the lanes (or the middle of a single lane), in map px.
      const across = ((along === "x" ? sy : sx) + closed) * 16 + (two ? 0 : 8);
      const closure: CentrePx[] = [];
      for (let A = (a0 + 1) * 16; A < (a1 - 1) * 16; A++) closure.push(along === "x" ? { X: A, Y: across, dir: 0, piece: A >> 4 } : { X: across, Y: A, dir: 1, piece: A >> 4 });
      const laneOf = along === "x" ? { nx: 0, ny: 1, d: across + 1 } : { nx: 1, ny: 0, d: across + 1 };
      const signs: [number, number][] =
        along === "x"
          ? [
              [a0 * 16 + 4, across + 13],
              [a1 * 16 - 6, across + 13],
            ]
          : [
              [across + 13, a0 * 16 + 4],
              [across + 13, a1 * 16 - 6],
            ];
      const roadCells = cells.map(([x, y]) => y * W + x);
      const yard = yardNear(g, new Set([...used, ...roadCells]), roadCells, [[3, 1], [2, 1], [1, 1]], 2) ?? { x: sx, y: sy, w: 1, h: 1 };
      const front: [number, number] = [yard.x, yard.y];
      return {
        site: { cells, lane: laneOf, closure, signs, along, yard, front, entrance: front },
        plot: null,
        keeps: false,
        cells: [...new Set([...roadCells, ...cellsOf(W, yard)])],
      };
    }
  }
  return null;
}

/**
 * A works' site on the plan, by its ground, or null where the plan has no
 * such ground (the dress then shows its cue). `held` are plots other marks
 * already took (a homes programme's building sites).
 */
export function worksSite(plan: TownPlan, district: number, works: DressWorksSite, place: number | null, used: ReadonlySet<number>, state: (i: number) => PlotState, held: ReadonlySet<number>): PlacedWorks | null {
  switch (works.ground) {
    case "bank":
      // A wall against the flood stands where the flood reaches.
      return bankSite(plan, district, used, floodReach(plan, district));
    case "quay":
      return bankSite(plan, district, used, anchorOf(plan, district, place));
    case "basin":
      return basinSite(plan, district, place, used);
    case "plot":
      return plotSite(plan, district, place, used, state, held);
    case "road":
      return roadSite(plan, district, used);
    default:
      return null;
  }
}

/** The state a works gives the plot it rises in: land kept for building while only approved, a site while built or idle, built once open. */
export function worksPlotState(stage: string): PlotState {
  return stage === "approved" ? "reserved" : stage === "open" ? "built" : "construction";
}
