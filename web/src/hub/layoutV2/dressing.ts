// Street dressing (S7; DEC-114 §3, BEING_THERE.md §4.4–4.5; task B4): the
// registry from the engine's state to what the street shows. The dress pass
// (./dress) asks it where a thing the engine reports stands on the plan and
// which drawing shows it now; it decides nothing about the thing itself.
//
// Faults (B2's `FaultView`, on `TownStateView.faults`): the engine names a
// spot as a kind and a slot (`road`, `pavement`, `kerb`, `stop`, `green`;
// slot k of `slots`) and the cue to draw now (`faults.jsonc` `cue`: open,
// being repaired, new). Here a spot kind is a rule over the static plan that
// lists the neighbourhood's candidate cells, nearest its streets' cell first
// (where "See it" arrives), spaced apart; slot k is the k-th. The plan never
// changes for a run, so a fault's spot never moves, whatever else is open;
// the kinds' cells are disjoint by construction (terrain and a fixed
// chequer), so two faults never share a cell. A street-light fault stands on
// one of the plan's lamps, and its cue replaces that lamp while it lasts.
//
// Cues are art props named `cue_<cue>` (tools/pixelkit/art/mandate/
// faultCues.ts); a cue with no drawing yet shows its status's stand-in.
//
// Disasters (M6 checklist, "The player's impact", item 3): a sinkhole the
// engine reports on a neighbourhood (`TownHoodStateView.scar`) stands on a
// road spot named as a fault's (the slot after every pothole's, so a fault
// never shares its cell) and draws the cue its story has reached; homes
// damaged by a flood (`damage.damaged_pm`) show its marks on their doorsteps
// (sandbags, a tide mark, a skip, a boarded door), as many as the damage
// calls for, the lowest-lying homes first, fewer as repairs proceed; homes
// whose people are away (`displaced_away`), and a condemned street's homes
// about the hole, stand boarded. Every spot is a function of the plan.
//
// Laws (M6 checklist, "The player's impact", item 3, "make it visible"): the
// marks the engine reports a town's laws leave on a neighbourhood
// (`TownHoodStateView.marks`, from the state each law changed: works by
// their stage, a homes programme delivering, a rent cap in force, grants
// paid, greens kept) stand where the engine says: a works or the planters on
// a green spot named as a fault's (after every fault's slots), a works at a
// place before its door; a homes programme's building sites on the
// district's land kept for building (the board before the first); notices
// on homes' doors and grants on shop fronts, nearest the streets first. Each
// goes when the engine stops reporting it. Every spot is a function of the
// plan.
//
// Works the works art kit draws in full (`TownLawMarkView.works`: a flood
// wall, a community centre, a road scheme) are laid on the ground they
// belong on by ./worksSites (a bank, a plot, a road) and drawn by the kit
// at their stage; the cue on the green spot is their fallback where the
// plan has no such ground. A transit service's timetable stands on a stop
// spot (after the faults' stops), clinic hours before their place's door.
//
// Pitches (the team, STAGED_ARCS §8 item 10; owner 2026-12-09): where the
// engine says a club plays (`TownPlaceStateView.pitch`: its ground, else the
// park whose pitch it rents), a pitch lies on open grass beside that place
// (a park in a crowded centre: the nearest open ground, a field at the edge),
// long side east–west, its goals on its goal lines (`placePitches`). Its
// rectangle is the first of the place's candidates, a function of the plan
// alone (never a doorstep, a roof's rows, a lamp or a green spot a fault or a
// law's planters take), that no other mark stands on now.
import type { FaultView } from "../../engine/protocol/FaultView";
import type { TownHoodStateView } from "../../engine/protocol/TownHoodStateView";
import { Terrain, type PlotState, type PropKind, type TownLawNote, type TownPitch, type TownProp, type TownWorks } from "../townLayout";
import type { TownPlan } from "./plan";
import { WaterKind, type PlanPlot } from "./work";
import { HOMES, homesOf, lowestFirst, worksPlotState, worksSite, type DressWorksSite } from "./worksSites";

/** A fault as the dress reads it: where, and the cue to draw now. Only what the view says. */
export interface DressFault {
  id: number;
  /** Engine neighbourhood id. */
  hood: number;
  spot: { kind: string; slot: number; slots: number };
  /** `open`, `repairing`, `fixed`. */
  status: string;
  /** The cue the engine names (`lamp_dark`). */
  cue: string;
}

/** The dress state's faults from the engine's views. */
export function dressFaults(views: readonly FaultView[] | undefined): DressFault[] {
  return (views ?? []).map((f) => ({ id: f.id, hood: f.neighborhood, spot: { kind: f.spot.kind, slot: f.spot.slot, slots: f.spot.slots }, status: f.status, cue: f.cue }));
}

/** The cues drawn by the art kit (`FAULT_CUES` in tools/pixelkit/art/mandate/faultCues.ts; a test keeps them equal). */
export const DRAWN_CUES: readonly string[] = [
  "lamp_dark",
  "lamp_van",
  "lamp_new",
  "drain_flooded",
  "drain_cones",
  "drain_new",
  "pothole",
  "road_cones",
  "tarmac_new",
  "shelter_taped",
  "shelter_van",
  "shelter_new",
  "swing_taped",
  "swing_van",
  "swing_new",
  "fault_open",
  "fault_repairing",
  "fault_new",
  "sinkhole_open",
  "sinkhole_works",
  "sinkhole_filled",
  "sinkhole_road",
  "flood_sandbags",
  "flood_tidemark",
  "flood_skip",
  "flood_boarded",
  "storm_slates",
  "storm_tarp",
  "fire_scorched",
  "fire_fenced",
  "law_works_approved",
  "law_works_site",
  "law_works_open",
  "law_works_stalled",
  "law_works_abandoned",
  "law_homes_board",
  "law_rent_notice",
  "law_grant_open",
  "law_planters",
  "law_transit_stop",
  "law_clinic_hours",
];
const DRAWN = new Set(DRAWN_CUES);

