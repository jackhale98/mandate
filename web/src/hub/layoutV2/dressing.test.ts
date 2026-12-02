/// <reference types="node" />
// Street dressing (S7, DEC-114, task B4), over the real towns dumped from the
// engine (../fixtures/towns-v2.json) in eight run seeds: every spot of every
// fault kind (content/base/faults.jsonc, read here, never restated) has a
// cell on its neighbourhood's streets that never moves; a fault opened, being
// repaired and new shows three different cues on that cell; the cues move
// nothing else, block no one, and keep the town valid (the T2 checks).
import { readFileSync } from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";
import { FAULT_CUES, FLOOD_CUES, SINKHOLE_CUES } from "../../../../tools/pixelkit/art/mandate/faultCues";
import { townSeed, Terrain } from "../townLayout";
import { checkTownV2 } from "./check";
import { cueProp, DRAWN_CUES, dressDisasters, dressFaults, faultCell, FLOOD_MARKS, spotCells, SPOTS, type DressFault, type DressHoodDisaster } from "./dressing";
import { GEO_FIXTURES, type GeoFixture } from "./fixtures";
import { dressHash, dressTown, layoutTownV2, type TownState } from "./index";
import { parseJsonc } from "./jsonc";

vi.setConfig({ testTimeout: 120_000 });

interface FaultKind {
  id: string;
  spot: { kind: string; slots: number };
  cue: { open: string; repairing: string; new: string };
}
const here = path.dirname(fileURLToPath(import.meta.url));
const KINDS = (parseJsonc(readFileSync(path.resolve(here, "../../../../content/base/faults.jsonc"), "utf8")) as { value: { faults: FaultKind[] } }).value.faults;
const STATUSES = [
  ["open", "open"],
  ["repairing", "repairing"],
  ["fixed", "new"],
] as const;

/** The first eight run seeds of the fixture towns, each with its towns. */
const SEEDS = [...new Set(GEO_FIXTURES.map((f) => f.seed))].slice(0, 8);
const towns = (seed: string) => GEO_FIXTURES.filter((f) => f.seed === seed);
const seedOf = (f: GeoFixture) => townSeed(f.seed, f.input.municipality);
const fault = (id: number, hood: number, k: FaultKind, slot: number, status: string, cue: string): DressFault => ({ id, hood, spot: { kind: k.spot.kind, slot, slots: k.spot.slots }, status, cue });

describe("street dressing: the registry", () => {
  it("knows every spot kind the content uses, and draws every cue it names", () => {
    expect(KINDS.length).toBeGreaterThan(0);
    for (const k of KINDS) {
      expect(SPOTS[k.spot.kind], `${k.id}: spot kind ${k.spot.kind}`).toBeDefined();
      for (const cue of Object.values(k.cue)) expect(DRAWN_CUES, `${k.id}: ${cue}`).toContain(cue);
    }
    // The registry's list is the art kit's.
    expect([...DRAWN_CUES].sort()).toEqual([...FAULT_CUES].sort());
  });

  it("maps a cue to its drawing, and a cue with none to its status's stand-in", () => {
    expect(cueProp("lamp_dark", "open")).toBe("cue_lamp_dark");
    expect(cueProp("not_drawn", "open")).toBe("cue_fault_open");
    expect(cueProp("not_drawn", "repairing")).toBe("cue_fault_repairing");
    expect(cueProp("not_drawn", "fixed")).toBe("cue_fault_new");
  });

  it("reads only the view's spot, status and cue", () => {
    const view = { id: 7, kind: "fault.x", asset: "a", name_key: "", what_key: "", args: {}, neighborhood: 3, spot: { kind: "road", slot: 1, slots: 5 }, status: "open", cue: "pothole", opened: { year: 1, month: 1, day: 1, iso: "" }, moved_up: false, next_in_queue: true, see: {} as never, here: false } as never;
    expect(dressFaults([view])).toEqual([{ id: 7, hood: 3, spot: { kind: "road", slot: 1, slots: 5 }, status: "open", cue: "pothole" }]);
    expect(dressFaults(undefined)).toEqual([]);
  });
});

