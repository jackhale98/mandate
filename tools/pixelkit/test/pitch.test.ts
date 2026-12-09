// A pitch (./art/mandate/pitch): its ground is deterministic and stays on its
// rectangle; the stripes only lighten grass and foliage; the chalk outlines
// the playing area, halves it and marks both ends alike; the goals stand on
// the goal lines, the east one the west one mirrored.
import assert from "node:assert/strict";
import { describe, it } from "node:test";
import { hash32 } from "../src/core/hash";
import { buildPack } from "../art/mandate/pack";
import { composePitch, PITCH_INSET } from "../art/mandate/pitch";

const pack = buildPack();
const pal = pack.palette;
const ramp = (name: string) => pal.ramps.find((r) => r.name === name)?.steps ?? [];

describe("a pitch", () => {
  for (const [w, h] of [
    [9, 5],
    [7, 3],
    [5, 3],
  ] as const) {
    it(`${w}×${h}: the same pixels twice, on its rectangle, chalk on the lines, symmetric ends`, () => {
      const rect = { x: 3, y: 4, w, h };
      const a = composePitch(rect, pal);
      const b = composePitch(rect, pal);
      assert.equal(hash32(...(a.decals[0]?.img.px ?? [])), hash32(...(b.decals[0]?.img.px ?? [])));
      assert.equal(a.tints.length, 1);
      assert.equal(a.decals.length, 1);
      const t = a.tints[0];
      const d = a.decals[0];
      assert.ok(t && d);
      for (const r of [t, { x: d.x, y: d.y, w: d.img.w, h: d.img.h }]) assert.deepEqual([r.x, r.y, r.w, r.h], [rect.x * 16, rect.y * 16, w * 16, h * 16]);
      // Stripes: only grass and foliage colours change, each to a lighter step of its own ramp.
      const greens = new Set([...ramp("grass"), ...ramp("foliage")]);
      for (let i = 1; i < pal.colors.length; i++) {
        const to = t.table[i] as number;
        if (!greens.has(i)) assert.equal(to, i, `colour ${i} changed`);
        else if (to !== i) assert.ok(["grass", "foliage"].some((n) => ramp(n).includes(i) && ramp(n).indexOf(to) === ramp(n).indexOf(i) + 1), `colour ${i} to ${to}`);
      }
      // The chalk: the touchlines' corners and the halfway line, nothing in the margin.
      const chalk = ramp("chalk").at(-1);
      const at = (x: number, y: number) => d.img.px[y * d.img.w + x];
      const m = PITCH_INSET;
      assert.equal(at(m, m), chalk);
      assert.equal(at(d.img.w - 1 - m, d.img.h - 1 - m), chalk);
      assert.equal(at(Math.floor(d.img.w / 2), Math.floor(d.img.h / 2) - 2 - m), chalk);
      for (let x = 0; x < d.img.w; x++) for (const y of [0, d.img.h - 1]) assert.equal(at(x, y), 0);
      // Both ends marked alike (the penalty and goal areas mirror each other across the halfway line).
      const W = d.img.w;
      let same = 0;
      let lines = 0;
      for (let y = 0; y < d.img.h; y++)
        for (let x = 0; x < Math.floor(W / 2) - 12; x++) {
          if (at(x, y)) lines++;
          if (at(x, y) && at(W - 1 - x, y)) same++;
        }
      assert.equal(same, lines);
    });
  }
  it("has two goals, the east one the west one mirrored, standing on the cell's middle", () => {
    const [west, east] = pack.props.pitch_goal ?? [];
    assert.ok(west && east);
    assert.equal(west.albedo.w, east.albedo.w);
    const W = west.albedo.w;
    for (let y = 0; y < west.albedo.h; y++) for (let x = 0; x < W; x++) assert.equal(west.albedo.px[y * W + x], east.albedo.px[y * W + (W - 1 - x)]);
    // The goal line (the markings' inset) carries the white frame on the cell's middle row.
    const row = west.ay + 8;
    assert.equal(pal.rampOf[west.albedo.px[row * W + west.ax + PITCH_INSET] as number], pal.ramps.findIndex((r) => r.name === "chalk"));
  });
});