/** The stand-in drawing for a cue the kit has not drawn, by status. */
const FALLBACK: Record<string, string> = { open: "fault_open", repairing: "fault_repairing", fixed: "fault_new" };

/** Cues drawn with a van beside the spot: a second, mirrored look puts the van on the other side. */
const VANS = new Set(["lamp_van", "shelter_van", "swing_van"]);

/** The art prop that shows a cue in a status. */
export function cueProp(cue: string, status: string): PropKind {
  const name = DRAWN.has(cue) ? cue : (FALLBACK[status] ?? "fault_open");
  return `cue_${name}`;
}

// ---------------------------------------------------------------------------
// Spots

/** What a spot kind stands on, and how far apart its slots are (Chebyshev, cells). */
interface SpotRule {
  /** Candidate cells of a district, best first, before spacing. */
  cells: (p: SpotPlan, district: number) => number[];
  spacing: number;
  /** A plan prop the cue stands in for while it lasts (the lamp it is on). */
  replaces?: PropKind;
}

/** The plan as the spot rules read it, worked out once per plan. */
interface SpotPlan {
  plan: TownPlan;
  /** Cells no cue may take: plot footprints, the rows their roofs hide, their doorsteps, blocked cells, street ends, connectors, other props. */
  taken: Uint8Array;
  /** The plan's lamps by cell (prop index). */
  lamps: Map<number, number>;
  /** Pavement cells beside a road. */
  kerbside: Uint8Array;
  /** Each district's cells a spot may take, nearest its streets' cell first (`byDistance`). */
  sorted: Map<number, readonly number[]>;
}

/** Rows above a plot that its building can cover (the art draws up to three roof rows: `PixelkitArt.maxRoofRows`). */
const ROOF_HIDES = 3;

const CHEQUER = (c: number, W: number) => ((c % W) + Math.floor(c / W)) % 2;

function spotPlan(plan: TownPlan): SpotPlan {
  const W = plan.width;
  const H = plan.height;
  const N = W * H;
  const taken = new Uint8Array(N);
  const mark = (x: number, y: number, w: number, h: number) => {
    for (let yy = Math.max(0, y); yy < Math.min(H, y + h); yy++) for (let xx = Math.max(0, x); xx < Math.min(W, x + w); xx++) taken[yy * W + xx] = 1;
  };
  for (const p of plan.plots) {
    // The plot, its front garden, and the rows its roof can hide behind it (built or not: a plot may be built later).
    mark(p.x, p.y - ROOF_HIDES, p.w, p.h + p.setback + ROOF_HIDES);
    if (p.front >= 0 && p.front < N) taken[p.front] = 1;
  }
  for (const e of plan.streetEnds) mark(e.x, e.y, e.w, e.h);
  for (const k of plan.connectors) mark(k.x - 1, k.y - 1, k.w + 2, k.h + 2);
  for (let c = 0; c < N; c++) {
    const wk = plan.water[c] as number;
    if (plan.blocked[c] || wk === WaterKind.River || wk === WaterKind.Sea || wk === WaterKind.Lake || wk === WaterKind.Creek) taken[c] = 1;
  }
  const lamps = new Map<number, number>();
  plan.props.forEach((pr, i) => {
    const c = pr.y * W + pr.x;
    if (pr.kind === "lamp") lamps.set(c, i);
    else taken[c] = 1;
  });
  const kerbside = new Uint8Array(N);
  const t = (x: number, y: number) => (x < 0 || y < 0 || x >= W || y >= H ? -1 : (plan.terrain[y * W + x] as number));
  for (let c = 0; c < N; c++) {
    if (plan.terrain[c] !== Terrain.Pavement) continue;
    const x = c % W;
    const y = Math.floor(c / W);
    if ([t(x, y - 1), t(x, y + 1), t(x - 1, y), t(x + 1, y)].includes(Terrain.Road)) kerbside[c] = 1;
  }
  return { plan, taken, lamps, kerbside, sorted: new Map() };
}

/** A district's cells passing a test, nearest its streets' cell first (ties by cell). */
function near(p: SpotPlan, district: number, test: (c: number) => boolean): number[] {
  return byDistance(p, district).filter(test);
}

/** A district's cells a spot may take (free, or a lamp's), nearest its streets' cell first (ties by cell), sorted once: every kind of spot searches them. */
function byDistance(p: SpotPlan, district: number): readonly number[] {
  const done = p.sorted.get(district);
  if (done) return done;
  const plan = p.plan;
  const W = plan.width;
  const d = plan.districts[district];
  if (!d) return [];
  const sx = d.street % W;
  const sy = Math.floor(d.street / W);
  const out: { c: number; k: number }[] = [];
  const b = d.bounds;
  for (let y = b.y; y < b.y + b.h; y++) {
    for (let x = b.x; x < b.x + b.w; x++) {
      const c = y * W + x;
      if (plan.district[c] === district && (p.taken[c] === 0 || p.lamps.has(c))) out.push({ c, k: Math.abs(x - sx) + Math.abs(y - sy) });
    }
  }
  const cells = out.sort((a, b2) => a.k - b2.k || a.c - b2.c).map((o) => o.c);
  p.sorted.set(district, cells);
  return cells;
}