describe.each(SEEDS)("street dressing: seed %s", (seed) => {
  for (const f of towns(seed)) {
    it(`${f.input.municipality} (${f.source}): every spot has a fixed cell; open, repairing and new show three cues there; nothing else moves`, () => {
      const { plan } = layoutTownV2(f.input, f.geo, seedOf(f));
      const base: TownState = { home: f.input.home, location: f.input.location };
      const plain = dressTown(plan, base);
      const W = plan.width;
      let id = 1;
      for (const d of plan.districts) {
        const claimed = new Map<number, string>();
        for (const k of KINDS) {
          const cells = spotCells(plan, d.index, k.spot.kind, k.spot.slots);
          // Every slot has room in a neighbourhood with streets; never two spots on one cell.
          expect(cells.length, `${d.name}: ${k.id}`).toBe(k.spot.slots);
          for (const c of cells) {
            expect(plan.district[c], `${d.name}: ${k.id} cell outside its neighbourhood`).toBe(d.index);
            expect(plain.solid[c], `${d.name}: ${k.id} on a solid cell`).toBe(0);
            expect(plain.terrain[c]).not.toBe(Terrain.Building);
            expect(claimed.get(c), `${d.name}: ${k.id} shares a cell`).toBeUndefined();
            claimed.set(c, k.id);
          }
          // A pure function of the plan: asked again (and with more slots), the same cells.
          expect(spotCells(plan, d.index, k.spot.kind, k.spot.slots)).toEqual(cells);
        }
      }
      // Each kind's first and last spot in the home neighbourhood, in each status.
      const home = plan.districts.find((d) => d.id === f.input.home) ?? plan.districts[0];
      if (!home) throw new Error("no district");
      for (const k of KINDS) {
        for (const slot of [0, k.spot.slots - 1]) {
          const cell = faultCell(plan, fault(0, home.id, k, slot, "open", k.cue.open));
          expect(cell).not.toBeNull();
          const seen = new Set<string>();
          for (const [status, key] of STATUSES) {
            const fl = fault(id++, home.id, k, slot, status, k.cue[key]);
            const map = dressTown(plan, { ...base, faults: [fl] });
            const cues = map.props.filter((p) => p.fault !== undefined);
            expect(cues).toHaveLength(1);
            const cue = cues[0];
            expect(cue?.y === undefined ? -1 : cue.y * W + cue.x, `${k.id} ${status}: on its spot`).toBe(cell);
            expect(cue?.kind).toBe(`cue_${k.cue[key]}`);
            expect(cue?.blocks).toBe(false);
            seen.add(cue?.kind ?? "");
            // Nothing else moves: the same buildings, ground and walking; the other props as planned (a lamp gives way to its cue).
            expect(map.terrain).toEqual(plain.terrain);
            expect(map.solid).toEqual(plain.solid);
            expect(map.buildings).toEqual(plain.buildings);
            const others = map.props.filter((p) => p.fault === undefined);
            const replaced = plain.props.filter((p) => !others.includes(p));
            expect(replaced.length).toBeLessThanOrEqual(1);
            if (replaced.length) expect(replaced[0]?.kind).toBe("lamp");
            if (replaced.length) expect((replaced[0]?.y ?? -1) * W + (replaced[0]?.x ?? -1)).toBe(cell);
            // Deterministic, and a different map hash only through the cue.
            expect(dressHash(dressTown(plan, { ...base, faults: [fl] }))).toBe(dressHash(map));
            expect(dressHash(map)).not.toBe(dressHash(plain));
          }
          expect(seen.size, `${k.id}: three different cues`).toBe(3);
        }
      }
      // Every fault at once (each kind's every slot in every neighbourhood): still a valid town (T2), each cue on its own cell.
      const all: DressFault[] = plan.districts.flatMap((d) => KINDS.flatMap((k) => Array.from({ length: k.spot.slots }, (_, slot) => fault(id++, d.id, k, slot, "repairing", k.cue.repairing))));
      const busy = dressTown(plan, { ...base, faults: all });
      const cueCells = busy.props.filter((p) => p.fault !== undefined).map((p) => p.y * W + p.x);
      expect(cueCells.length).toBe(all.length);
      expect(new Set(cueCells).size).toBe(cueCells.length);
      expect(checkTownV2(busy, plan, f.input)).toEqual([]);
    });
  }
});

