/// <reference types="node" />
// The town's dressing (pixel art round 10: parked cars, shelters, café tables,
// washing, sheep, beach huts…), over the real towns dumped from the engine
// (../fixtures/towns-v2.json): it is the same every time; it never stands on
// a plot, under a roof, on a doorstep, at a street's end or on a spot a fault
// or a law's mark may take; what the town's state shows takes its ground
// first; and nothing solid in it ever closes a way. With it, what the same
// round changed in the plan: squares that differ, streets that join and
// streets that keep one level.
import { townSeed, Terrain, type TownMap } from "../townLayout";
import { spotCells } from "./dressing";
import { GEO_FIXTURES, type GeoFixture } from "./fixtures";
import { dressTown, layoutTownV2, type TownState } from "./index";
import { groundSolid, opensAround, placeScatter, scatterOf } from "./scatter";
import type { TownPlan } from "./plan";

vi.setConfig({ testTimeout: 120_000 });

const seedOf = (f: GeoFixture) => townSeed(f.seed, f.input.municipality);
const TOWNS = GEO_FIXTURES.map((f) => ({ f, ...layoutTownV2(f.input, f.geo, seedOf(f)) }));

/** The cells reached from a street by steps along the rows and columns. */
function reach(map: TownMap, solid: Uint8Array, start: number): Uint8Array {
  const { width: W, height: H } = map;
  const seen = new Uint8Array(W * H);
  if (solid[start]) return seen;
  const q = [start];
  seen[start] = 1;
  for (let i = 0; i < q.length; i++) {
    const c = q[i] as number;
    const x = c % W;
    for (const n of [x > 0 ? c - 1 : -1, x < W - 1 ? c + 1 : -1, c - W, c + W]) {
      if (n < 0 || n >= W * H || seen[n] || solid[n]) continue;
      seen[n] = 1;
      q.push(n);
    }
  }
  return seen;
}

describe("the town's dressing", () => {
  it("is a pure function of the plan", () => {
    for (const { f, plan } of TOWNS.slice(0, 6)) {
      const again = layoutTownV2(f.input, f.geo, seedOf(f)).plan;
      expect(again).not.toBe(plan);
      expect(scatterOf(again)).toEqual(scatterOf(plan));
    }
  });

  it("keeps off plots, roofs, doorsteps, street ends, stairs and the spots faults and laws use", () => {
    for (const { f, plan } of TOWNS) {
      const W = plan.width;
      const never = new Set<number>();
      const mark = (x: number, y: number, w: number, h: number) => {
        for (let yy = y; yy < y + h; yy++) for (let xx = x; xx < x + w; xx++) if (xx >= 0 && xx < W) never.add(yy * W + xx);
      };
      for (const p of plan.plots) {
        mark(p.x, p.y - 3, p.w, p.h + p.setback + 3);
        never.add(p.front);
      }
      for (const e of plan.streetEnds) mark(e.x, e.y, e.w, e.h);
      for (const k of plan.connectors) mark(k.x, k.y, k.w, k.h);
      for (const p of plan.props) never.add(p.y * W + p.x);
      for (const d of plan.districts) for (const [kind, n] of [["pavement", 6], ["kerb", 4], ["road", 5], ["stop", 3], ["green", 3], ["green", 7]] as const) for (const c of spotCells(plan, d.index, kind, n)) never.add(c);
      const own = new Set<number>();
      for (const s of scatterOf(plan)) {
        for (const c of s.cells) {
          expect(never.has(c), `${f.input.municipality}: ${s.prop.kind} at (${c % W}, ${Math.floor(c / W)})`).toBe(false);
          expect(own.has(c), `${f.input.municipality}: two things at (${c % W}, ${Math.floor(c / W)})`).toBe(false);
          own.add(c);
        }
      }
    }
  });

  it("stands where its kind belongs", () => {
    const ground: Partial<Record<string, readonly number[]>> = {
      car: [Terrain.Road],
      car_end: [Terrain.Road],
      shelter: [Terrain.Pavement],
      post_box: [Terrain.Pavement],
      swings: [Terrain.Park],
      slide: [Terrain.Park],
      hay: [Terrain.Field],
      scarecrow: [Terrain.Field],
      sheep: [Terrain.Grass],
      cow: [Terrain.Grass],
      washing: [Terrain.Grass],
      beach_hut: [Terrain.Sand],
      parasol: [Terrain.Sand],
      buoy: [Terrain.Water],
      ducks: [Terrain.Water],
    };
    const met = new Set<string>();
    for (const { plan } of TOWNS) {
      for (const s of scatterOf(plan)) {
        met.add(s.prop.kind);
        const ok = ground[s.prop.kind];
        if (ok) for (const c of s.cells) expect(ok, s.prop.kind).toContain(plan.terrain[c]);
      }
    }
    for (const kind of Object.keys(ground)) expect(met, `no town has a ${kind}`).toContain(kind);
  });

  it("never closes a way: every open cell reached without it is reached with it, whatever stands on the plots", () => {
    for (const { f, plan, map } of TOWNS) {
      const start = plan.districts[0]?.street as number;
      const st: TownState = { home: f.input.home, location: f.input.location };
      const grown = dressTown(plan, { ...st, housingPm: 1500, pipelinePm: 60 });
      for (const m of [map, grown]) {
        const dressed = m.dressed as Uint8Array;
        expect(dressed.some((v) => v === 1)).toBe(true);
        const bare = m.solid.map((s, c) => (dressed[c] ? 0 : s));
        const before = reach(m, bare, start);
        const after = reach(m, m.solid, start);
        let lost = 0;
        for (let c = 0; c < m.solid.length; c++) if (before[c] && !after[c] && !dressed[c]) lost++;
        expect(lost, f.input.municipality).toBe(0);
      }
    }
  });

  it("gives way to what the town's state shows, and nothing else of it moves or is added", () => {
    const { plan } = TOWNS[0] as (typeof TOWNS)[number];
    const some = scatterOf(plan).filter((_, i) => i % 40 === 0);
    const used = new Set(some.flatMap((s) => s.cells));
    const free = placeScatter(plan, groundSolid(plan, plan.terrain), () => false).props;
    const kept = placeScatter(plan, groundSolid(plan, plan.terrain), (c) => used.has(c)).props;
    expect(free).toEqual(scatterOf(plan).map((s) => s.prop));
    const gone = new Set(some.map((s) => s.prop));
    expect(kept).toEqual(free.filter((p) => !gone.has(p)));
  });

  it("is on the dressed map, and the same for the same state", () => {
    const { f, plan } = TOWNS[1] as (typeof TOWNS)[number];
    const st: TownState = { home: f.input.home, location: f.input.location };
    const a = dressTown(plan, st);
    expect(dressTown(plan, st).props).toEqual(a.props);
    expect(a.props.some((p) => p.kind === "car" || p.kind === "car_end")).toBe(true);
    for (const p of a.props) if (p.kind === "car") expect(a.solid[p.y * plan.width + p.x]).toBe(1);
  });

  it("knows an opening from a corner", () => {
    // A corridor one cell wide in a 5 × 5 block: something solid in it cuts it; beside a wall in the open it does not.
    const W = 5;
    const open = new Uint8Array(25);
    expect(opensAround(open, [12], W, 5)).toBe(true);
    const lane = new Uint8Array(25).fill(1);
    for (let y = 0; y < 5; y++) lane[y * W + 2] = 0;
    expect(opensAround(lane, [12], W, 5)).toBe(false);
    const wall = new Uint8Array(25);
    for (let x = 0; x < 5; x++) wall[W + x] = 1;
    expect(opensAround(wall, [12], W, 5)).toBe(true);
  });
});