/** Road cells beside a kerb (the gutter) and the road's middle, split between drains and potholes by the chequer. */
function roadSide(p: SpotPlan, c: number): boolean {
  const W = p.plan.width;
  const x = c % W;
  const y = Math.floor(c / W);
  const pave = (xx: number, yy: number) => xx >= 0 && yy >= 0 && xx < W && yy < p.plan.height && p.plan.terrain[yy * W + xx] === Terrain.Pavement;
  return pave(x, y - 1) || pave(x, y + 1) || pave(x - 1, y) || pave(x + 1, y);
}

const free = (p: SpotPlan, c: number) => p.taken[c] === 0;
const terrainIs = (p: SpotPlan, c: number, t: number) => p.plan.terrain[c] === t;

/** A rural lane's cells (no road, no kerb) are shared out among the street kinds in four fixed classes. */
const LANE = (c: number, W: number) => ((c % W) + Math.floor(c / W)) % 4;
/** A neighbourhood of fields and no streets: its open field is shared among all five kinds (the green takes class 4). */
const FIELD = (c: number, W: number) => ((c % W) + Math.floor(c / W)) % 5;
const field = (p: SpotPlan, d: number, k: number) => near(p, d, (c) => free(p, c) && terrainIs(p, c, Terrain.Field) && FIELD(c, p.plan.width) === k);

/**
 * The spot kinds (`FaultSpotView.kind`, `faults.jsonc` `spot.kind`). Each
 * lists its candidates in order of preference; the kinds never share a cell:
 * pavement and stops split the kerbside by the chequer, drains and potholes
 * split the road by it, a lane's track is split four ways, the green takes
 * open ground no street uses, and in a neighbourhood with no streets at all
 * the field is split five ways.
 */
export const SPOTS: Record<string, SpotRule> = {
  /** A street light: the plan's lamps first, then kerbside pavement on the light chequer squares, then a lane, then pavement away from the kerb. */
  pavement: {
    spacing: 2,
    replaces: "lamp",
    cells: (p, d) => [
      ...near(p, d, (c) => p.lamps.has(c)),
      ...near(p, d, (c) => free(p, c) && !p.lamps.has(c) && p.kerbside[c] === 1 && CHEQUER(c, p.plan.width) === 1),
      ...near(p, d, (c) => free(p, c) && terrainIs(p, c, Terrain.Dirt) && LANE(c, p.plan.width) === 0),
      ...near(p, d, (c) => free(p, c) && !p.lamps.has(c) && terrainIs(p, c, Terrain.Pavement) && p.kerbside[c] === 0),
      ...field(p, d, 0),
    ],
  },
  /** A bus stop: kerbside pavement on a main road, on the dark chequer squares; then any kerbside pavement on them; then a lane. */
  stop: {
    spacing: 4,
    cells: (p, d) => [
      ...near(p, d, (c) => free(p, c) && !p.lamps.has(c) && p.kerbside[c] === 1 && CHEQUER(c, p.plan.width) === 0 && besideMainRoad(p, c)),
      ...near(p, d, (c) => free(p, c) && !p.lamps.has(c) && p.kerbside[c] === 1 && CHEQUER(c, p.plan.width) === 0 && !besideMainRoad(p, c)),
      ...near(p, d, (c) => free(p, c) && terrainIs(p, c, Terrain.Dirt) && LANE(c, p.plan.width) === 1),
      ...field(p, d, 1),
    ],
  },
  /** A drain: the road's gutter on the dark chequer squares, then the rest of the road on them, then a lane. */
  kerb: {
    spacing: 3,
    cells: (p, d) => [
      ...near(p, d, (c) => free(p, c) && terrainIs(p, c, Terrain.Road) && roadSide(p, c) && CHEQUER(c, p.plan.width) === 0),
      ...near(p, d, (c) => free(p, c) && terrainIs(p, c, Terrain.Road) && !roadSide(p, c) && CHEQUER(c, p.plan.width) === 0),
      ...near(p, d, (c) => free(p, c) && terrainIs(p, c, Terrain.Dirt) && LANE(c, p.plan.width) === 2),
      ...field(p, d, 2),
    ],
  },
  /** A pothole: the road's middle on the light chequer squares, then its gutter on them, then a lane. */
  road: {
    spacing: 3,
    cells: (p, d) => [
      ...near(p, d, (c) => free(p, c) && terrainIs(p, c, Terrain.Road) && !roadSide(p, c) && CHEQUER(c, p.plan.width) === 1),
      ...near(p, d, (c) => free(p, c) && terrainIs(p, c, Terrain.Road) && roadSide(p, c) && CHEQUER(c, p.plan.width) === 1),
      ...near(p, d, (c) => free(p, c) && terrainIs(p, c, Terrain.Dirt) && LANE(c, p.plan.width) === 3),
      ...field(p, d, 3),
    ],
  },
  /** A play area: a park, open grass, the square's paving, a footpath's verge, a field's edge, then spare yard. */
  green: {
    spacing: 4,
    cells: (p, d) => [
      ...near(p, d, (c) => free(p, c) && terrainIs(p, c, Terrain.Park)),
      ...near(p, d, (c) => free(p, c) && terrainIs(p, c, Terrain.Grass)),
      ...near(p, d, (c) => free(p, c) && terrainIs(p, c, Terrain.Plaza)),
      ...near(p, d, (c) => free(p, c) && terrainIs(p, c, Terrain.Path)),
      ...field(p, d, 4),
      ...near(p, d, (c) => free(p, c) && terrainIs(p, c, Terrain.Yard)),
    ],
  },
};