// Disasters you can see in the street (M6 checklist, "The player's impact",
// item 3): a sinkhole's cue on its road spot (the slot after every pothole's),
// a flood's marks on damaged homes' doorsteps in proportion to the damage,
// boarded homes for the people away; all fixed for the run and gone with
// the engine's numbers.
const HOLE_SLOT = Math.max(...KINDS.filter((k) => k.spot.kind === "road").map((k) => k.spot.slots));
const hole = (hood: number, cue: string, boarded = false): DressHoodDisaster => ({ hood, damage: { hazard: "subsidence", pm: 45 }, away: 300, population: 4000, scar: { spot: { kind: "road", slot: HOLE_SLOT, slots: HOLE_SLOT + 1 }, cue, boarded } });
const flood = (hood: number, pm: number, away = 0): DressHoodDisaster => ({ hood, damage: pm > 0 ? { hazard: "flood", pm } : null, away, population: 4000, scar: null });
const marksOf = (props: readonly { kind: string; x: number; y: number; damage?: number }[], W: number) => props.filter((p) => p.damage !== undefined).map((p) => [p.y * W + p.x, p.kind] as const);

describe("disasters in the street: the registry", () => {
  it("draws every disaster cue, listed with the faults' (the art kit's list)", () => {
    for (const cue of [...SINKHOLE_CUES, ...FLOOD_CUES]) expect(DRAWN_CUES).toContain(cue);
    expect([...FLOOD_MARKS].sort()).toEqual([...FLOOD_CUES].sort());
    expect(cueProp("sinkhole_works", "open")).toBe("cue_sinkhole_works");
  });

  it("reads only the view's damage, people away and scar, and only neighbourhoods with one", () => {
    const base = { population: 4000, population_pm: 1000, exposure: { flood_pm: 0, wildfire_pm: 0, storm_pm: 0 }, sheltering: 0 };
    const views = [
      { ...base, id: 1, damage: null, displaced_away: 0 },
      { ...base, id: 2, damage: { hazard: "flood", months_ago: 1, damaged_pm: 60 }, displaced_away: 200 },
      { ...base, id: 3, damage: { hazard: "subsidence", months_ago: 0, damaged_pm: 40 }, displaced_away: 100, scar: { kind: "sinkhole", spot: { kind: "road", slot: 5, slots: 6 }, cue: "sinkhole_open", boarded: false } },
      { ...base, id: 4, damage: { hazard: "flood", months_ago: 9, damaged_pm: 0 }, displaced_away: 0 },
    ];
    expect(dressDisasters(views)).toEqual([
      { hood: 2, damage: { hazard: "flood", pm: 60 }, away: 200, population: 4000, scar: null },
      { hood: 3, damage: { hazard: "subsidence", pm: 40 }, away: 100, population: 4000, scar: { spot: { kind: "road", slot: 5, slots: 6 }, cue: "sinkhole_open", boarded: false } },
    ]);
    expect(dressDisasters(undefined)).toEqual([]);
  });
});