describe("the plan's round 10 changes", () => {
  const heart = ["fountain", "statue", "square_tree", "square_clock"];

  it("the squares differ from town to town, and most have a middle to walk round", () => {
    const met = new Set<string>();
    let squares = 0;
    for (const { plan } of TOWNS) {
      if (!plan.square) continue;
      const own = plan.props.filter((p) => heart.includes(p.kind));
      expect(own.length).toBeLessThanOrEqual(1);
      if (!own[0]) continue;
      squares++;
      met.add(own[0].kind);
    }
    expect(met.size).toBeGreaterThanOrEqual(3);
    expect(squares).toBeGreaterThan(TOWNS.length / 2);
  });

  /** Breaks of kerb two or three cells wide with road on both sides, by the plan's own ground. */
  const breaks = (plan: TownPlan): number => {
    const { width: W, height: H } = plan;
    let n = 0;
    const gap = (c: number, across: number) => plan.terrain[c] === Terrain.Pavement && plan.terrain[c - across] === Terrain.Road && plan.terrain[c + across] === Terrain.Road;
    for (let y = 1; y < H - 1; y++) {
      for (let x = 1; x < W - 1; x++) {
        const c = y * W + x;
        for (const [along, across] of [[1, W], [W, 1]] as const) if (gap(c, across) && !gap(c - along, across) && gap(c + along, across) && !gap(c + 3 * along, across)) n++;
      }
    }
    return n;
  };
  /** Patches of road on one level too small to be a slope (they border another level of street). */
  const patches = (plan: TownPlan): number => {
    const { width: W, height: H } = plan;
    const street = (c: number) => plan.terrain[c] === Terrain.Road || plan.terrain[c] === Terrain.Pavement;
    const seen = new Uint8Array(W * H);
    let n = 0;
    for (let s = 0; s < W * H; s++) {
      if (seen[s] || !street(s)) continue;
      const q = [s];
      seen[s] = 1;
      let edge = false;
      let road = false;
      for (let i = 0; i < q.length; i++) {
        const c = q[i] as number;
        const x = c % W;
        if (plan.terrain[c] === Terrain.Road) road = true;
        for (const m of [x > 0 ? c - 1 : -1, x < W - 1 ? c + 1 : -1, c - W, c + W]) {
          if (m < 0 || m >= W * H || !street(m)) continue;
          if (plan.elevation[m] !== plan.elevation[s]) edge = true;
          else if (!seen[m]) {
            seen[m] = 1;
            q.push(m);
          }
        }
      }
      if (edge && road && q.length < 60) n++;
    }
    return n;
  };

  // Before the round: 110 breaks and 1,090 patches in 115 towns; after it 3 and 39. A town may keep an odd one (a break
  // where a lane was laid later, a patch between two bridges), never the rule.
  it("a street that meets another runs through its kerb", () => {
    expect(TOWNS.reduce((n, t) => n + breaks(t.plan), 0)).toBeLessThanOrEqual(2);
  });
  it("a stretch of street keeps one level", () => {
    // Under one patch a town (it was nine or ten).
    expect(TOWNS.reduce((n, t) => n + patches(t.plan), 0)).toBeLessThan(TOWNS.length);
  });
});