function besideMainRoad(p: SpotPlan, c: number): boolean {
  const W = p.plan.width;
  const x = c % W;
  const y = Math.floor(c / W);
  return [
    [x, y - 1],
    [x, y + 1],
    [x - 1, y],
    [x + 1, y],
  ].some(([xx, yy]) => (xx as number) >= 0 && (yy as number) >= 0 && (xx as number) < W && (yy as number) < p.plan.height && p.plan.mainRoad[(yy as number) * W + (xx as number)] === 1 && p.plan.terrain[(yy as number) * W + (xx as number)] === Terrain.Road);
}

const plans = new WeakMap<TownPlan, { sp: SpotPlan; slots: Map<string, number[]>; cands: Map<string, number[]> }>();

/**
 * The cells of a district's spots of a kind, slot by slot (`slots` of them,
 * or fewer where the district has no more room): a pure function of the
 * plan, so a spot's cell never moves.
 */
export function spotCells(plan: TownPlan, district: number, kind: string, slots: number): number[] {
  let hit = plans.get(plan);
  if (!hit) {
    hit = { sp: spotPlan(plan), slots: new Map(), cands: new Map() };
    plans.set(plan, hit);
  }
  const key = `${district}|${kind}|${slots}`;
  const done = hit.slots.get(key);
  if (done) return done;
  const rule = SPOTS[kind];
  const out: number[] = [];
  if (rule) {
    const W = plan.width;
    const list = `${district}|${kind}`;
    const cands = hit.cands.get(list) ?? [...new Set(rule.cells(hit.sp, district))];
    hit.cands.set(list, cands);
    // Spaced apart; where the neighbourhood is too small for that, the rest closer together.
    for (const spacing of [rule.spacing, 1]) {
      for (const c of cands) {
        if (out.length >= slots) break;
        const x = c % W;
        const y = Math.floor(c / W);
        if (out.some((o) => Math.max(Math.abs((o % W) - x), Math.abs(Math.floor(o / W) - y)) < spacing)) continue;
        out.push(c);
      }
    }
  }
  hit.slots.set(key, out);
  return out;
}

/** A fault's cell on the plan, or null (an unknown neighbourhood, a spot kind with no rule, a district with no room). */
export function faultCell(plan: TownPlan, f: DressFault): number | null {
  const d = plan.districts.find((x) => x.id === f.hood);
  if (!d) return null;
  return spotCells(plan, d.index, f.spot.kind, Math.max(f.spot.slots, f.spot.slot + 1))[f.spot.slot] ?? null;
}

/** Where each fault's cue stands and what it draws. */
export interface CuePlacement {
  fault: number;
  cell: number;
  status: string;
  prop: TownProp;
  /** The plan prop it stands in for (a lamp), by index, or null. */
  replaces: number | null;
}

/** The cues of the faults the engine reports, on the plan (faults with no cell are left out). */
export function placeCues(plan: TownPlan, faults: readonly DressFault[]): CuePlacement[] {
  const W = plan.width;
  const sp = plans.get(plan)?.sp;
  const out: CuePlacement[] = [];
  const used = new Set<number>();
  for (const f of faults) {
    const cell = faultCell(plan, f);
    if (cell === null || used.has(cell)) continue;
    used.add(cell);
    const x = cell % W;
    const y = Math.floor(cell / W);
    const rule = SPOTS[f.spot.kind];
    const lamp = rule?.replaces === "lamp" ? (sp ?? spotPlan(plan)).lamps.get(cell) : undefined;
    const prop = cueProp(f.cue, f.status);
    // A van parks on the side away from a house front (the mirrored look parks it on the left).
    const right = x + 1 < W && !plan.plots.some((p) => x + 1 >= p.x && x + 1 < p.x + p.w && y >= p.y && y < p.y + p.h);
    const variant = VANS.has(prop.slice(4)) && !right ? 1 : 0;
    out.push({ fault: f.id, cell, status: f.status, prop: { kind: prop, x, y, blocks: false, variant, fault: f.id }, replaces: lamp ?? null });
  }
  return out;
}

// ---------------------------------------------------------------------------
// Disasters

/** A neighbourhood's disaster as the dress reads it: only what the view says. */
export interface DressHoodDisaster {
  /** Engine neighbourhood id. */
  hood: number;
  /** Its unrepaired damage: the hazard (`flood`, `storm`, `subsidence`, …) and its share of homes, per mille. */
  damage: { hazard: string; pm: number } | null;
  /** Its residents away, and its residents now. */
  away: number;
  population: number;
  /** A sinkhole's mark: its road spot and the cue to draw now; `boarded`: the homes about it stand boarded. */
  scar: { spot: { kind: string; slot: number; slots: number }; cue: string; boarded: boolean } | null;
}

/** The dress state's disasters from the engine's neighbourhood views (only neighbourhoods with one). */
export function dressDisasters(hoods: readonly TownHoodStateView[] | undefined): DressHoodDisaster[] {
  return (hoods ?? [])
    .map((h) => ({
      hood: h.id,
      damage: h.damage && h.damage.damaged_pm > 0 ? { hazard: h.damage.hazard, pm: h.damage.damaged_pm } : null,
      away: h.displaced_away,
      population: h.population,
      scar: h.scar ? { spot: { kind: h.scar.spot.kind, slot: h.scar.spot.slot, slots: h.scar.spot.slots }, cue: h.scar.cue, boarded: h.scar.boarded } : null,
    }))
    .filter((d) => d.damage !== null || d.away > 0 || d.scar !== null);
}