describe.each(SEEDS.slice(0, 3))("disasters in the street: seed %s", (seed) => {
  for (const f of towns(seed)) {
    it(`${f.input.municipality} (${f.source}): the hole keeps its road spot through its story, clear of every fault; a flood's marks fall with the damage`, () => {
      const { plan } = layoutTownV2(f.input, f.geo, seedOf(f));
      const base: TownState = { home: f.input.home, location: f.input.location };
      const plain = dressTown(plan, base);
      const W = plan.width;
      let id = 1;
      const every: DressFault[] = plan.districts.flatMap((d) => KINDS.flatMap((k) => Array.from({ length: k.spot.slots }, (_, slot) => fault(id++, d.id, k, slot, "open", k.cue.open))));
      for (const d of plan.districts) {
        const faultCells = new Set(KINDS.flatMap((k) => spotCells(plan, d.index, k.spot.kind, k.spot.slots)));
        // The hole: one fixed cell on the district's road, no fault's, the same cue there through the story.
        const cells = new Set<number>();
        for (const cue of SINKHOLE_CUES) {
          const map = dressTown(plan, { ...base, disasters: [hole(d.id, cue)] });
          const scars = map.props.filter((p) => p.scar !== undefined);
          expect(scars, `${d.name}: ${cue}`).toHaveLength(1);
          const c = (scars[0]?.y ?? -1) * W + (scars[0]?.x ?? -1);
          expect(scars[0]?.kind).toBe(`cue_${cue}`);
          expect(scars[0]?.scar).toBe(d.id);
          expect(scars[0]?.blocks).toBe(false);
          expect(plan.district[c]).toBe(d.index);
          expect(faultCells.has(c), `${d.name}: the hole on a fault's spot`).toBe(false);
          expect([Terrain.Road, Terrain.Dirt, Terrain.Field]).toContain(plan.terrain[c]);
          // The ground and the walking are as planned: a cue never blocks.
          expect(map.terrain).toEqual(dressTown(plan, { ...base, disasters: [{ ...hole(d.id, cue), away: 0 }] }).terrain);
          expect(map.solid).toEqual(plain.solid);
          cells.add(c);
        }
        expect(cells.size, `${d.name}: the hole never moves`).toBe(1);
        // With every fault open at once, the hole still stands, on its own cell.
        const busy = dressTown(plan, { ...base, faults: every, disasters: [hole(d.id, "sinkhole_open")] });
        const busyCells = busy.props.filter((p) => p.fault !== undefined || p.scar !== undefined).map((p) => p.y * W + p.x);
        expect(new Set(busyCells).size).toBe(busyCells.length);
        expect(busyCells).toContain([...cells][0]);
        // A condemned street: the homes about the hole stand boarded; open, none for it.
        const condemned = dressTown(plan, { ...base, disasters: [{ ...hole(d.id, "sinkhole_open", true), away: 0 }] });
        const open = dressTown(plan, { ...base, disasters: [{ ...hole(d.id, "sinkhole_open"), away: 0 }] });
        const boardedIn = (m: typeof plain) => m.buildings.filter((b, i) => b.district === d.index && b.state === "boarded" && plain.buildings[i]?.state !== "boarded").length;
        expect(boardedIn(open)).toBe(0);
        if (plain.buildings.some((b) => b.district === d.index && b.place === null && !b.landmark && b.state === "built" && !b.home)) expect(boardedIn(condemned)).toBeGreaterThan(0);
        // A sinkhole has no doorstep marks: the hole is its mark.
        expect(marksOf(open.props, W)).toEqual([]);

        // A flood: marks on homes' doorsteps, more for more damage, the same doorsteps first, none once repaired.
        const heavy = dressTown(plan, { ...base, faults: every, disasters: [flood(d.id, 300)] });
        const light = dressTown(plan, { ...base, faults: every, disasters: [flood(d.id, 40)] });
        const none = dressTown(plan, { ...base, faults: every, disasters: [flood(d.id, 0)] });
        const h = marksOf(heavy.props, W);
        const l = marksOf(light.props, W);
        const fronts = new Set(plan.plots.filter((p) => p.district === d.index).map((p) => p.front));
        if (fronts.size === 0) continue;
        expect(l.length, `${d.name}: a light flood shows`).toBeGreaterThan(0);
        expect(h.length).toBeGreaterThanOrEqual(l.length);
        expect(h.slice(0, l.length)).toEqual(l);
        expect(marksOf(none.props, W)).toEqual([]);
        expect(none.props).toEqual(dressTown(plan, { ...base, faults: every }).props);
        const taken = new Set(heavy.props.filter((p) => p.fault !== undefined).map((p) => p.y * W + p.x));
        for (const [c, kind] of h) {
          expect(fronts.has(c), `${d.name}: a mark off a doorstep`).toBe(true);
          expect(taken.has(c), `${d.name}: a mark on a fault`).toBe(false);
          expect(FLOOD_CUES.map((x) => `cue_${x}`)).toContain(kind);
        }
        expect(new Set(h.map((x) => x[0])).size).toBe(h.length);
        // Deterministic.
        expect(dressHash(dressTown(plan, { ...base, faults: every, disasters: [flood(d.id, 300)] }))).toBe(dressHash(heavy));
        // People away: homes boarded, more for more away, none once they are back.
        const away = (n: number) => dressTown(plan, { ...base, disasters: [flood(d.id, 0, n)] }).buildings.filter((b, i) => b.state === "boarded" && plain.buildings[i]?.state !== "boarded");
        const few = away(200);
        const many = away(2000);
        expect(away(0)).toEqual([]);
        expect(many.length).toBeGreaterThanOrEqual(few.length);
        for (const b of many) expect(b.district).toBe(d.index);
        for (const b of few) expect(many.map((x) => x.index)).toContain(b.index);
      }
      // Every district's disaster at once: still a valid town (T2).
      const all = dressTown(plan, { ...base, faults: every, disasters: plan.districts.map((d, i) => (i % 2 ? flood(d.id, 300, 500) : hole(d.id, "sinkhole_works"))) });
      expect(checkTownV2(all, plan, f.input)).toEqual([]);
      // A map with no disaster hashes as before.
      expect(dressHash(dressTown(plan, { ...base, disasters: [] }))).toBe(dressHash(plain));
    });
  }
});
