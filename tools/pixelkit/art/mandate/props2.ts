// Round 4 props for town layout v2 (DEC-090): a mine's headframe (winding
// tower), spoil heaps in three sizes, reed clumps, stepping stones for a
// creek, and open-air market stalls (four awnings over different goods, and
// a closed stall). The headframe and the heaps are laid out by shape rules
// into the same text grids as round 1's hand-drawn props, so they get the
// automatic outline, the shadow and the lints like any other prop.
//
// Extra legend (on top of props.ts):
//   u U cloth green base, shade      h H cloth red base, shade      j J cloth navy base, shade
//   l L mustard base, shade          f F field base, light          e E earth base, light
//   p P Q q paving base, shade, deep, light                           d z Z asphalt light, base, shade
//   R T brick base, shade            O ink
import { hash32 } from "../../src/core/hash";

export const PROP2_LEGEND_RAMPS: Readonly<Record<string, readonly [string, number]>> = {
  u: ["cloth_green", 0],
  U: ["cloth_green", -1],
  h: ["cloth_red", 0],
  H: ["cloth_red", -1],
  j: ["cloth_navy", 0],
  J: ["cloth_navy", -1],
  l: ["cloth_mustard", 0],
  L: ["cloth_mustard", -1],
  f: ["field", 0],
  F: ["field", 1],
  e: ["earth", 0],
  E: ["earth", 1],
  p: ["paving", 0],
  P: ["paving", -1],
  Q: ["paving", -2],
  q: ["paving", 1],
  d: ["asphalt", 1],
  z: ["asphalt", 0],
  Z: ["asphalt", -1],
  R: ["brick", 0],
  T: ["brick", -1],
  O: ["ink", 0],
};

/** A prop definition as props.ts reads it. */
export interface PropDef2 {
  grid: string;
  base: number;
  shadow?: { box: readonly [number, number, number, number]; height: number };
  left?: number;
}

/** A character canvas for shape rules: '.' is empty. */
class Chars {
  readonly w: number;
  readonly h: number;
  private readonly c: string[];
  constructor(w: number, h: number) {
    this.w = w;
    this.h = h;
    this.c = new Array<string>(w * h).fill(".");
  }
  set(x: number, y: number, ch: string) {
    if (x >= 0 && y >= 0 && x < this.w && y < this.h) this.c[y * this.w + x] = ch;
  }
  get(x: number, y: number): string {
    return x >= 0 && y >= 0 && x < this.w && y < this.h ? (this.c[y * this.w + x] as string) : ".";
  }
  rect(x: number, y: number, w: number, h: number, ch: string) {
    for (let yy = y; yy < y + h; yy++) for (let xx = x; xx < x + w; xx++) this.set(xx, yy, ch);
  }
  /** A 1 px line (Bresenham). */
  line(x0: number, y0: number, x1: number, y1: number, ch: string) {
    const dx = Math.abs(x1 - x0);
    const dy = -Math.abs(y1 - y0);
    const sx = x0 < x1 ? 1 : -1;
    const sy = y0 < y1 ? 1 : -1;
    let err = dx + dy;
    let x = x0;
    let y = y0;
    for (;;) {
      this.set(x, y, ch);
      if (x === x1 && y === y1) break;
      const e2 = 2 * err;
      if (e2 >= dy) {
        err += dy;
        x += sx;
      }
      if (e2 <= dx) {
        err += dx;
        y += sy;
      }
    }
  }
  text(): string {
    const rows: string[] = [];
    for (let y = 0; y < this.h; y++) rows.push(this.c.slice(y * this.w, (y + 1) * this.w).join(""));
    return `\n${rows.join("\n")}`;
  }
}

/**
 * The headframe: two winding wheels on a head beam, a tower of red-painted
 * steel on two tapering legs braced in open panels (wide enough that the
 * automatic outline leaves sky between the members), the ropes down to the
 * shaft and its cage, and a stone banksman's house at the foot. 28 × 62,
 * standing on its cell's bottom row.
 */