/** A flood's marks on a home's doorstep, by the home's rank among the damaged (the art kit's `FLOOD_CUES`). */
export const FLOOD_MARKS: readonly string[] = ["flood_skip", "flood_sandbags", "flood_tidemark", "flood_boarded"];
/** A storm's and a fire's marks (the art kit's `STORM_CUES`, `FIRE_CUES`), with the skip and the boarded door between. */
export const STORM_MARKS: readonly string[] = ["storm_slates", "flood_skip", "storm_tarp", "flood_boarded"];
export const FIRE_MARKS: readonly string[] = ["fire_scorched", "flood_skip", "fire_fenced", "flood_boarded"];
/** Another hazard's marks (an earthquake): no sandbags, no tide line. */
const OTHER_MARKS: readonly string[] = ["flood_skip", "flood_boarded"];
const HAZARD_MARKS: Readonly<Record<string, readonly string[]>> = { flood: FLOOD_MARKS, storm: STORM_MARKS, wildfire: FIRE_MARKS };
/** Doorsteps marked per home damaged: the street shows a few homes for many (a plot stands for dozens of homes). */
const MARK_SCALE = 4;
/** At most this many doorsteps marked in a neighbourhood. */
const MAX_MARKS = 8;
/** Homes about a condemned street's hole that stand boarded. */
const CONDEMNED_HOMES = 3;


/** Where each disaster's mark stands, which plots stand boarded for it. */
export interface DisasterPlacement {
  props: TownProp[];
  /** Plot index → the state the disaster gives it. */
  boarded: Map<number, PlotState>;
}


/** A district's homes, nearest a cell first. */
function nearestFirst(plan: TownPlan, homes: number[], cell: number): number[] {
  const W = plan.width;
  const d = (i: number) => {
    const f = (plan.plots[i] as PlanPlot).front;
    return Math.abs((f % W) - (cell % W)) + Math.abs(Math.floor(f / W) - Math.floor(cell / W));
  };
  return [...homes].sort((a, b) => d(a) - d(b) || a - b);
}

/**
 * The disasters' marks on the plan: each sinkhole's cue on its road spot
 * (none where a fault's cue already stands: `taken`), each damaged
 * neighbourhood's doorstep marks, and the homes boarded for the displaced
 * and a condemned street. `built(i)` says whether plot i stands built now
 * (only a standing home is boarded or marked).
 */
export function placeDisasters(plan: TownPlan, disasters: readonly DressHoodDisaster[], taken: ReadonlySet<number>, built: (i: number) => boolean): DisasterPlacement {
  const W = plan.width;
  const props: TownProp[] = [];
  const boarded = new Map<number, PlotState>();
  const used = new Set(taken);
  for (const x of disasters) {
    const d = plan.districts.find((k) => k.id === x.hood);
    if (!d) continue;
    let homes = homesOf(plan, d.index).filter(built);
    // Its homes are all still to be built (a works district has few): the other buildings standing there show what happened.
    if (homes.length === 0) homes = plan.plots.flatMap((p, i) => (p.district === d.index && p.place === null && !p.landmark && p.front >= 0 && p.front < W * plan.height && built(i) ? [i] : []));
    // The sinkhole: its cue on its spot.
    let hole: number | null = null;
    if (x.scar) {
      const cell = spotCells(plan, d.index, x.scar.spot.kind, Math.max(x.scar.spot.slots, x.scar.spot.slot + 1))[x.scar.spot.slot] ?? null;
      if (cell !== null && !used.has(cell)) {
        used.add(cell);
        hole = cell;
        props.push({ kind: cueProp(x.scar.cue, "open"), x: cell % W, y: Math.floor(cell / W), blocks: false, variant: 0, scar: x.hood });
      }
    }
    // The order the disaster reaches the homes in: about the hole, else the lowest-lying.
    const order = hole !== null ? nearestFirst(plan, homes, hole) : lowestFirst(plan, homes);
    // Boarded: a condemned street's homes about the hole; and homes in proportion to those away.
    let nBoard = x.scar?.boarded ? Math.min(CONDEMNED_HOMES, order.length) : 0;
    if (x.away > 0 && order.length > 0) {
      const share = x.away / Math.max(1, x.away + x.population);
      nBoard = Math.max(nBoard, Math.min(Math.ceil(order.length / 3), Math.max(1, Math.round(order.length * share * MARK_SCALE))));
    }
    for (const i of order.slice(0, nBoard)) boarded.set(i, "boarded");
    // A flood's (a storm's, a fire's) marks on doorsteps, in proportion to the damage; none for a sinkhole (the hole is its mark).
    if (x.damage && x.damage.hazard !== "subsidence" && order.length > 0) {
      const marks = HAZARD_MARKS[x.damage.hazard] ?? OTHER_MARKS;
      const n = Math.min(MAX_MARKS, order.length, Math.max(1, Math.ceil((order.length * x.damage.pm * MARK_SCALE) / 1000)));
      let k = 0;
      for (const i of order) {
        if (k >= n) break;
        const f = (plan.plots[i] as PlanPlot).front;
        if (used.has(f)) continue;
        used.add(f);
        props.push({ kind: `cue_${marks[k % marks.length] as string}`, x: f % W, y: Math.floor(f / W), blocks: false, variant: 0, damage: x.hood });
        k++;
      }
    }
  }
  return { props, boarded };
}

// ---------------------------------------------------------------------------
// Laws

