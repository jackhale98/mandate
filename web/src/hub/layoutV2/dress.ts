// Town layout v2: the dress pass (DEC-090 D2, TOWN_GENERATION.md §9.2).
// `dressTown(plan, state)` is a pure function of the static plan and the
// town's current state. It decides which plots stand (by the plan's fill
// ranks), which are boarded up or derelict (by its decline ranks), which
// are building sites, which place is closed, and where the player's home is.
// It never moves anything: every plot keeps its index and footprint, and
// thresholds are monotonic (more housing only ever adds built plots, more
// vacancy only adds boarded ones, the same ones in the same order).
//
// Street dressing (S7, DEC-114, task B4): faults the engine reports stand on
// their spots as cues (open, being repaired, new), placed and drawn by the
// registry (./dressing); a street-light fault's cue stands in for its lamp.
// Cues never block walking and never move: a spot's cell is a function of
// the plan alone.
//
// Disasters (M6 checklist, "Disasters you can see in the street"): a
// sinkhole's cue stands on its road spot, a flood's marks on the doorsteps
// of the homes it damaged, and the homes whose people are away (and a
// condemned street's) stand boarded, all placed by the registry
// (./dressing) and gone as the engine's numbers fall.
//
// Laws (M6 checklist, "The player's impact", item 3): the marks the engine
// reports a town's laws leave (works by stage, a homes programme's building
// sites, tenants' notices, grants' shop fronts, kept greens) stand where
// the registry (./dressing) places them, and go when the engine stops
// reporting them. A homes programme's sites take only land kept for
// building (reserved plots), never a standing home.
//
// Pitches (the team, STAGED_ARCS §8 item 10): where the engine says a club
// plays, a pitch lies on open grass beside that place, with its goals, placed
// by the registry (./dressing `placePitches`); the park's trees and benches
// on it are cleared, and it is walked on as grass.
//
// Stage A state comes from what the game sends today (see `stateFromViews`):
// current neighbourhood populations, the town's vacancy and unemployment.
// Gaps (TownStateView, §4.2, task E3): baselines (the plan's populations
// stand in), housing stock and pipeline, place status (closed works),
// protections and disasters.
import type { MunicipalityView } from "../../engine/protocol/MunicipalityView";
import type { HiddenLot, TownLocation } from "../townInput";
import { Terrain, locationCell, type PlotState, type TownBuilding, type TownConnector, type TownDisasterNote, type TownDistrict, type TownMap } from "../townLayout";
import { HOOD_KINDS, type HoodKind } from "../townInput";
import { mix } from "../rng";
import { lawNotes, placeCues, placeDisasters, placeLawMarks, placePitches, type DressFault, type DressHoodDisaster, type DressLawMark } from "./dressing";
import type { TownPlan } from "./plan";
import { WaterKind, type PlanPlot } from "./work";

export interface TownState {
  /** The player's home neighbourhood (their house stands there), if any. */
  home: number | null;
  /** Where the player is now. */
  location: TownLocation;
  /** Population per neighbourhood now (absent: as at baseline). */
  hoods?: { id: number; population: number }[];
  /** Vacant share of homes, 0..1. */
  vacancy?: number;
  unemployment?: number;
  /** Housing stock against the baseline, per mille (absent: follows population). */
  housingPm?: number;
  /** Homes in the pipeline, as a share of stock per mille (building sites). */
  pipelinePm?: number;
  /** Places that are closed (a works shut down): shown closed, never removed. */
  closedPlaces?: number[];
  /** Faults on the town's streets (`TownStateView.faults`): each shows its cue on its spot. */
  faults?: DressFault[];
  /** Neighbourhoods a disaster has marked (`TownStateView.neighborhoods`: damage, people away, a sinkhole). */
  disasters?: DressHoodDisaster[];
  /** The marks the town's laws leave (`TownStateView.neighborhoods[].marks`). */
  laws?: DressLawMark[];
  /** Places a club plays at (`TownStateView.places[].pitch`): each has a pitch beside it. */
  pitches?: number[];
  /**
   * Hidden places (G2, `TownPlacesView.hidden` and `found`): their plots stand as the ordinary
   * building each looks like, unnamed and with no door to the place, until found; once found,
   * the same building with the place behind its door and its sign up. The plan is the same
   * either way, so finding one moves nothing.
   */
  hidden?: HiddenLot[];
}

