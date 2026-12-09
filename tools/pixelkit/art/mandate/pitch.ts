// A football pitch (STAGED_ARCS §8 item 10, the team; owner 2026-12-09: "the
// story talks about a pitch, a touchline and a match, but the player can't see
// one"). The engine says where a town's club plays (`TownPlaceStateView.pitch`:
// its ground, else the park whose pitch it rents); the dress pass lays a
// rectangle of open grass beside that place (web/src/hub/layoutV2/dressing.ts
// `placePitches`, long side east–west) and the street draws it with this:
//
//   - the ground: the cells as drawn, mown in stripes (each grass and foliage
//     colour one step lighter on alternate bands), and chalk markings over
//     them: the touchlines and goal lines, the halfway line, the centre
//     circle and spot, each end's penalty area, goal area and spot. Returned
//     as the works kit's tints and decals (./worksCompose), so the street
//     paints it the way it paints a works site's ground: one image, under
//     everything that stands;
//   - the goals: a prop each (`pitch_goal`, variant 0 at the west end, 1 at
//     the east), on the goal line of the pitch's middle row: white posts and
//     crossbar in front, the net behind them off the pitch. Text grids with
//     the automatic outline, like every prop (D2).
//
// Pure: the same rectangle gives the same pixels.
import type { Palette } from "../../src/core/palette";
import { blank } from "../../src/core/image";
import type { PropDef3 } from "./props3";
import type { WorksDecal, WorksTint } from "./worksCompose";

/** Bump when a drawing or rule here changes what a pitch looks like. */
export const PITCH_RULES_VERSION = 1;

/** Tile size, px. */
const T = 16;
/** Markings stand this far inside the rectangle's edge, px (the goals' nets stand behind the goal lines). */
export const PITCH_INSET = 3;

/** A pitch's rectangle in cells (long side east–west, an odd number of rows so the goals stand on its middle row). */
export interface PitchRect {
  x: number;
  y: number;
  w: number;
  h: number;
}

/** A pitch's ground as the works kit's ground: stripes as tints, the chalk as one decal (map px). */
export interface ComposedPitch {
  tints: WorksTint[];
  decals: WorksDecal[];
}

/** Palette index → the next lighter step of its ramp, for the grass and foliage ramps (identity elsewhere). */
function mownTable(p: Palette): Uint8Array {
  const t = new Uint8Array(256);
  for (let i = 0; i < 256; i++) t[i] = i < p.colors.length ? i : 0;
  for (const r of p.ramps) {
    if (r.name !== "grass" && r.name !== "foliage") continue;
    r.steps.forEach((s, k) => {
      const lighter = r.steps[k + 1];
      if (lighter !== undefined) t[s] = lighter;
    });
  }
  return t;
}

/** The chalk: the lighter step of the palette's chalk ramp. */
function chalkIndex(p: Palette): number {
  const steps = p.ramps.find((r) => r.name === "chalk")?.steps ?? [];
  return (steps[steps.length - 1] ?? 1) as number;
}