function headframe(): PropDef2 {
  const W = 28;
  const H = 62;
  const c = new Chars(W, H);
  const baseY = H - 1;
  const footY = baseY - 6;
  const headY = 17;
  // Legs: 2 px, from x 2 and 24 at the foot to x 7 and 19 under the head beam.
  const legX = (y: number, left: boolean) => {
    const t = (footY - y) / (footY - headY);
    return Math.round(left ? 2 + 5 * t : 24 - 5 * t);
  };
  for (let y = headY; y <= footY; y++) {
    c.set(legX(y, true), y, "R");
    c.set(legX(y, true) + 1, y, "T");
    c.set(legX(y, false), y, "R");
    c.set(legX(y, false) + 1, y, "T");
  }
  // Girders, and one diagonal per panel, alternating (a Warren truss): panels stay open.
  const girders = [headY, 27, 37, 47, footY];
  for (const gy of girders) for (let x = legX(gy, true) + 2; x < legX(gy, false); x++) c.set(x, gy, "R");
  for (let k = 0; k < girders.length - 1; k++) {
    const y0 = (girders[k] as number) + 1;
    const y1 = (girders[k + 1] as number) - 1;
    if (k % 2 === 0) c.line(legX(y0, true) + 2, y0, legX(y1, false) - 1, y1, "T");
    else c.line(legX(y0, false) - 1, y0, legX(y1, true) + 2, y1, "T");
  }
  // The head: a beam (a light top) on the legs, and two wheels on bearings above it.
  c.rect(1, headY - 2, 26, 2, "T");
  c.rect(1, headY - 2, 26, 1, "R");
  for (const cx of [7, 20]) {
    const cy = 8;
    const r = 6;
    for (let y = -r; y <= r; y++) {
      for (let x = -r; x <= r; x++) {
        const d = x * x + y * y;
        if (d <= r * r + 2 && d >= (r - 1) * (r - 1) + 1) c.set(cx + x, cy + y, y + x < 0 ? "I" : "i");
      }
    }
    c.line(cx - r + 1, cy, cx + r - 1, cy, "i");
    c.line(cx, cy - r + 1, cx, cy + r - 1, "i");
    c.set(cx, cy, "c");
    c.rect(cx - 1, cy + r, 3, headY - 2 - cy - r, "T");
  }
  // Ropes from the wheels' far sides down into the shaft, and the cage hanging in the tower.
  c.line(1, 8, 11, 44, "O");
  c.line(26, 8, 16, 44, "O");
  c.rect(11, 44, 6, 5, "i");
  c.rect(11, 44, 6, 1, "I");
  c.rect(12, 46, 4, 2, "O");
  // The banksman's house at the foot: stone, a dark roof edge, a door and a dark window (few colours: the tower is the picture).
  c.rect(0, footY + 1, 28, 1, "P");
  c.rect(0, footY + 2, 28, 5, "p");
  c.rect(0, footY + 2, 28, 1, "q");
  for (let x = 2; x < 28; x += 6) c.rect(x, footY + 4, 1, 3, "P");
  c.rect(4, footY + 3, 3, 4, "T");
  c.rect(19, footY + 3, 4, 2, "O");
  c.set(19, footY + 3, "c");
  return { grid: c.text(), base: baseY, shadow: { box: [-4, 8, 20, 15], height: 56 } };
}

/** A spoil heap: a cone of dark shale, lit on its left, gullies down from the ridge, scrub at its foot. */
function spoilHeap(size: 0 | 1 | 2): PropDef2 {
  const R = [15, 22, 30][size] as number;
  const Hh = [13, 20, 28][size] as number;
  const W = 2 * R + 2;
  const H = Hh + 3;
  const c = new Chars(W, H);
  const cx = R;
  const baseY = H - 1;
  const top = (x: number) => {
    const u = Math.abs(x - cx) / R;
    if (u > 1) return null;
    // A flattened cone with a slight wobble on the ridge line.
    const n = (hash32(x, size, 0x5e) % 3) - 1;
    return Math.round(baseY - Hh * (1 - Math.pow(u, 1.35)) + (u > 0.15 ? n * 0.5 : 0));
  };
  for (let x = 0; x < W; x++) {
    const ty = top(x);
    if (ty === null) continue;
    for (let y = ty; y <= baseY; y++) {
      const left = x < cx;
      const depth = y - ty;
      let ch = left ? (depth < 2 ? "d" : "z") : x < cx + R * 0.45 ? "z" : "Z";
      // Gullies: thin dark runnels wandering down from near the ridge, a lit lip on their left.
      for (let g = 0; g < 2 + size * 2; g++) {
        const gx = Math.round(cx - R * 0.75 + (hash32(g, size, 0x91) % Math.max(1, Math.round(R * 1.5)))) + ((y >> 2) & 1);
        const start = (top(gx) ?? baseY) + 2 + (g % 3);
        if (y < start || y >= baseY) continue;
        if (x === gx) ch = left ? "z" : "O";
        else if (x === gx - 1 && left) ch = "d";
      }
      // Lumps of shale: 2 px clusters of the darkest and the lightest.
      const lump = hash32(x >> 1, y, size, 0x1b) % 17;
      if (depth > 1 && lump === 0) ch = "O";
      else if (depth > 1 && lump === 1 && left) ch = "d";
      c.set(x, y, ch);
    }
  }
  // Scrub and grass at the foot, and the bare earth where it meets the ground.
  for (let x = 1; x < W - 1; x++) {
    if (c.get(x, baseY) === ".") continue;
    if (hash32(x, size, 0x3c) % 4 === 0) {
      c.set(x, baseY, "N");
      c.set(x, baseY - 1, "n");
    } else c.set(x, baseY, "Z");
  }
  const left = Math.max(0, R - 8);
  return { grid: c.text(), base: baseY, left, shadow: { box: [cx - R + 2 - left, 9, cx + R - 2 - left, 15], height: Math.round(Hh * 0.7) } };
}