/** The dress state from what the game sends today (stage A). */
export function stateFromViews(muni: Pick<MunicipalityView, "neighborhoods" | "economy"> | null, home: number | null, location: TownLocation): TownState {
  return {
    home,
    location,
    hoods: muni?.neighborhoods.map((h) => ({ id: h.id, population: Math.round(h.population) })) ?? [],
    vacancy: muni?.economy?.vacancy ?? 0.05,
    unemployment: muni?.economy?.unemployment ?? 0.06,
  };
}

const RESIDENTIAL = new Set(["house", "terrace", "farmhouse", "cottage"]);
const hoodKind = (k: string): HoodKind => ((HOOD_KINDS as readonly string[]).includes(k) ? (k as HoodKind) : "inner");

/** The connectors as the map carries them (DEC-090 vocabulary). */
function mapConnectors(plan: TownPlan): TownConnector[] {
  return plan.connectors.map((c) => ({ kind: c.kind, x: c.x, y: c.y, w: c.w, h: c.h, axis: c.axis, name: c.name }));
}

/** Dress a plan for a state: the TownMap the hub, the overview and the text alternative draw. */
export function dressTown(plan: TownPlan, state: TownState): TownMap {
  const W = plan.width;
  const H = plan.height;
  const N = W * H;
  const terrain = new Uint8Array(plan.terrain);
  const states: PlotState[] = plan.plots.map(() => "built");
  const closed = new Set(state.closedPlaces ?? []);
  const vacancy = Math.max(0, state.vacancy ?? 0.05);

  for (const d of plan.districts) {
    const pop = state.hoods?.find((h) => h.id === d.id)?.population ?? d.baselinePopulation;
    const popPm = d.baselinePopulation > 0 ? Math.floor((pop * 1000) / d.baselinePopulation) : 1000;
    const housingPm = state.housingPm ?? popPm;
    const fillers = plan.plots.map((p, i) => ({ p, i })).filter((x) => x.p.district === d.index && x.p.place === null && !x.p.landmark);
    const n = fillers.length;
    // Built: the first plots by fill rank, as many as the housing calls for (growth fills reserved land).
    const built = Math.max(0, Math.min(n, Math.floor((d.baselineBuilt * Math.max(0, housingPm)) / 1000)));
    const pipeline = Math.max(0, Math.min(n - built, Math.ceil((n * (state.pipelinePm ?? (housingPm > 1000 ? 30 : 0))) / 1000)));
    for (const { p, i } of fillers) states[i] = p.fillRank < built ? "built" : p.fillRank < built + pipeline ? "construction" : "reserved";
    // Decline, by decline rank among the built: derelict after a sustained fall of about 20%, boarded above about 5% vacancy.
    const fall = Math.max(0, 1000 - popPm);
    const derelict = fall > 200 ? Math.floor((built * Math.min(400, (fall - 200) * 2)) / 1000) : 0;
    const boarded = Math.floor((built * Math.min(500, Math.max(0, Math.floor((vacancy - 0.05) * 2000)))) / 1000);
    const declining = fillers.filter((x) => states[x.i] === "built").sort((a, b) => a.p.declineRank - b.p.declineRank || a.i - b.i);
    declining.forEach((x, k) => {
      if (k < derelict) states[x.i] = "derelict";
      else if (k < derelict + boarded) states[x.i] = "boarded";
    });
  }
  // Disasters: the homes whose people are away, and a condemned street's, stand boarded (only standing homes).
  const cues = state.faults?.length ? placeCues(plan, state.faults) : [];
  const disasters = state.disasters?.length ? placeDisasters(plan, state.disasters, new Set(cues.map((c) => c.cell)), (i) => states[i] === "built") : null;
  for (const [i, st] of disasters?.boarded ?? []) states[i] = st;
  // Laws: their marks (none on a fault's or a disaster's cell), and a homes programme's building sites on reserved land.
  const lawTaken = new Set([...cues.map((c) => c.cell), ...(disasters?.props ?? []).map((p) => p.y * W + p.x)]);
  const laws = state.laws?.length ? placeLawMarks(plan, state.laws, lawTaken, (i) => states[i] as PlotState) : null;
  for (const [i, st] of laws?.sites ?? []) if (states[i] === "reserved") states[i] = st;
  // Pitches: on open grass beside their place, on no other mark's cell; walked on as grass.
  const pitches = state.pitches?.length ? placePitches(plan, state.pitches, laws?.used ?? lawTaken) : null;
  for (const c of pitches?.cells ?? []) terrain[c] = Terrain.Grass;
  // Closed places stand boarded up (a closed works: gates shut, no smoke).
  plan.plots.forEach((p, i) => {
    if (p.place !== null) states[i] = closed.has(p.place) ? "boarded" : "built";
  });

  // The player's home: the first residential plot by fill rank in their neighbourhood, built for them.
  let homePlot = -1;
  const homeD = state.home !== null ? plan.districts.find((d) => d.id === state.home) : undefined;
  if (homeD) {
    const cands = plan.plots
      .map((p, i) => ({ p, i }))
      .filter((x) => x.p.district === homeD.index && x.p.place === null && !x.p.landmark)
      .sort((a, b) => (RESIDENTIAL.has(a.p.kind) ? 0 : 1) - (RESIDENTIAL.has(b.p.kind) ? 0 : 1) || a.p.fillRank - b.p.fillRank || a.i - b.i);
    // A neighbourhood whose land is all places (a small random town): the nearest house outside it.
    const dist = (p: PlanPlot) => Math.abs(p.x + (p.w >> 1) - homeD.centre.x) + Math.abs(p.y + (p.h >> 1) - homeD.centre.y);
    const nearest = () =>
      plan.plots
        .map((p, i) => ({ p, i }))
        .filter((x) => x.p.place === null && !x.p.landmark)
        .sort((a, b) => (RESIDENTIAL.has(a.p.kind) ? 0 : 1) - (RESIDENTIAL.has(b.p.kind) ? 0 : 1) || dist(a.p) - dist(b.p) || a.i - b.i)[0];
    const c = cands[0] ?? nearest();
    if (c) {
      homePlot = c.i;
      states[c.i] = "built";
    }
  }

  // Paint what stands. A hidden place not found yet is an ordinary building (G2); found, the same walls with its sign.
  const hidden = new Map((state.hidden ?? []).filter((h) => !h.found).map((h) => [h.place, h.looksLike]));
  const found = new Map((state.hidden ?? []).filter((h) => h.found).map((h) => [h.place, h.looksLike]));
  const buildings: TownBuilding[] = plan.plots.map((p: PlanPlot, i) => {
    const st = states[i] as PlotState;
    const home = i === homePlot;
    const looks = p.place !== null ? hidden.get(p.place) : undefined;
    const look = p.place !== null ? found.get(p.place) : undefined;
    for (let y = p.y; y < p.y + p.h; y++) for (let x = p.x; x < p.x + p.w; x++) terrain[y * W + x] = st === "reserved" ? p.ground : Terrain.Building;
    if (st !== "reserved") terrain[(p.y + p.h - 1) * W + p.doorX] = Terrain.Door;
    return {
      index: i,
      x: p.x,
      y: p.y,
      w: p.w,
      h: p.h,
      doorX: p.doorX,
      doorY: p.y + p.h - 1,
      front: p.front,
      place: looks !== undefined ? null : p.place,
      kind: home ? "home" : (looks ?? p.kind),
      ...(look !== undefined ? { look } : {}),
      name: looks !== undefined ? "" : p.name,
      district: p.district,
      home,
      landmark: looks !== undefined ? false : p.landmark,
      style: mix(plan.seed, p.x, p.y, p.w * 31 + p.h),
      state: st,
    };
  });
  const solid = new Uint8Array(N);
  for (let c = 0; c < N; c++) {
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
  // A pitch's ground is clear (the trees and benches it cleared blocked it in the plan).
  for (const c of pitches?.cells ?? []) solid[c] = 0;
  // An open sinkhole's cordon blocks walking (walkers go round it), where the ground about it leaves a way round.
  for (const p of disasters?.props ?? []) if (p.kind === "cue_sinkhole_open") cordon(solid, W, H, p.y * W + p.x);

  const districts: TownDistrict[] = plan.districts.map((d) => ({
    index: d.index,
    id: d.id,
    name: d.name,
    kind: hoodKind(d.kind),
    centre: { x: d.centre.x, y: d.centre.y },
    street: d.street,
    cells: d.cells,
    bounds: { ...d.bounds },
  }));
  // Faults: each cue on its spot; a street light's cue stands in for its lamp. Then the disasters' marks.
  let props = plan.props;
  if (cues.length || pitches?.cleared.size) {
    const gone = new Set([...cues.map((c) => c.replaces).filter((i): i is number => i !== null), ...(pitches?.cleared ?? [])]);
    props = [...plan.props.filter((_, i) => !gone.has(i)), ...cues.map((c) => c.prop)];
  }
  if (disasters?.props.length) props = [...props, ...disasters.props];
  if (laws?.props.length) props = [...props, ...laws.props];
  if (pitches?.props.length) props = [...props, ...pitches.props];
  const places = buildings
    .filter((b) => b.place !== null)
    .map((b) => ({ place: b.place as number, building: b.index }))
    .sort((a, b) => a.place - b.place);
  const map: TownMap = {
    version: plan.version,
    seed: plan.seed,
    municipality: plan.municipality,
    width: W,
    height: H,
    terrain,
    elevation: plan.elevation,
    connectors: mapConnectors(plan),
    streetAxis: plan.streetAxis,
    streetEnds: plan.streetEnds.map((e) => ({ ...e })),
    solid,
    district: plan.district,
    buildings,
    districts,
    props,
    places,
    square: { ...plan.square },
    water: plan.waterSide,
    homeBuilding: homePlot >= 0 ? homePlot : null,
    start: 0,
  };
  // Works the kit draws in full (DEC-099), and every law's mark for the overview map and its text.
  if (laws?.works.length) map.works = laws.works;
  if (state.laws?.length) map.laws = lawNotes(state.laws);
  if (state.disasters?.length) map.disasters = disasterNotes(state.disasters);
  if (pitches?.pitches.length) map.pitches = pitches.pitches;
  const core = plan.districts.find((d) => d.kind === "core") ?? plan.districts[0];
  map.start = locationCell(map, state.location) ?? core?.street ?? plan.square.y * W + plan.square.x;
  return map;
}

/** How far round a cordon a way round is looked for, tiles. */
const CORDON_REACH = 6;

/**
 * Block a cordoned cell (an open sinkhole), but only where the open ground about it still joins up without it: its
 * open neighbours must reach each other within `CORDON_REACH` tiles. A hole on a lane that is the only way through
 * stays crossable rather than cut the town in two. Deterministic: a function of the plan and the hole's cell.
 */
export function cordon(solid: Uint8Array, W: number, H: number, cell: number): boolean {
  const cx = cell % W;
  const cy = Math.floor(cell / W);
  if (solid[cell]) return false;
  const near = (c: number) => Math.abs((c % W) - cx) <= CORDON_REACH && Math.abs(Math.floor(c / W) - cy) <= CORDON_REACH;
  const step = (c: number) =>
    [c % W > 0 ? c - 1 : -1, c % W < W - 1 ? c + 1 : -1, c >= W ? c - W : -1, c < (H - 1) * W ? c + W : -1].filter((n) => n >= 0 && n !== cell && !solid[n] && near(n));
  const open = step(cell);
  if (open.length === 0) return false;
  const seen = new Set<number>([open[0] as number]);
  const queue = [open[0] as number];
  while (queue.length) {
    for (const n of step(queue.shift() as number)) {
      if (seen.has(n)) continue;
      seen.add(n);
      queue.push(n);
    }
  }
  if (!open.every((n) => seen.has(n))) return false;
  solid[cell] = 1;
  return true;
}

/** The disasters' marks for the overview map and its text: a sinkhole while it is open or worked on, a hazard's damage to homes, people away. */
export function disasterNotes(list: readonly DressHoodDisaster[]): TownDisasterNote[] {
  const out: TownDisasterNote[] = [];
  for (const d of list) {
    const scar = d.scar && (d.scar.cue === "sinkhole_open" || d.scar.cue === "sinkhole_works") ? (d.scar.cue === "sinkhole_open" ? "sinkhole" : "sinkhole_works") : null;
    if (scar) out.push({ hood: d.hood, kind: scar });
    if (d.damage && d.damage.pm > 0 && !(scar && d.damage.hazard === "subsidence")) out.push({ hood: d.hood, kind: d.damage.hazard });
    if (d.away > 0) out.push({ hood: d.hood, kind: "away" });
  }
  return out;
}

/** A short stable hash of a dressed map (v1's `mapHash` plus elevation, connectors and plot states). */
export function dressHash(map: TownMap): string {
  let h = 0x811c9dc5;
  const feed = (n: number) => {
    h ^= n & 0xff;
    h = Math.imul(h, 0x01000193);
    h ^= (n >>> 8) & 0xff;
    h = Math.imul(h, 0x01000193);
  };
  const ST: Record<string, number> = { built: 1, reserved: 2, construction: 3, boarded: 4, derelict: 5 };
  feed(map.width);
  feed(map.height);
  for (let i = 0; i < map.terrain.length; i++) feed((map.terrain[i] as number) | ((map.solid[i] as number) << 5) | (((map.elevation?.[i] as number | undefined) ?? 0) << 6));
  for (const b of map.buildings) for (const n of [b.x, b.y, b.w, b.h, b.doorX, b.place ?? 0xffff, b.district, ST[b.state ?? "built"] ?? 0, b.home ? 1 : 0]) feed(n);
  for (const c of map.connectors ?? []) for (const n of [c.x, c.y, c.w, c.h]) feed(n);
  for (const e of map.streetEnds ?? []) for (const n of [e.x, e.y, e.w, e.h, e.kind.length, e.facing.length]) feed(n);
  if (map.streetAxis) for (let i = 0; i < map.streetAxis.length; i++) if (map.streetAxis[i]) feed(i * 4 + (map.streetAxis[i] as number));
  for (const p of map.props) feed(p.x * 31 + p.y);
  // Fault cues (B4): which drawing stands where (absent from every map without faults, so their hashes are as before).
  for (const p of map.props) if (p.fault !== undefined) for (let i = 0; i < p.kind.length; i++) feed(p.kind.charCodeAt(i) + p.variant * 256);
  // Disasters' marks (likewise absent from every map without one).
  for (const p of map.props) if (p.scar !== undefined || p.damage !== undefined) for (let i = 0; i < p.kind.length; i++) feed(p.kind.charCodeAt(i) + 512);
  // Laws' marks (likewise absent from every map without one).
  for (const p of map.props) if (p.law !== undefined) for (let i = 0; i < p.kind.length; i++) feed(p.kind.charCodeAt(i) + 1024);
  // Works sites (likewise absent from every map without one): where, which kit kind, which stage and how far.
  for (const w of map.works ?? []) {
    for (let i = 0; i < w.form.length; i++) feed(w.form.charCodeAt(i) + 2048);
    for (let i = 0; i < w.stage.length; i++) feed(w.stage.charCodeAt(i) + 2048);
    for (const n of [w.id, w.progress, w.months, w.plot ?? 0xffff, w.site.yard.x, w.site.yard.y, w.site.front[0], w.site.front[1]]) feed(n);
  }
  return (h >>> 0).toString(16).padStart(8, "0");
}