/** The ground of a pitch on `rect`: mown stripes and its markings. */
export function composePitch(rect: PitchRect, p: Palette): ComposedPitch {
  const X0 = rect.x * T;
  const Y0 = rect.y * T;
  const W = rect.w * T;
  const H = rect.h * T;
  const m = PITCH_INSET;
  // Stripes: bands 8 px wide across the playing area, every other one mown lighter.
  const mask = new Uint8Array(W * H);
  for (let y = m; y < H - m; y++) for (let x = m; x < W - m; x++) if (Math.floor((x - m) / 8) % 2 === 1) mask[y * W + x] = 1;
  const tints: WorksTint[] = [{ x: X0, y: Y0, w: W, h: H, mask, table: mownTable(p) }];

  const chalk = chalkIndex(p);
  const img = blank(W, H);
  const put = (x: number, y: number) => {
    if (x >= 0 && y >= 0 && x < W && y < H) img.px[y * W + x] = chalk;
  };
  const hline = (x0: number, x1: number, y: number) => {
    for (let x = x0; x <= x1; x++) put(x, y);
  };
  const vline = (x: number, y0: number, y1: number) => {
    for (let y = y0; y <= y1; y++) put(x, y);
  };
  const L = m;
  const R = W - 1 - m;
  const Tp = m;
  const B = H - 1 - m;
  // Touchlines and goal lines.
  hline(L, R, Tp);
  hline(L, R, B);
  vline(L, Tp, B);
  vline(R, Tp, B);
  // The halfway line, the centre circle (a midpoint circle) and the centre spot.
  const cx = Math.floor(W / 2);
  const cy = Math.floor(H / 2);
  vline(cx, Tp, B);
  const r = Math.max(4, Math.min(10, Math.round((B - Tp) * 0.2)));
  let x = r;
  let y = 0;
  let err = 1 - r;
  while (x >= y) {
    for (const [dx, dy] of [[x, y], [y, x], [-y, x], [-x, y], [-x, -y], [-y, -x], [y, -x], [x, -y]] as const) put(cx + dx, cy + dy);
    y++;
    if (err < 0) err += 2 * y + 1;
    else {
      x--;
      err += 2 * (y - x) + 1;
    }
  }
  put(cx - 1, cy);
  put(cx + 1, cy);
  // Each end: the penalty area, the goal area and the penalty spot.
  const len = R - L;
  const tall = B - Tp;
  const pd = Math.max(8, Math.round(len * 0.15));
  const ph = Math.max(10, Math.round(tall * 0.6));
  const gd = Math.max(3, Math.round(pd * 0.35));
  const gh = Math.max(6, Math.round(tall * 0.3));
  for (const end of [-1, 1] as const) {
    const gx = end < 0 ? L : R;
    const box = (depth: number, half: number) => {
      const x1 = gx - end * depth;
      hline(Math.min(gx, x1), Math.max(gx, x1), cy - half);
      hline(Math.min(gx, x1), Math.max(gx, x1), cy + half);
      vline(x1, cy - half, cy + half);
    };
    box(pd, Math.floor(ph / 2));
    box(gd, Math.floor(gh / 2));
    put(gx - end * Math.round(pd * 0.7), cy);
  }
  return { tints, decals: [{ x: X0, y: Y0, img }] };
}

/** Grid columns left of the cell (the west goal's net stands behind its goal line, on the cell before). */
const LEFT = 4;
/** Grid rows above the cell (the posts stand up from the pitch's middle row). */
const UP = 10;

/**
 * A goal on the goal line of its cell (the pitch's middle row), seen from the
 * south: the front frame (two posts and the crossbar, which overlap on screen
 * along the goal line) in white chalk, and the net, a pale mesh, sloping back
 * behind it to the ground. `east`: the east end's goal, the west's mirrored.
 */
function goal(east: boolean): PropDef3 {
  const w = LEFT + T + LEFT;
  const h = UP + T;
  const c: string[] = new Array<string>(w * h).fill(".");
  // Cell px (0..15 across the cell, 0..15 down it; negative above or left of it) to grid; mirrored for the east goal.
  const set = (px: number, py: number, ch: string) => {
    const gx = east ? LEFT + (T - 1 - px) : LEFT + px;
    const gy = UP + py;
    if (gx >= 0 && gy >= 0 && gx < w && gy < h) c[gy * w + gx] = ch;
  };
  // The goal line (the markings' inset), the posts' feet, the net's depth back and the posts' height.
  const fx = PITCH_INSET;
  const north = 2;
  const south = 13;
  const depth = 5;
  const tall = 7;
  // The net: the silhouette from the crossbar back to the ground behind the line, a mesh of two pale greys.
  for (let py = north - tall; py <= south; py++) {
    // How far back the net reaches on this row: sloping from the crossbar's top to the ground at full depth.
    const back = py < north ? Math.round(((py - (north - tall)) * depth) / tall) : depth;
    for (let k = 1; k <= back; k++) set(fx - k, py, (fx - k + py) % 2 === 0 ? "C" : "t");
  }
  // The net's back frame on the ground, a darker line.
  for (let py = north; py <= south; py++) set(fx - depth, py, "S");
  // The front frame: posts and crossbar along the goal line, chalk white with a shade at the feet.
  for (let py = north - tall; py <= south; py++) set(fx, py, "c");
  set(fx, north, "C");
  set(fx, south, "C");
  const rows: string[] = [];
  for (let y = 0; y < h; y++) rows.push(c.slice(y * w, (y + 1) * w).join(""));
  return { grid: rows.join("\n"), base: UP + T - 1, left: LEFT };
}

/** The pitch's props (./props: every prop gets the outline): `pitch_goal` 0 west, 1 east. */
export function pitchProps(): Record<string, PropDef3[]> {
  return { pitch_goal: [goal(false), goal(true)] };
}