/**
 * The quarry's derrick: a timber mast stepped in a stone footing, a long jib
 * raised over the working, the stay and the hoist rope, a cut block hanging
 * from the hook, and the hand crab at the foot. 40 × 58.
 */
function stoneCrane(): PropDef2 {
  const W = 40;
  const H = 58;
  const c = new Chars(W, H);
  const baseY = H - 1;
  const footY = baseY - 5;
  const mx = 11;
  // The back leg and the stay, thin and behind the mast.
  c.line(mx, 8, 1, footY, "W");
  c.line(mx - 1, 8, 0, footY, "w");
  // The mast: 3 px of timber, lit on its left, iron bands.
  for (let y = 4; y <= footY; y++) {
    c.set(mx, y, "k");
    c.set(mx + 1, y, "w");
    c.set(mx + 2, y, "W");
  }
  for (const y of [10, 24, 38]) c.rect(mx, y, 3, 1, "i");
  c.rect(mx, 2, 3, 2, "i");
  c.rect(mx, 2, 3, 1, "I");
  // The jib, from the mast's heel up and out, and the topping rope from the masthead to its tip.
  const jib = (t: number): readonly [number, number] => [Math.round(mx + 3 + (W - 4 - (mx + 3)) * t), Math.round(footY - 6 - (footY - 6 - 13) * t)];
  const [tx, ty] = jib(1);
  const [hx, hy] = jib(0);
  c.line(hx, hy, tx, ty, "k");
  c.line(hx, hy + 1, tx, ty + 1, "w");
  c.line(hx + 1, hy + 1, tx, ty + 2, "W");
  c.line(mx + 3, 4, tx - 1, ty - 1, "O");
  c.rect(tx - 1, ty - 1, 3, 3, "i");
  c.set(tx, ty, "I");
  // The hoist rope, the dogs, and the block on its way up.
  c.rect(tx, ty + 2, 1, 14, "O");
  c.set(tx - 1, ty + 15, "i");
  c.set(tx + 1, ty + 15, "i");
  c.rect(tx - 4, ty + 16, 8, 6, "s");
  c.rect(tx - 4, ty + 16, 8, 1, "t");
  c.rect(tx + 3, ty + 17, 1, 5, "S");
  c.rect(tx - 4, ty + 21, 8, 1, "S");
  // The crab at the mast's foot: a drum between two cheeks, and its handle.
  c.rect(mx + 4, footY - 5, 7, 5, "T");
  c.rect(mx + 4, footY - 5, 7, 1, "R");
  c.rect(mx + 6, footY - 4, 3, 3, "i");
  c.set(mx + 6, footY - 4, "I");
  c.line(mx + 11, footY - 3, mx + 13, footY - 5, "i");
  // The stone footing.
  c.rect(0, footY + 1, mx + 14, 1, "t");
  c.rect(0, footY + 2, mx + 14, 3, "s");
  c.rect(0, footY + 5, mx + 14, 1, "S");
  for (let x = 4; x < mx + 13; x += 6) c.rect(x, footY + 2, 1, 3, "S");
  return { grid: c.text(), base: baseY, left: mx - 7, shadow: { box: [-4, 8, 20, 15], height: 50 } };
}

