/// <reference types="node" />
// Works sites in the street (DEC-099; M6 checklist, "make it visible"), over
// the real towns dumped from the engine (../fixtures/towns-v2.json): a works
// the kit draws in full stands on the ground it belongs on (a flood wall
// along the water's edge, a community centre on land kept for building or
// round its place's own building, a road scheme on the carriageway), keeps
// its site through every stage, leaves the town valid, and falls back to its
// cue on the green spot where the plan has no such ground. A transit
// service's timetable stands on a stop spot after every fault's.
import { readFileSync } from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";
import { townSeed, Terrain } from "../townLayout";
import { lookFor } from "../render/worksArt";
import { checkTownV2 } from "./check";
import { spotCells, type DressLawMark } from "./dressing";
import { GEO_FIXTURES, type GeoFixture } from "./fixtures";
import { dressHash, dressTown, layoutTownV2, type TownState } from "./index";
import { parseJsonc } from "./jsonc";
import { WaterKind } from "./work";
import { bankRuns, type DressWorksSite } from "./worksSites";

vi.setConfig({ testTimeout: 120_000 });

const here = path.dirname(fileURLToPath(import.meta.url));
const FAULTS = (parseJsonc(readFileSync(path.resolve(here, "../../../../content/base/faults.jsonc"), "utf8")) as { value: { faults: { spot: { kind: string; slots: number } }[] } }).value.faults;
const GREEN_BASE = Math.max(...FAULTS.filter((k) => k.spot.kind === "green").map((k) => k.spot.slots));
const STOP_BASE = Math.max(0, ...FAULTS.filter((k) => k.spot.kind === "stop").map((k) => k.spot.slots));
const SEEDS = [...new Set(GEO_FIXTURES.map((f) => f.seed))].slice(0, 8);
const towns = (seed: string) => GEO_FIXTURES.filter((f) => f.seed === seed);
const seedOf = (f: GeoFixture) => townSeed(f.seed, f.input.municipality);
const STAGES = ["approved", "building", "open", "stalled", "abandoned"] as const;

const works = (hood: number, form: string, ground: string, stage: string, place: number | null = null, kind = form === "civic" ? "community_centre" : form): DressLawMark => {
  const w: DressWorksSite = { id: 7, kind, form, ground, stage, progress: stage === "approved" ? 0 : stage === "open" ? 100 : 55, months: stage === "abandoned" ? 14 : stage === "stalled" ? 2 : 0, seed: 0x5eed };
  const cue = stage === "approved" ? "law_works_approved" : stage === "building" ? "law_works_site" : `law_works_${stage}`;
  return { hood, kind: "works", law: 3, cue, spot: place === null ? { kind: "green", slot: GREEN_BASE + 1, slots: GREEN_BASE + 4 } : null, place, count: 0, works: w };
};

const wet = (plan: { water: Uint8Array; terrain: Uint8Array }, c: number) => {
  const k = plan.water[c] as number;
  return k === WaterKind.River || k === WaterKind.Sea || k === WaterKind.Lake || plan.terrain[c] === Terrain.Water;
};

let banks = 0;
let fallbacks = 0;
let plots = 0;
let roads = 0;