/** A law's mark on a neighbourhood as the dress reads it: only what the view says (`TownHoodStateView.marks`). */
export interface DressLawMark {
  /** Engine neighbourhood id. */
  hood: number;
  /** `works`, `homes`, `rent`, `grants`, `kept`. */
  kind: string;
  /** The law (policy instance id). */
  law: number;
  /** The cue to draw (`law_*`). */
  cue: string;
  /** A green spot (works on a neighbourhood site, planters), as a fault's. */
  spot: { kind: string; slot: number; slots: number } | null;
  /** The place it stands before (works at a place). */
  place: number | null;
  /** Building sites (homes), doors (rent), shop fronts (grants). */
  count: number;
  /** A works the art kit draws in full: its kind, ground and stage. */
  works?: DressWorksSite | null;
}

/** The dress state's law marks from the engine's neighbourhood views. */
export function dressLawMarks(hoods: readonly TownHoodStateView[] | undefined): DressLawMark[] {
  return (hoods ?? []).flatMap((h) =>
    (h.marks ?? []).map((m) => ({
      hood: h.id,
      kind: m.kind,
      law: m.law,
      cue: m.cue,
      spot: m.spot ? { kind: m.spot.kind, slot: m.spot.slot, slots: m.spot.slots } : null,
      place: m.place ?? null,
      count: m.count,
      works: m.works ? { id: m.works.id, kind: m.works.kind, form: m.works.form, ground: m.works.ground, stage: m.works.stage, progress: m.works.progress, months: m.works.months, seed: m.works.seed } : null,
    })),
  );
}

/** The laws' marks as the overview map and its text read them (one per mark, in the engine's order). */
export function lawNotes(marks: readonly DressLawMark[]): TownLawNote[] {
  return marks.map((m) => ({ hood: m.hood, kind: m.kind, law: m.law, stage: m.kind === "works" ? (m.works?.stage ?? stageOfCue(m.cue)) : null }));
}

/** A works' stage from its cue (a works the kit does not draw in full). */
function stageOfCue(cue: string): string | null {
  const k = cue.replace(/^law_works_/, "");
  return k === "site" ? "building" : k === cue ? null : k;
}

/** The cues the laws' marks name, drawn by the art kit (`LAW_CUES` in faultCues.ts and the engine's `LAW_CUES`; tests keep them equal). */
export const LAW_CUES: readonly string[] = DRAWN_CUES.filter((c) => c.startsWith("law_"));
const LAW_DRAWN = new Set(LAW_CUES);

/** At most this many of a law's building sites, doors or shop fronts in a neighbourhood (the engine's caps are lower). */
const MAX_LAW_COUNT = 4;

/** Where each law's marks stand, and which plots stand as building sites for it. */
export interface LawPlacement {
  props: TownProp[];
  /** Plot index → the state the law gives it (a homes programme's building sites; a works' plot by its stage). */
  sites: Map<number, PlotState>;
  /** Works laid on their ground, for the kit to draw. */
  works: TownWorks[];
  /** Every cell a mark or a works site takes now (with the `taken` it was given). */
  used: ReadonlySet<number>;
}

/** A district's plain plots passing a test with a doorstep (not places or landmarks), nearest its streets' cell first. */
function plotsNearStreet(plan: TownPlan, district: number, test: (p: PlanPlot) => boolean): number[] {
  const W = plan.width;
  const d = plan.districts[district];
  if (!d) return [];
  const sx = d.street % W;
  const sy = Math.floor(d.street / W);
  const k = (i: number) => {
    const f = (plan.plots[i] as PlanPlot).front;
    return Math.abs((f % W) - sx) + Math.abs(Math.floor(f / W) - sy);
  };
  return plan.plots
    .flatMap((p, i) => (p.district === district && p.place === null && !p.landmark && p.front >= 0 && p.front < W * plan.height && test(p) ? [i] : []))
    .sort((a, b) => k(a) - k(b) || a - b);
}

/**
 * The laws' marks on the plan. Each stands where the engine says, by a rule
 * over the plan alone, so a mark never moves while its law lasts:
 *   - a works on a neighbourhood site, and the planters, on their green spot;
 *     a works at a place before that place's door;
 *   - a homes programme's building sites on the district's land kept for
 *     building (its reserved plots by fill rank, the town's own growth
 *     order), the town's board before the first (with no land left,
 *     before the district's first home);
 *   - a rent cap's notices on the doors of standing homes, nearest the
 *     streets first;
 *   - grants on standing shop fronts, nearest the streets first (a district
 *     with no shop: homes' fronts, the corner shop).
 * `state(i)` is plot i's state as dressed so far; `taken` holds the cells
 * other cues stand on (none shares one).
 */