/**
 * The quarry face: pale rock cut back in benches under a turf lip, uneven
 * slabs with the drill marks down them, and sawn blocks stacked on the floor.
 * Three cells wide.
 */
function quarryFace(variant: 0 | 1): PropDef2 {
  const W = 50;
  const H = 36;
  const c = new Chars(W, H);
  const baseY = H - 1;
  // Each lift, back to front: its span, its top row and its height. Turf over the top one, the bare rock below.
  const lifts: readonly (readonly [number, number, number, number])[] = variant === 0 ? [[9, 45, 4, 10], [4, 47, 13, 10], [1, 48, 22, 10]] : [[4, 39, 4, 10], [2, 45, 13, 10], [0, 48, 22, 10]];
  for (const [k, [x0, x1, y0, h]] of lifts.entries()) {
    // Slabs of uneven width, each a little proud of or behind its neighbour, split by a dark joint.
    let x = x0;
    let slab = 0;
    while (x < x1) {
      const w = Math.min(x1 - x, 4 + (hash32(slab, k, variant, 0x71) % 5));
      const drop = (hash32(slab, k, variant, 0x72) % 3) + (x === x0 || x + w >= x1 ? 1 : 0);
      const tone = hash32(slab, k, variant, 0x73) % 3;
      for (let i = 0; i < w; i++) {
        for (let y = y0 + drop; y < y0 + h; y++) {
          const d = y - y0 - drop;
          let ch = i === w - 1 ? "S" : tone === 0 || (tone === 1 && d > 5) ? "S" : "s";
          if (i === 0 && d < 6 && tone !== 0) ch = "t";
          // The half-barrels of the drill holes, down from the lip.
          if (i === 2 && w > 5 && d > 0 && d < 5) ch = "S";
          c.set(x + i, y, ch);
        }
        const lip = y0 + drop;
        if (k === 0) {
          c.set(x + i, lip - 1, "m");
          c.set(x + i, lip, "n");
          if (hash32(x + i, variant, 0x2e) % 3 === 0) c.set(x + i, lip + 1, "N");
        } else c.set(x + i, lip, "t");
      }
      x += w;
      slab++;
    }
    // The shade at the foot of the face, on the bench below; a tuft on the ledge.
    if (k < 2) for (let i = x0 + 1; i < x1 - 1; i++) c.set(i, y0 + h - 1, "P");
    if (k > 0) {
      const tx = x0 + 4 + (hash32(k, variant, 0x2d) % 8);
      c.rect(tx, y0 - 1, 4, 2, "n");
      c.set(tx + 1, y0 - 2, "m");
    }
  }
  // The floor: rubble, and sawn blocks waiting for the lorry.
  for (let x = 2; x < W - 3; x++) {
    c.set(x, baseY - 2, hash32(x, variant, 0x4f) % 3 === 0 ? "s" : "S");
    if (hash32(x, variant, 0x50) % 2 === 0) c.set(x, baseY - 1, "S");
  }
  const block = (x: number, y: number, w: number) => {
    c.rect(x, y, w, 5, "t");
    c.rect(x, y + 1, w, 4, "s");
    c.rect(x + w - 1, y + 1, 1, 4, "S");
    c.rect(x, y + 4, w, 1, "S");
  };
  const bx = variant === 0 ? 5 : 26;
  block(bx, baseY - 4, 8);
  block(bx + 9, baseY - 4, 8);
  block(bx + 4, baseY - 9, 8);
  return { grid: c.text(), base: baseY, left: 0, shadow: { box: [2, 9, 46, 15], height: 20 } };
}

/**
 * The oil field's derrick: a lattice tower of grey steel tapering to its crown
 * block, a monkey board two thirds up, the drill string down its middle and
 * the doghouse at its foot. 26 × 64.
 */