describe.each(SEEDS)("works sites: seed %s", (seed) => {
  for (const f of towns(seed)) {
    it(`${f.input.municipality} (${f.source}): each works on its own ground, the same through its stages`, () => {
      const { plan } = layoutTownV2(f.input, f.geo, seedOf(f));
      const base: TownState = { home: f.input.home, location: f.input.location };
      const plain = dressTown(plan, base);
      const W = plan.width;
      for (const d of plan.districts) {
        // A flood wall: along the water's edge (land beside river, sea or lake water), the same run at every stage.
        const runs = bankRuns(plan, d.index).filter((r) => r.cells.length >= 2);
        let site: string | null = null;
        for (const stage of STAGES) {
          const map = dressTown(plan, { ...base, laws: [works(d.id, "flood_wall", "bank", stage)] });
          const w = map.works?.[0];
          if (!w) {
            // Fallback: no bank near enough; the stage's cue on the green.
            expect(runs, `${d.name}: a bank but no wall`).toEqual([]);
            const cue = map.props.find((p) => p.law === d.id);
            const greens = spotCells(plan, d.index, "green", GREEN_BASE + 4);
            if (greens.length > GREEN_BASE + 1) expect(cue && cue.y * W + cue.x).toBe(greens[GREEN_BASE + 1]);
            if (stage === "building") fallbacks++;
            continue;
          }
          expect(w.form).toBe("flood_wall");
          expect(w.stage).toBe(stage);
          const pieces = w.site.pieces ?? [];
          expect(pieces.length).toBeGreaterThanOrEqual(2);
          for (const p of pieces) {
            const c = p.y * W + p.x;
            expect(wet(plan, c), `${d.name}: wall in the water`).toBe(false);
            const beside = [c - W, c + W, c - 1, c + 1].filter((n) => n >= 0 && n < W * plan.height);
            expect(beside.some((n) => wet(plan, n)), `${d.name}: wall at (${p.x}, ${p.y}) not on the water's edge`).toBe(true);
            expect(plan.plots.some((q) => p.x >= q.x && p.x < q.x + q.w && p.y >= q.y && p.y < q.y + q.h), `${d.name}: wall on a plot`).toBe(false);
          }
          // No cue for it: the kit draws it.
          expect(map.props.some((p) => p.law === d.id)).toBe(false);
          expect(map.solid).toEqual(plain.solid);
          const key = JSON.stringify(w.site);
          if (site === null) site = key;
          else expect(key, `${d.name}: the site moved at ${stage}`).toBe(site);
          if (stage === "building") banks++;
        }

        // A community centre on land kept for building: the plot rises by stage; the yard beside it on open ground.
        const reserved = plain.buildings.filter((b) => b.district === d.index && b.state === "reserved" && b.place === null && !b.landmark);
        let plot: number | null = null;
        for (const stage of STAGES) {
          const map = dressTown(plan, { ...base, laws: [works(d.id, "civic", "plot", stage)] });
          const w = map.works?.[0];
          if (!reserved.length) {
            expect(w).toBeUndefined();
            continue;
          }
          expect(w, `${d.name}: no site on its reserved land`).toBeDefined();
          if (!w) continue;
          expect(w.plot).not.toBeNull();
          const i = w.plot as number;
          if (plot === null) plot = i;
          else expect(i, `${d.name}: the plot moved`).toBe(plot);
          expect(plain.buildings[i]?.state).toBe("reserved");
          expect(map.buildings[i]?.state).toBe(stage === "approved" ? "reserved" : stage === "open" ? "built" : "construction");
          expect(w.site.slot).toMatchObject({ x: plan.plots[i]?.x, y: plan.plots[i]?.y, w: plan.plots[i]?.w, h: plan.plots[i]?.h });
          // The yard stands on no standing building.
          const y = w.site.yard;
          for (let yy = y.y; yy < y.y + y.h; yy++)
            for (let xx = y.x; xx < y.x + y.w; xx++) {
              const b = map.buildings.find((q) => xx >= q.x && xx < q.x + q.w && yy >= q.y && yy < q.y + q.h);
              expect(b === undefined || b.state === "reserved", `${d.name}: yard on ${b?.kind}`).toBe(true);
            }
          expect(checkTownV2(map, plan, f.input)).toEqual([]);
          if (stage === "building") plots++;
        }

        // A road scheme: on the carriageway.
        const road = dressTown(plan, { ...base, laws: [works(d.id, "road", "road", "building")] }).works?.[0];
        if (road) {
          for (const [x, y] of road.site.cells ?? []) expect(plan.terrain[y * W + x]).toBe(Terrain.Road);
          expect((road.site.cells ?? []).length).toBeGreaterThanOrEqual(4);
          roads++;
        }

        // A transit service's timetable: on the stop spot after every fault's.
        const stops = spotCells(plan, d.index, "stop", STOP_BASE + 1);
        const t = dressTown(plan, { ...base, laws: [{ hood: d.id, kind: "transit", law: 4, cue: "law_transit_stop", spot: { kind: "stop", slot: STOP_BASE, slots: STOP_BASE + 1 }, place: null, count: 0 }] });
        const cue = t.props.filter((p) => p.law === d.id);
        if (stops.length > STOP_BASE) expect(cue.map((p) => [p.y * W + p.x, p.kind])).toEqual([[stops[STOP_BASE], "cue_law_transit_stop"]]);
      }
      // A works at a place: round its own building, which stays.
      const placed = plan.plots.findIndex((p) => p.place !== null && p.front >= 0);
      const pp = plan.plots[placed];
      if (pp && pp.place !== null) {
        const hood = plan.districts[pp.district]?.id ?? 0;
        const map = dressTown(plan, { ...base, laws: [works(hood, "civic", "plot", "building", pp.place, "incubator")] });
        const w = map.works?.[0];
        expect(w?.plot).toBe(placed);
        expect(w?.keeps).toBe(true);
        expect(map.buildings[placed]?.state).toBe("built");
      }
      // No works: hashes as before; a works: a different hash, deterministic.
      expect(dressHash(dressTown(plan, { ...base, laws: [] }))).toBe(dressHash(plain));
      const d0 = plan.districts[0];
      if (d0) {
        const a = dressTown(plan, { ...base, laws: [works(d0.id, "civic", "plot", "building")] });
        expect(dressHash(dressTown(plan, { ...base, laws: [works(d0.id, "civic", "plot", "building")] }))).toBe(dressHash(a));
      }
    });
  }
});

describe("works sites: across the fixture towns", () => {
  it("found banks, plots and roads (the tests above are not empty)", () => {
    expect(banks).toBeGreaterThan(0);
    expect(plots).toBeGreaterThan(0);
    expect(roads).toBeGreaterThan(0);
    // Districts with no water near: the documented fallback (the cue on the green).
    expect(fallbacks).toBeGreaterThanOrEqual(0);
  });
});

describe("works looks by stage", () => {
  const w = { form: "flood_wall", progress: 55, months: 0, seed: 9, keeps: false };
  it("approved: the board alone; building, open, stalled, abandoned: the kit's", () => {
    const approved = lookFor({ ...w, stage: "approved", progress: 0 });
    expect(approved?.parts.map((p) => [p.role, p.n])).toEqual([["front", 0]]);
    const building = lookFor({ ...w, stage: "building" });
    expect(building?.phase).toBe("building");
    expect(building?.parts.some((p) => p.role === "structure")).toBe(true);
    expect(lookFor({ ...w, stage: "open", progress: 100 })?.phase).toBe("open");
    const stalled = lookFor({ ...w, stage: "stalled", months: 1 });
    const abandoned = lookFor({ ...w, stage: "abandoned", months: 14 });
    expect(stalled?.phase).toBe("stalled");
    expect(abandoned?.decay).toBeGreaterThan(stalled?.decay ?? 0);
    expect(lookFor({ ...w, form: "park", stage: "building" })).toBeNull();
  });
  it("a works at a place keeps its building: no lot, no frame, no new facade", () => {
    for (const stage of STAGES) {
      const look = lookFor({ ...w, form: "civic", stage, keeps: true, progress: stage === "open" ? 100 : 60 });
      expect(look?.parts.every((p) => p.role !== "ground" && (p.role !== "structure" || p.id.startsWith("scaffold")))).toBe(true);
    }
  });
});