export function placeLawMarks(plan: TownPlan, marks: readonly DressLawMark[], taken: ReadonlySet<number>, state: (i: number) => PlotState): LawPlacement {
  const W = plan.width;
  const props: TownProp[] = [];
  const sites = new Map<number, PlotState>();
  const works: TownWorks[] = [];
  const used = new Set(taken);
  const at = (cell: number, cue: string, m: DressLawMark) => {
    if (used.has(cell) || !LAW_DRAWN.has(cue)) return false;
    used.add(cell);
    props.push({ kind: `cue_${cue}`, x: cell % W, y: Math.floor(cell / W), blocks: false, variant: 0, law: m.hood });
    return true;
  };
  /** Up to n marks on the fronts of standing plots, in order. */
  const fronts = (order: number[], n: number, m: DressLawMark) => {
    let k = 0;
    for (const i of order) {
      if (k >= n) break;
      if (state(i) === "built" && at((plan.plots[i] as PlanPlot).front, m.cue, m)) k++;
    }
  };
  for (const m of marks) {
    const d = plan.districts.find((k) => k.id === m.hood);
    if (!d) continue;
    const n = Math.min(MAX_LAW_COUNT, Math.max(0, m.count));
    // A works the kit draws in full, on the ground it belongs on (else its cue below).
    const w = m.works ? worksSite(plan, d.index, m.works, m.place, used, state, new Set(sites.keys())) : null;
    if (m.works && w && !w.cells.some((c) => used.has(c))) {
      for (const c of w.cells) used.add(c);
      if (w.plot !== null && !w.keeps) sites.set(w.plot, worksPlotState(m.works.stage));
      works.push({ id: m.works.id, hood: m.hood, law: m.law, kind: m.works.kind, form: m.works.form, stage: m.works.stage, progress: m.works.progress, months: m.works.months, seed: m.works.seed, site: w.site, plot: w.plot, keeps: w.keeps });
      continue;
    }
    if (m.spot) {
      const cell = spotCells(plan, d.index, m.spot.kind, Math.max(m.spot.slots, m.spot.slot + 1))[m.spot.slot];
      if (cell !== undefined) at(cell, m.cue, m);
    } else if (m.place !== null) {
      const p = plan.plots.find((x) => x.place === m.place);
      if (p && p.front >= 0) at(p.front, m.cue, m);
    } else if (m.kind === "homes") {
      const land = plotsNearStreet(plan, d.index, () => true)
        .filter((i) => state(i) === "reserved" && !sites.has(i))
        .sort((a, b) => (plan.plots[a] as PlanPlot).fillRank - (plan.plots[b] as PlanPlot).fillRank || a - b)
        .slice(0, n);
      for (const i of land) sites.set(i, "construction");
      const first = land[0] ?? homesOf(plan, d.index)[0];
      if (first !== undefined) at((plan.plots[first] as PlanPlot).front, m.cue, m);
      else {
        // A neighbourhood whose ground is all places (a works quarter): the board on its kerb, no sites.
        const cell = spotCells(plan, d.index, "stop", 1)[0];
        if (cell !== undefined) at(cell, m.cue, m);
      }
    } else if (m.kind === "rent") {
      fronts(plotsNearStreet(plan, d.index, (p) => HOMES.has(p.kind)), n, m);
    } else if (m.kind === "grants") {
      const shops = plotsNearStreet(plan, d.index, (p) => p.kind === "shop");
      fronts(shops.length ? shops : plotsNearStreet(plan, d.index, (p) => HOMES.has(p.kind)), n, m);
    }
  }
  return { props, sites, works, used };
}

// ---------------------------------------------------------------------------
// Pitches

/** Pitch sizes tried, cells (long side east–west, odd rows: the goals stand on the middle one), largest first. */
export const PITCH_SIZES: readonly (readonly [number, number])[] = [
  [9, 5],
  [8, 5],
  [7, 5],
  [7, 3],
  [6, 3],
  [5, 3],
];
/** How far a pitch may lie from its place's plot, cells between the two rectangles. */
export const PITCH_REACH = 10;
/** Candidates kept when none lies within reach (the nearest first). */
const PITCH_FAR_KEPT = 64;
/** Plan props a pitch clears from its ground: the park's own trees and benches (never a lamp: a street light's fault stands on one). */
const PITCH_CLEARS: ReadonlySet<string> = new Set(["tree", "pine", "bench", "planter"]);
/** Green spot slots the faults and the laws' marks take (`faults.jsonc` 3; the laws' after them, `GREEN_MARK_SLOTS` 4). */
const GREEN_SLOTS = [3, 7];

/** Where the pitches stand and what they change on the plan. */
export interface PitchPlacement {
  pitches: TownPitch[];
  /** The goals. */
  props: TownProp[];
  /** Plan props the pitches cleared (indices into `plan.props`). */
  cleared: Set<number>;
  /** Every cell a pitch takes. */
  cells: number[];
}

/** Cells a pitch may lie on: open grass, park or field that no plot, roof, doorstep, street end, connector, water, lamp, other prop or green spot takes. */
const pitchGround = new WeakMap<TownPlan, Uint8Array>();
function pitchOpen(plan: TownPlan): Uint8Array {
  const hit = pitchGround.get(plan);
  if (hit) return hit;
  const W = plan.width;
  const H = plan.height;
  const N = W * H;
  const open = new Uint8Array(N);
  for (let c = 0; c < N; c++) {
    const t = plan.terrain[c] as number;
    const wk = plan.water[c] as number;
    open[c] = (t === Terrain.Park || t === Terrain.Grass || t === Terrain.Field) && wk !== WaterKind.River && wk !== WaterKind.Sea && wk !== WaterKind.Lake && wk !== WaterKind.Creek ? 1 : 0;
  }
  const shut = (x: number, y: number, w: number, h: number) => {
    for (let yy = Math.max(0, y); yy < Math.min(H, y + h); yy++) for (let xx = Math.max(0, x); xx < Math.min(W, x + w); xx++) open[yy * W + xx] = 0;
  };
  for (const p of plan.plots) {
    shut(p.x, p.y - ROOF_HIDES, p.w, p.h + p.setback + ROOF_HIDES);
    if (p.front >= 0 && p.front < N) open[p.front] = 0;
  }
  for (const e of plan.streetEnds) shut(e.x, e.y, e.w, e.h);
  for (const k of plan.connectors) shut(k.x - 1, k.y - 1, k.w + 2, k.h + 2);
  // Blocked cells stay shut unless what blocks them is a prop the pitch clears.
  const clears = new Set<number>();
  for (const pr of plan.props) {
    const c = pr.y * W + pr.x;
    if (PITCH_CLEARS.has(pr.kind)) clears.add(c);
    else open[c] = 0;
  }
  for (let c = 0; c < N; c++) if (plan.blocked[c] && !clears.has(c)) open[c] = 0;
  for (const d of plan.districts) for (const slots of GREEN_SLOTS) for (const c of spotCells(plan, d.index, "green", slots)) open[c] = 0;
  pitchGround.set(plan, open);
  return open;
}