function oilDerrick(): PropDef2 {
  const W = 26;
  const H = 64;
  const c = new Chars(W, H);
  const baseY = H - 1;
  const footY = baseY - 5;
  const topY = 8;
  const legX = (y: number, left: boolean) => {
    const t = (footY - y) / (footY - topY);
    return Math.round(left ? 2 + 7 * t : 23 - 7 * t);
  };
  const girders = [topY, 18, 29, 41, footY];
  // Braces first, so the legs stand over them.
  for (let k = 0; k < girders.length - 1; k++) {
    const y0 = girders[k] as number;
    const y1 = girders[k + 1] as number;
    c.line(legX(y0, true), y0, legX(y1, false), y1, "i");
    c.line(legX(y0, false), y0, legX(y1, true), y1, "i");
    for (let x = legX(y1, true); x <= legX(y1, false); x++) c.set(x, y1, "i");
  }
  // The drill string and the travelling block.
  c.rect(12, topY, 1, footY - topY, "O");
  c.rect(11, 22, 4, 4, "l");
  c.rect(11, 25, 4, 1, "L");
  for (let y = topY; y <= footY; y++) {
    c.set(legX(y, true), y, "I");
    c.set(legX(y, true) + 1, y, "i");
    c.set(legX(y, false), y, "i");
    c.set(legX(y, false) - 1, y, "I");
  }
  // The crown: a beam, the block, and a red lamp.
  c.rect(8, topY - 2, 10, 2, "i");
  c.rect(8, topY - 2, 10, 1, "I");
  c.rect(11, topY - 5, 4, 3, "i");
  c.rect(12, topY - 7, 2, 2, "h");
  // The monkey board, a rail over its deck.
  c.rect(4, 30, 18, 1, "l");
  c.rect(4, 31, 18, 1, "L");
  // The doghouse and the deck.
  c.rect(0, footY, 26, 1, "q");
  c.rect(0, footY + 1, 26, 4, "p");
  c.rect(0, footY + 5, 26, 1, "P");
  c.rect(15, footY - 7, 9, 7, "l");
  c.rect(15, footY - 8, 9, 1, "L");
  c.rect(17, footY - 5, 3, 3, "O");
  c.rect(23, footY - 7, 1, 7, "L");
  return { grid: c.text(), base: baseY, shadow: { box: [-4, 8, 20, 15], height: 58 } };
}

/** The field's storage tank and its nodding pump: a banded white tank with a stair, and the beam pump beside it. Three cells wide. */
function oilTank(up: boolean): PropDef2 {
  const W = 50;
  const H = 34;
  const c = new Chars(W, H);
  const baseY = H - 1;
  // The tank: a round roof seen from a little above, a lit left side.
  const [tx, tw, ty, th] = [1, 25, 9, 22];
  for (let x = 0; x < tw; x++) {
    const u = (x - (tw - 1) / 2) / ((tw - 1) / 2);
    const lift = Math.round(3 * Math.sqrt(Math.max(0, 1 - u * u)));
    for (let y = ty - lift; y <= ty + lift; y++) c.set(tx + x, y, y < ty ? "c" : x < tw * 0.6 ? "c" : "C");
    for (let y = ty + lift + 1; y <= ty + th - 3 + lift; y++) c.set(tx + x, y, x < 2 ? "C" : x < tw * 0.62 ? "c" : x < tw - 3 ? "C" : "P");
    c.set(tx + x, ty + lift + 1, "P");
    for (const b of [9]) {
      c.set(tx + x, ty + lift + b, "h");
      c.set(tx + x, ty + lift + b + 1, "H");
    }
  }
  // The stair up its side.
  for (let k = 0; k < 14; k++) c.set(tx + 4 + k, baseY - 5 - Math.round(k * 0.9), "i");
  // The pipe to the pump.
  c.rect(tx + tw, baseY - 3, 8, 2, "i");
  c.rect(tx + tw, baseY - 3, 8, 1, "I");
  // The beam pump: an A-frame, the walking beam, the horse head, the crank.
  const px = 39;
  c.line(px, baseY - 16, px - 4, baseY - 2, "H");
  c.line(px, baseY - 16, px + 4, baseY - 2, "H");
  c.line(px + 1, baseY - 16, px + 5, baseY - 2, "h");
  const tilt = up ? -3 : 3;
  for (let d = 0; d < 2; d++) c.line(px - 9, baseY - 17 + tilt + d, px + 9, baseY - 17 - tilt + d, d === 0 ? "h" : "H");
  // The horse head and its rod into the well.
  const hy = baseY - 17 + tilt;
  c.rect(px - 12, hy - 2, 4, 7, "h");
  c.rect(px - 12, hy + 4, 4, 1, "H");
  c.rect(px - 12, hy - 2, 1, 6, "H");
  c.rect(px - 11, hy + 5, 1, baseY - 3 - (hy + 5), "O");
  c.rect(px - 13, baseY - 4, 4, 3, "i");
  // The crank and its weight.
  c.line(px + 9, baseY - 17 - tilt, px + 7, baseY - 7, "i");
  c.rect(px + 4, baseY - 9, 6, 5, "i");
  c.rect(px + 4, baseY - 9, 6, 1, "I");
  // The skid it all stands on.
  c.rect(px - 13, baseY - 1, 24, 1, "q");
  c.rect(px - 13, baseY, 24, 1, "P");
  c.rect(tx + 1, baseY, tw - 2, 1, "P");
  return { grid: c.text(), base: baseY, left: 0, shadow: { box: [2, 9, 46, 15], height: 18 } };
}

