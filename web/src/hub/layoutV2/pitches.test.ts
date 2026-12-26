/// <reference types="node" />
// Pitches in the street (the team, STAGED_ARCS §8 item 10; owner 2026-12-09:
// the story's pitch, touchline and match were nowhere to be seen), over the
// real towns dumped from the engine (../fixtures/towns-v2.json): where the
// engine says a club plays (a park), a pitch lies on open grass beside its
// place, never on a plot, a roof's rows, a doorstep, water, a lamp or a green
// spot the faults and the laws' planters take (within reach of the place
// where the plan has room there, else the nearest open ground); its goals
// stand on its goal lines; it is walked on; the town stays valid; and it
// stands in the same place whatever else the town shows, moving only off a
// mark that stands on it now.
import { townSeed, Terrain } from "../townLayout";
import { checkTownV2 } from "./check";
import { PITCH_REACH, PITCH_SIZES, pitchCandidates, pitchCells, placePitches, spotCells } from "./dressing";
import { GEO_FIXTURES, type GeoFixture } from "./fixtures";
import { dressTown, layoutTownV2, type TownState } from "./index";
import { WaterKind } from "./work";

vi.setConfig({ testTimeout: 120_000 });

const SEEDS = [...new Set(GEO_FIXTURES.map((f) => f.seed))].slice(0, 8);
const seedOf = (f: GeoFixture) => townSeed(f.seed, f.input.municipality);

let parks = 0;
let pitched = 0;
let far = 0;

describe.each(SEEDS)("pitches: seed %s", (seed) => {
  for (const f of GEO_FIXTURES.filter((x) => x.seed === seed)) {
    it(`${f.input.municipality} (${f.source}): a pitch beside each park a club plays at, on open grass, its goals on its lines`, () => {
      const { plan } = layoutTownV2(f.input, f.geo, seedOf(f));
      const W = plan.width;
      const base: TownState = { home: f.input.home, location: f.input.location };
      const plain = dressTown(plan, base);
      for (const p of f.input.places.filter((x) => x.kind === "park")) {
        parks++;
        const map = dressTown(plan, { ...base, pitches: [p.id] });
        const pitch = map.pitches?.[0];
        if (!pitch) {
          // No room within reach: no candidate at all, never one passed over.
          expect(pitchCandidates(plan, p.id)).toEqual([]);
          continue;
        }
        pitched++;
        expect(pitch.place).toBe(p.id);
        expect(PITCH_SIZES.some(([w, h]) => w === pitch.w && h === pitch.h)).toBe(true);
        const plot = plan.plots.find((q) => q.place === p.id);
        expect(plot).toBeDefined();
        if (!plot) continue;
        const gap = Math.max(0, plot.x - (pitch.x + pitch.w), pitch.x - (plot.x + plot.w)) + Math.max(0, plot.y - (pitch.y + pitch.h), pitch.y - (plot.y + plot.h));
        // Within reach where the plan has room there (a park in a crowded centre: the nearest open ground).
        if (gap > PITCH_REACH) far++;
        const cells = pitchCells(pitch, W);
        const greens = new Set(plan.districts.flatMap((d) => [...spotCells(plan, d.index, "green", 3), ...spotCells(plan, d.index, "green", 7)]));
        for (const c of cells) {
          const x = c % W;
          const y = Math.floor(c / W);
          expect([Terrain.Park, Terrain.Grass, Terrain.Field]).toContain(plan.terrain[c]);
          const wk = plan.water[c] as number;
          expect(wk === WaterKind.River || wk === WaterKind.Sea || wk === WaterKind.Lake || wk === WaterKind.Creek).toBe(false);
          expect(plan.plots.some((q) => x >= q.x && x < q.x + q.w && y >= q.y - 3 && y < q.y + q.h + q.setback), `(${x}, ${y}) on a plot or under its roof`).toBe(false);
          expect(plan.plots.some((q) => q.front === c)).toBe(false);
          expect(greens.has(c), `(${x}, ${y}) on a green spot`).toBe(false);
          // Grass, walked on; nothing of the plan's left standing on it but its goals.
          expect(map.terrain[c]).toBe(Terrain.Grass);
          expect(map.solid[c]).toBe(0);
          expect(map.props.some((q) => q.y * W + q.x === c && q.kind !== "pitch_goal")).toBe(false);
        }
        expect(plan.props.some((q) => q.kind === "lamp" && cells.includes(q.y * W + q.x))).toBe(false);
        const goals = map.props.filter((q) => q.kind === "pitch_goal");
        const mid = pitch.y + (pitch.h >> 1);
        expect(goals.map((g) => [g.x, g.y, g.variant, g.blocks])).toEqual([
          [pitch.x, mid, 0, false],
          [pitch.x + pitch.w - 1, mid, 1, false],
        ]);
        // Only the pitch changed: the rest of the town as without it, but for a car or a bench of the dressing that stood half on it.
        for (let c = 0; c < W * plan.height; c++) {
          if (cells.includes(c) || map.solid[c] === plain.solid[c]) continue;
          expect([plain.dressed?.[c], map.solid[c]], `(${c % W}, ${Math.floor(c / W)})`).toEqual([1, 0]);
        }
        expect(checkTownV2(map, plan, f.input)).toEqual([]);
        // The same place every time; a mark standing on it now moves it to the next candidate clear of it.
        expect(dressTown(plan, { ...base, pitches: [p.id] }).pitches).toEqual(map.pitches);
        const next = pitchCandidates(plan, p.id).find((r) => !pitchCells(r, W).includes(cells[0] as number)) ?? null;
        const off = placePitches(plan, [p.id], new Set([cells[0] as number])).pitches[0] ?? null;
        expect(off).toEqual(next);
      }
    });
  }
});

afterAll(() => {
  // Every park has a pitch; most within reach of it.
  expect(parks).toBeGreaterThan(0);
  expect(pitched).toBe(parks);
  expect(far / parks).toBeLessThan(0.6);
});