/**
 * A place's pitch rectangles, best first: a function of the plan alone. The
 * largest size that fits within reach of the place's plot (else, a park in a
 * crowded centre, the largest that fits anywhere in the town); then on the
 * plot's own district, nearest the plot, on the most park, northmost and
 * westmost.
 */
const pitchCands = new WeakMap<TownPlan, Map<number, TownPitch[]>>();
export function pitchCandidates(plan: TownPlan, place: number): TownPitch[] {
  let byPlace = pitchCands.get(plan);
  if (!byPlace) {
    byPlace = new Map();
    pitchCands.set(plan, byPlace);
  }
  const done = byPlace.get(place);
  if (done) return done;
  const out: TownPitch[] = [];
  const plot = plan.plots.find((p) => p.place === place);
  if (plot) {
    const W = plan.width;
    const H = plan.height;
    const open = pitchOpen(plan);
    // Rows of open cells: run[c] is how many open cells run east from c.
    const run = new Uint16Array(W * H);
    for (let y = 0; y < H; y++) for (let x = W - 1; x >= 0; x--) run[y * W + x] = open[y * W + x] ? (x + 1 < W ? (run[y * W + x + 1] as number) : 0) + 1 : 0;
    const sort = (xs: { r: TownPitch; k: number[] }[]) =>
      xs.sort((a, b) => {
        for (let i = 0; i < a.k.length; i++) if (a.k[i] !== b.k[i]) return (a.k[i] as number) - (b.k[i] as number);
        return 0;
      });
    // Near the plot: the largest size that fits. Else anywhere: on its district first, the nearest, then the largest.
    const far: { r: TownPitch; k: number[] }[] = [];
    for (const near of [true, false]) {
      const reach = near ? PITCH_REACH : W + H;
      for (let si = 0; si < PITCH_SIZES.length; si++) {
        const [w, h] = PITCH_SIZES[si] as readonly [number, number];
        const scored: { r: TownPitch; k: number[] }[] = [];
        for (let y = Math.max(0, plot.y - reach - h); y <= Math.min(H - h, plot.y + plot.h + reach); y++) {
          for (let x = Math.max(0, plot.x - reach - w); x <= Math.min(W - w, plot.x + plot.w + reach); x++) {
            let fits = true;
            for (let yy = y; yy < y + h && fits; yy++) if ((run[yy * W + x] as number) < w) fits = false;
            if (!fits) continue;
            const gx = Math.max(0, plot.x - (x + w), x - (plot.x + plot.w));
            const gy = Math.max(0, plot.y - (y + h), y - (plot.y + plot.h));
            if (gx + gy > reach) continue;
            let home = 0;
            let park = 0;
            for (let yy = y; yy < y + h; yy++)
              for (let xx = x; xx < x + w; xx++) {
                if (plan.district[yy * W + xx] === plot.district) home++;
                if (plan.terrain[yy * W + xx] === Terrain.Park) park++;
              }
            const r = { place, x, y, w, h };
            if (near) scored.push({ r, k: [home === w * h ? 0 : 1, gx + gy, -park, y, x] });
            else far.push({ r, k: [home === w * h ? 0 : 1, gx + gy, si, -park, y, x] });
          }
        }
        if (near && scored.length) {
          for (const c of sort(scored)) out.push(c.r);
          break;
        }
      }
      if (out.length) break;
    }
    if (!out.length) for (const c of sort(far).slice(0, PITCH_FAR_KEPT)) out.push(c.r);
  }
  byPlace.set(place, out);
  return out;
}

/** The cells of a pitch's rectangle. */
export function pitchCells(p: Pick<TownPitch, "x" | "y" | "w" | "h">, W: number): number[] {
  const out: number[] = [];
  for (let y = p.y; y < p.y + p.h; y++) for (let x = p.x; x < p.x + p.w; x++) out.push(y * W + x);
  return out;
}

/**
 * The pitches of the places the engine names, each the first of its
 * candidates that no other mark stands on now (`taken`) and that keeps a
 * cell clear of another pitch; its goals on its goal lines, the park's trees
 * and benches on it cleared. A place with no room for one has none.
 */
export function placePitches(plan: TownPlan, places: readonly number[], taken: ReadonlySet<number>): PitchPlacement {
  const W = plan.width;
  const out: PitchPlacement = { pitches: [], props: [], cleared: new Set(), cells: [] };
  const used = new Set(taken);
  for (const place of [...places].sort((a, b) => a - b)) {
    for (const r of pitchCandidates(plan, place)) {
      const cells = pitchCells({ x: r.x - 1, y: r.y - 1, w: r.w + 2, h: r.h + 2 }, W).filter((c) => c >= 0 && c < W * plan.height);
      const own = pitchCells(r, W);
      if (own.some((c) => used.has(c)) || cells.some((c) => out.cells.includes(c))) continue;
      for (const c of own) used.add(c);
      out.cells.push(...own);
      out.pitches.push(r);
      const mid = r.y + (r.h >> 1);
      out.props.push({ kind: "pitch_goal", x: r.x, y: mid, blocks: false, variant: 0 }, { kind: "pitch_goal", x: r.x + r.w - 1, y: mid, blocks: false, variant: 1 });
      const inside = new Set(own);
      plan.props.forEach((pr, i) => {
        if (inside.has(pr.y * W + pr.x)) out.cleared.add(i);
      });
      break;
    }
  }
  return out;
}