/** Reed clumps: a dense body of green stems lit with gold, a few seed heads standing out of the top. */
const REEDS: PropDef2[] = [
  {
    grid: `
      ......W....W..
      ..W...W.W..W..
      ..W..fW.W.fF..
      ..fF.fn.f.fF..
      .nfFnfnNfnfFn.
      .nfnNfnNfnNfn.
      nnfnNNfnNnNfnn
      NnNnNNnNnNNnNN
      .NNNNNNNNNNNN.`,
    base: 8,
  },
  {
    grid: `
      ...W....W.
      ...W..W.W.
      .f.F..fFn.
      .fnFnffFn.
      nfnNnfnNnn
      NnNNnNnNNN
      .NNNNNNNN.`,
    base: 6,
  },
];

const STEPPING: PropDef2[] = [
  {
    grid: `
      ........qqp.....
      .......qppP.....
      ........PPV.....
      ..qqpp..........
      .qppppP.........
      ..PPPPV....qqp..
      ..........qpppP.
      ...........PPPV.`,
    base: 11,
  },
  {
    grid: `
      ....qqp.........
      ...qpppP........
      ....PPPV..qqp...
      .........qppP...
      ..........PPV...
      ...qqpp.........
      ..qpppPP........
      ...PPPPV........`,
    base: 11,
  },
];

/** Market stalls: an awning in two stripes (a muted cloth and chalk), a counter of goods, posts. */
function stall(awning: string, shade: string, goods: readonly string[]): PropDef2 {
  const a = awning;
  const s = shade;
  const top = `${a}${a}cc${a}${a}cc${a}${a}cc${a}${a}c`;
  const under = `${s}${s}CC${s}${s}CC${s}${s}CC${s}${s}C`;
  const g = goods;
  return {
    grid: `
      ${top}
      ${top}
      ${under}
      .i...........i.
      .i.${g[0]}${g[1]}${g[0]}.${g[2]}${g[3]}.${g[1]}${g[0]}${g[1]}i.
      .i${g[1]}${g[0]}${g[1]}${g[0]}${g[3]}${g[2]}${g[3]}${g[0]}${g[1]}${g[0]}.i.
      kkkkkkkkkkkkkkk
      wwwwwwwwwwwwwww
      WWWWWWWWWWWWWWW
      .w...........w.
      .w...........w.`,
    base: 10,
  };
}

/** A closed stall: the goods put away, a canvas sheet tied down over the counter. */
const CLOSED_STALL: PropDef2 = {
  grid: `
    ...............
    ...............
    ...............
    .i...........i.
    .i...........i.
    .pqqqqqqqqqqqp.
    pqqqpqqqqqpqqqP
    pPqqPqqqqqPqqPP
    PPPPPPPPPPPPPPP
    .w...........w.
    .w...........w.`,
  base: 10,
};

export function round4Props(): Record<string, PropDef2[]> {
  return {
    headframe: [headframe()],
    spoil_heap: [spoilHeap(0), spoilHeap(1), spoilHeap(2)],
    stone_crane: [stoneCrane()],
    quarry_face: [quarryFace(0), quarryFace(1)],
    oil_derrick: [oilDerrick()],
    oil_tank: [oilTank(false), oilTank(true)],
    reeds: REEDS,
    stepping_stones: STEPPING,
  };
}

/** Stall variants after round 1's (fruit, vegetables, fish, bread), and a closed stall. */
export function marketStalls(): PropDef2[] {
  return [stall("U", "U", ["r", "Y", "n", "m"]), stall("H", "H", ["n", "m", "N", "e"]), stall("j", "J", ["v", "V", "c", "C"]), stall("L", "L", ["k", "w", "E", "e"]), CLOSED_STALL];
}
