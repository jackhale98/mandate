// Fault and repair cues (DEC-114 §3, BEING_THERE.md §4.4–4.5; task B4): what
// a fault looks like on the street while it is open, while it is being
// repaired, and for a few months after (new). Each fault kind in
// `content/base/faults.jsonc` names three cues (`cue.open`, `cue.repairing`,
// `cue.new`); each is drawn here as a prop named `cue_<cue>` on the fault's
// spot cell, so the renderer, its depth sort, shadows and lamp light need no
// changes. Three generic cues (`cue_fault_open`, `cue_fault_repairing`,
// `cue_fault_new`) stand in for a cue that has no drawing yet.
//
//   street light (pavement): lamp_dark (unlit, a hazard tag on the post) ·
//     lamp_van (the head open, a ladder, the council van, a cone) ·
//     lamp_new (a new lantern, lit, a fresh coat and band)
//   drain (kerb):            drain_flooded (a puddle over the grate, leaves) ·
//     drain_cones (the grate lifted, a barrier and cones) · drain_new (a new
//     grate in fresh concrete)
//   road:                    pothole (a broken hole with cracks and water) ·
//     road_cones (cones round a planed patch, a road works sign) ·
//     tarmac_new (a fresh dark patch with sealed seams)
//   bus shelter (stop):      shelter_taped (a smashed pane, glass on the
//     ground, tape across) · shelter_van (a pane out, the new one leaning,
//     the van) · shelter_new (clean glass, a new roof)
//   play area (green):       swing_taped (a seat hanging by one chain, tape
//     round the frame) · swing_van (a seat off, a toolbox, the van) ·
//     swing_new (a fresh coat, new seats)
//
// Drawn by shape rules into character canvases in the works kit's legend
// (./worksParts: no colour is added), on the prop frame props.ts uses: the
// cell is 16 × 16 at column `left`, row `UP`; things rise above it. Open,
// repairing and new differ in silhouette as well as colour (a van, cones,
// tape), so they read at phone size and in the dark.
import { Chars } from "./worksParts";

/** A cue as props.ts builds it (in the works kit's legend). */
export interface CueDef {
  grid: string;
  base: number;
  left: number;
  lit?: string;
  legend: "works";
  shadow?: { box: readonly [number, number, number, number]; height: number };
}

/** Rows above the cell (the shelter's roof and the lamp's head rise into them). */
const UP = 16;

/** A canvas in cell coordinates: x 0..15 is the cell, negative x to the left, negative y above it. */
class Cue {
  readonly c: Chars;
  readonly L: number;
  readonly R: number;
  constructor(L: number, R: number) {
    this.L = L;
    this.R = R;
    this.c = new Chars(L + 16 + R, UP + 16);
  }
  set(x: number, y: number, ch: string) {
    this.c.set(x + this.L, y + UP, ch);
  }
  get(x: number, y: number): string {
    return this.c.get(x + this.L, y + UP);
  }
  rect(x: number, y: number, w: number, h: number, ch: string) {
    this.c.rect(x + this.L, y + UP, w, h, ch);
  }
  line(x0: number, y0: number, x1: number, y1: number, ch: string) {
    this.c.line(x0 + this.L, y0 + UP, x1 + this.L, y1 + UP, ch);
  }
  /** Paint a text block with its top-left at (x, y); '.' leaves the canvas as it is. */
  paste(x: number, y: number, text: string, map: Readonly<Record<string, string>> = {}) {
    const rows = text.split("\n").map((r) => r.trim()).filter((r) => r.length);
    rows.forEach((r, dy) => [...r].forEach((ch, dx) => ch !== "." && this.set(x + dx, y + dy, map[ch] ?? ch)));
  }
  /** Cut empty rows above the drawing (the frame keeps the cell at the bottom). */
  def(extra: Partial<CueDef> = {}, mirror = false): CueDef {
    const w = this.c.w;
    const rows: string[] = [];
    for (let y = 0; y < this.c.h; y++) {
      let r = "";
      for (let x = 0; x < w; x++) r += this.c.get(mirror ? w - 1 - x : x, y);
      rows.push(r);
    }
    let top = 0;
    while (top < UP && !/[^.]/.test(rows[top] as string)) top++;
    const def: CueDef = { grid: rows.slice(top).join("\n"), base: UP + 15 - top, left: mirror ? this.R : this.L, legend: "works", ...extra };
    if (mirror && def.shadow) {
      const [x0, y0, x1, y1] = def.shadow.box;
      def.shadow = { box: [15 - x1, y0, 15 - x0, y1], height: def.shadow.height };
    }
    return def;
  }
}

// ---------------------------------------------------------------------------
// Pieces

/** The street lamp of round 1 (props.ts), in the works legend: post at x 8, foot on the cell's bottom row. */
const LAMP = `
  ...iii...
  ..iIIIi..
  .iiiiiii.
  ..ghhGi..
  ..ghGGi..
  ..ggGGi..
  .iiiiiii.
  ...iIi...
  ....i....
  ....I....
  ....i....
  ....i....
  ....i....
  ....i....
  ....i....
  ....i....
  ....i....
  ....i....
  ....i....
  ....i....
  ....i....
  ...iIi...
  ...iii...
  ..iiiii..
  ..iiiii..`;

type LampHead = "dark" | "open" | "new";

function lamp(c: Cue, head: LampHead) {
  if (head === "new") {
    // A new LED lantern on a freshly painted post: a slim cap, a bright lens, a highlight down the post.
    c.paste(4, -9, LAMP.replace(/[ghG]/g, "i"));
    c.rect(5, -9, 7, 8, ".");
    c.paste(5, -8, `
      .iiiii.
      iIIIIIi
      iiiiiii
      .hhhhg.
      ..iii..
      ...i...`);
    for (let y = -2; y <= 11; y++) c.set(8, y, y % 3 === 0 ? "I" : "i");
    c.rect(7, 4, 3, 2, "b");
    c.rect(7, 4, 3, 1, "l");
    return;
  }
  c.paste(4, -9, LAMP);
  if (head === "dark") {
    // The lantern dead: black glass with a crack, a red-and-white tag tied round the post.
    c.paste(6, -6, `
      xxO
      xOO
      xxO`);
    c.set(7, -5, "C");
    c.set(6, -4, "C");
    c.paste(6, 1, `
      RcR
      cRc
      .c.`);
  } else {
    // Open for the electrician: the lantern's glass out, its door hanging open on the right.
    c.paste(6, -6, `
      OOO
      OxO
      OOO`);
    c.rect(13, -6, 1, 3, "h");
    c.set(12, -6, "i");
  }
}

/** A traffic cone with its foot centre at (x, y), as the works kit draws it. */
function cone(c: Cue, x: number, y: number) {
  c.paste(x - 2, y - 6, `
    ..a..
    ..aA.
    .caC.
    .cCC.
    .aaA.
    .aaAA
    OOOOO`);
}

/** The council's van facing right, its rear at x and its wheels on row y: white, a blue band, an amber beacon. */
function van(c: Cue, x: number, y: number) {
  const top = y - 13;
  c.rect(x, top + 3, 14, 9, "c");
  c.rect(x, top + 3, 14, 1, "C");
  c.rect(x + 1, top + 2, 12, 1, "C");
  c.rect(x + 14, top + 5, 5, 7, "c");
  c.rect(x + 14, top + 4, 3, 1, "C");
  c.rect(x + 15, top + 5, 3, 3, "g");
  c.set(x + 15, top + 5, "h");
  c.set(x + 16, top + 5, "h");
  c.rect(x + 18, top + 8, 1, 4, "C");
  c.rect(x, top + 8, 19, 1, "b");
  c.rect(x, top + 9, 19, 1, "B");
  c.rect(x + 1, top + 4, 1, 7, "C");
  c.rect(x + 13, top + 4, 1, 8, "C");
  c.rect(x + 19, top + 10, 1, 2, "I");
  c.rect(x, top + 12, 20, 1, "x");
  c.rect(x + 6, top, 2, 2, "a");
  c.set(x + 6, top, "r");
  for (const wx of [x + 4, x + 15]) {
    for (let dy = -2; dy <= 2; dy++) for (let dx = -2; dx <= 2; dx++) if (dx * dx + dy * dy <= 5) c.set(wx + dx, y + dy, Math.abs(dx) + Math.abs(dy) <= 1 ? "I" : "O");
  }
}

/** Barrier tape between two points, red and white in turns of two pixels. */
function tape(c: Cue, x0: number, y0: number, x1: number, y1: number) {
  const n = Math.max(Math.abs(x1 - x0), Math.abs(y1 - y0));
  for (let k = 0; k <= n; k++) {
    const x = Math.round(x0 + ((x1 - x0) * k) / Math.max(1, n));
    const y = Math.round(y0 + ((y1 - y0) * k) / Math.max(1, n));
    c.set(x, y, (k >> 1) % 2 === 0 ? "R" : "c");
  }
}

/** A short red-and-white plastic barrier on two feet, its rail at row y. */
function barrier(c: Cue, x: number, y: number, w: number) {
  for (let k = 0; k < w; k++) {
    const ch = (k >> 1) % 2 === 0 ? "R" : "c";
    c.set(x + k, y, ch);
    c.set(x + k, y + 1, ch === "R" ? "H" : "C");
  }
  for (const fx of [x + 1, x + w - 2]) {
    c.rect(fx, y + 2, 1, 2, "x");
    c.rect(fx - 1, y + 4, 3, 1, "x");
  }
}

/** A gully grate on the kerb's gutter, its frame from (x, y). */
function grate(c: Cue, x: number, y: number, fresh: boolean) {
  c.rect(x, y, 9, 6, fresh ? "I" : "x");
  for (let k = 1; k < 8; k += 2) c.rect(x + k, y + 1, 1, 4, fresh ? "x" : "O");
  if (fresh) for (let k = 2; k < 8; k += 2) c.rect(x + k, y + 1, 1, 4, "i");
}

/** The bus shelter: a slate roof on posts, glass back and side, a bench, a timetable; on the cell, rising 16 px. */
function shelter(c: Cue, look: "old" | "new") {
  const roof = look === "new" ? ["l", "b", "B"] : ["E", "e", "x"];
  c.rect(-2, -16, 20, 1, roof[0] as string);
  c.rect(-2, -15, 20, 2, roof[1] as string);
  c.rect(-2, -13, 20, 1, roof[2] as string);
  // The back wall's glass and its frame.
  c.rect(-1, -12, 18, 17, "g");
  for (let y = -12; y <= 4; y++) if ((y + 12) % 6 === 0) c.rect(-1, y, 18, 1, "i");
  for (const px of [-1, 7, 16]) c.rect(px, -12, 1, 22, "i");
  c.rect(-1, 9, 1, 1, "x");
  c.rect(16, 9, 1, 1, "x");
  // The timetable panel.
  c.rect(10, -10, 5, 7, "c");
  c.rect(10, -10, 5, 1, "b");
  for (let y = -8; y < -3; y += 2) c.rect(11, y, 3, 1, "C");
  // The bench.
  c.rect(1, 3, 13, 1, "k");
  c.rect(1, 4, 13, 1, "w");
  c.rect(2, 5, 1, 3, "i");
  c.rect(12, 5, 1, 3, "i");
  // The side panel toward the viewer.
  c.rect(17, -12, 1, 20, "h");
  c.rect(17, 8, 1, 2, "i");
  if (look === "new") {
    // Clean glass catching the light, a fresh band on the frame.
    for (const s of [0, 9]) c.line(s, 2, s + 5, -9, "h");
    c.rect(-1, -12, 18, 1, "I");
  }
}

/**
 * The swings, seen from the front: two posts with splayed feet, the top bar,
 * two seats on chains, a worn patch beneath. Lines stand at least three
 * pixels apart, so the automatic outline leaves the ground showing between
 * them (the frame reads as a frame, not a cage).
 */
function swings(c: Cue, look: "old" | "taped" | "off" | "new") {
  const frame = look === "new" ? "b" : "i";
  const hi = look === "new" ? "l" : "I";
  const seat = look === "new" ? "R" : "w";
  if (look === "new") {
    // A new safety surface under the new swings, edged in concrete.
    c.rect(-4, 8, 25, 8, "5");
    c.rect(-4, 15, 25, 1, "q");
    c.rect(-4, 8, 1, 8, "q");
    c.rect(20, 8, 1, 8, "q");
  } else {
    c.rect(0, 9, 16, 4, "e");
    c.rect(2, 13, 12, 1, "e");
  }
  for (const x of [-3, 18]) {
    c.rect(x, -14, 1, 27, frame);
    c.rect(x - 1, 12, 3, 1, frame);
  }
  c.rect(-3, -15, 22, 2, frame);
  c.rect(-3, -15, 22, 1, hi);
  const chains = (x: number, len: number) => c.rect(x, -13, 1, len, "I");
  // The left seat.
  chains(1, 16);
  chains(5, 16);
  c.rect(0, 3, 7, 2, seat);
  // The right seat.
  if (look === "taped") {
    // Hanging by one chain, the other snapped short.
    chains(10, 16);
    chains(14, 7);
    c.line(10, 3, 14, 8, seat);
    c.line(11, 3, 15, 8, seat);
  } else if (look === "off") {
    chains(10, 9);
    chains(14, 9);
    c.rect(9, 13, 7, 2, seat);
  } else {
    chains(10, 16);
    chains(14, 16);
    c.rect(9, 3, 7, 2, seat);
  }
  if (look === "taped") {
    tape(c, -3, 6, 18, -2);
    tape(c, -3, 7, 18, -1);
  }
}

// ---------------------------------------------------------------------------
// The cues

function lampDark(): CueDef {
  const c = new Cue(0, 0);
  lamp(c, "dark");
  return c.def({ shadow: { box: [7, 13, 9, 15], height: 24 } });
}

function lampVan(mirror: boolean): CueDef {
  const c = new Cue(0, 20);
  lamp(c, "open");
  // The ladder against the post, the van at the kerb, a cone at its tail.
  c.line(3, 15, 7, -3, "w");
  c.line(5, 15, 9, -3, "w");
  for (let k = 1; k < 6; k++) {
    const y = 15 - k * 3;
    const x = 3 + Math.round(((15 - y) * 4) / 18);
    c.rect(x + 1, y, 1, 1, "k");
  }
  van(c, 14, 13);
  cone(c, 12, 15);
  return c.def({ shadow: { box: [13, 11, 34, 15], height: 13 } }, mirror);
}

function lampNew(): CueDef {
  const c = new Cue(0, 0);
  lamp(c, "new");
  return c.def({ lit: "ghG", shadow: { box: [7, 13, 9, 15], height: 24 } });
}

function drainFlooded(): CueDef {
  const c = new Cue(0, 0);
  // A puddle spreading from the blocked grate, the grate's bars showing through, leaves caught on it.
  for (let y = 0; y < 16; y++) {
    for (let x = 0; x < 16; x++) {
      const d = ((x - 8) / 7.5) ** 2 + ((y - 9) / 5.5) ** 2 + ((x * 7 + y * 3) % 5) * 0.03;
      if (d < 1) c.set(x, y, d < 0.25 ? "_" : "~");
    }
  }
  // The grate under the water: its frame and bars a shade darker than the puddle.
  c.rect(4, 6, 9, 6, "_");
  for (let k = 1; k < 8; k += 2) c.rect(4 + k, 7, 1, 4, "x");
  c.rect(4, 6, 9, 1, "x");
  c.rect(4, 11, 9, 1, "x");
  for (const [x, y] of [
    [2, 8],
    [10, 13],
    [12, 5],
  ] as const) c.set(x, y, "^");
  for (const [x, y, ch] of [
    [6, 8, "v"],
    [7, 8, "u"],
    [10, 9, "N"],
    [11, 9, "n"],
  ] as const) c.set(x, y, ch);
  return c.def();
}

function drainCones(): CueDef {
  const c = new Cue(1, 1);
  // The grate lifted out beside an open gully, a barrier behind and cones in front.
  c.rect(4, 6, 9, 6, "O");
  c.rect(5, 7, 7, 1, "x");
  c.paste(1, 12, `
    .xixixix.
    xixixixix`);
  barrier(c, 1, 0, 14);
  cone(c, 2, 11);
  cone(c, 14, 13);
  return c.def();
}

function drainNew(): CueDef {
  const c = new Cue(0, 0);
  // A new grate set in fresh concrete.
  c.rect(2, 4, 13, 10, "q");
  c.rect(2, 13, 13, 1, "p");
  c.rect(14, 4, 1, 10, "p");
  grate(c, 4, 6, true);
  c.set(3, 5, "c");
  c.set(13, 12, "c");
  return c.def();
}

function pothole(): CueDef {
  const c = new Cue(0, 0);
  // A broken hole in the asphalt: a dark pit with water at the bottom, a rim of loose chips and cracks running off.
  for (let y = 2; y < 15; y++) {
    for (let x = 1; x < 16; x++) {
      const d = ((x - 8) / 6) ** 2 + ((y - 8) / 4.5) ** 2 + ((x * 5 + y * 11) % 7) * 0.035;
      if (d < 0.45) c.set(x, y, d < 0.18 ? "_" : "O");
      else if (d < 0.75) c.set(x, y, "x");
    }
  }
  c.line(2, 4, 4, 6, "Z");
  c.line(13, 12, 15, 14, "Z");
  c.line(12, 3, 14, 2, "Z");
  for (const [x, y] of [
    [3, 11],
    [12, 13],
    [14, 6],
    [5, 3],
  ] as const) c.set(x, y, "d");
  c.set(7, 7, "^");
  return c.def();
}

function roadCones(): CueDef {
  const c = new Cue(2, 2);
  // The patch planed off, cones round it and the road works sign at its head.
  c.rect(2, 4, 13, 10, "d");
  c.rect(4, 6, 9, 6, "Z");
  for (const [x, y] of [
    [1, 9],
    [15, 9],
    [5, 15],
    [12, 15],
  ] as const) cone(c, x, y);
  c.paste(5, -8, `
    ......A......
    .....AAA.....
    .....AcA.....
    ....AcccA....
    ....AcOcA....
    ...AccOOcA...
    ...AcOcOcA...
    ..AcccOOccA..
    ..AAAAAAAAA..
    .....i.i.....
    ....i...i....
    ...i.....i...`);
  return c.def();
}

function tarmacNew(): CueDef {
  const c = new Cue(0, 0);
  // A fresh patch: smooth dark tarmac with sealed seams round it, a few chips catching the light.
  c.rect(1, 3, 15, 11, "x");
  c.rect(2, 4, 13, 9, "Z");
  for (const [x, y] of [
    [4, 6],
    [9, 5],
    [12, 9],
    [6, 11],
    [10, 11],
  ] as const) c.set(x, y, "z");
  c.rect(2, 4, 13, 1, "z");
  return c.def();
}

function shelterTaped(): CueDef {
  const c = new Cue(2, 2);
  shelter(c, "old");
  // A pane smashed out: the hole, the crazed edges, the glass on the pavement, and tape across the front.
  c.rect(0, -5, 7, 6, ".");
  c.rect(0, -5, 7, 6, "O");
  for (const [x, y] of [
    [1, -5],
    [3, -4],
    [5, -2],
    [2, 0],
    [6, -5],
  ] as const) c.set(x, y, "h");
  c.line(0, -6, 3, -9, "c");
  c.line(6, -6, 4, -10, "c");
  c.rect(1, 11, 3, 2, "h");
  c.rect(6, 12, 2, 1, "h");
  tape(c, -2, 1, 18, -3);
  tape(c, -2, 2, 18, -2);
  return c.def({ shadow: { box: [-2, 7, 17, 10], height: 26 } });
}

function shelterVan(mirror: boolean): CueDef {
  const c = new Cue(2, 26);
  shelter(c, "old");
  // A pane taken out, the new one leaning against the post, the van alongside, a cone.
  c.rect(0, -11, 7, 14, ".");
  c.rect(0, -11, 7, 1, "i");
  c.paste(17, -6, `
    hgg
    hgg
    hgg
    hgg
    hgg
    hgg
    hgg
    hgg
    hgg
    hgg
    iii`);
  van(c, 21, 13);
  cone(c, 18, 15);
  return c.def({ shadow: { box: [-2, 7, 40, 11], height: 20 } }, mirror);
}

function shelterNew(): CueDef {
  const c = new Cue(2, 6);
  // A fresh paving pad in front, the new shelter on it, and a new stop flag on its pole beside it.
  c.rect(-2, 10, 24, 6, "q");
  c.rect(-2, 15, 24, 1, "p");
  for (const x of [4, 10, 16]) c.rect(x, 10, 1, 5, "p");
  shelter(c, "new");
  c.rect(20, -12, 1, 26, "i");
  c.rect(20, -12, 1, 1, "I");
  c.paste(18, -16, `
    .RRR.
    RcccR
    RcbcR
    RcccR
    .RRR.`);
  c.rect(19, -10, 3, 3, "c");
  c.rect(19, -10, 3, 1, "b");
  return c.def({ shadow: { box: [-2, 7, 21, 10], height: 28 } });
}

function swingTaped(): CueDef {
  const c = new Cue(5, 5);
  swings(c, "taped");
  return c.def({ shadow: { box: [0, 9, 17, 13], height: 18 } });
}

function swingVan(mirror: boolean): CueDef {
  const c = new Cue(4, 26);
  swings(c, "off");
  // The seat off and on the grass, a toolbox beside it, the van on the green, a cone.
  c.rect(1, 13, 5, 2, "b");
  c.rect(1, 13, 5, 1, "l");
  c.rect(3, 12, 1, 1, "i");
  van(c, 22, 12);
  cone(c, 18, 15);
  return c.def({ shadow: { box: [0, 9, 40, 13], height: 18 } }, mirror);
}

function swingNew(): CueDef {
  const c = new Cue(5, 5);
  swings(c, "new");
  return c.def({ shadow: { box: [0, 9, 17, 13], height: 18 } });
}

function faultOpen(): CueDef {
  const c = new Cue(0, 0);
  // Two pins with tape between them, and a hazard sign.
  for (const x of [2, 13]) {
    c.rect(x, 3, 1, 11, "i");
    c.set(x, 2, "I");
  }
  tape(c, 2, 5, 13, 5);
  tape(c, 2, 6, 13, 6);
  c.paste(6, 7, `
    ..A..
    .AYA.
    AYxYA
    AAAAA
    ..i..
    ..i..`);
  return c.def();
}

function faultRepairing(): CueDef {
  const c = new Cue(0, 0);
  barrier(c, 1, 2, 14);
  cone(c, 3, 14);
  cone(c, 12, 14);
  return c.def();
}

function faultNew(): CueDef {
  const c = new Cue(0, 0);
  // Fresh paving: clean slabs with crisp joints.
  c.rect(2, 4, 12, 10, "q");
  c.rect(2, 8, 12, 1, "p");
  c.rect(8, 4, 1, 10, "p");
  c.rect(2, 13, 12, 1, "P");
  c.set(4, 5, "c");
  c.set(11, 10, "c");
  return c.def();
}

// ---------------------------------------------------------------------------
// Laws you can see in the street (M6 checklist, "The player's impact", item
// 3, "make it visible"): the marks a town's laws leave, as the engine names
// them (`TownLawMarkView.cue`, mandate-protocol `law_marks`).
//
//   works (a green spot, or a place's door), by the project's stage (where
//     the works kit cannot draw its whole site):
//     law_works_approved (a planning notice on two stakes, survey pegs
//     strung with red tape: nothing built yet) · law_works_site (blue hoarding round the site, the town's board on
//     it, a tower crane's mast and jib over it, a cone) · law_works_stalled
//     (the hoarding bare and gapped, the board faded, no crane, weeds at its
//     foot) · law_works_abandoned (the panels down in the grass, one
//     leaning, a buddleia, graffiti) · law_works_open (a plaque on a stone
//     plinth, bunting on two poles, a young tree in its guard)
//   homes (before the first building site): law_homes_board (a tall board
//     on two posts, the town's blue head, a row of new homes)
//   rent (a home's doorstep): law_rent_notice (a notice board on a post, two
//     sheets pinned, a red head)
//   grants (a shop's doorstep): law_grant_open (an A-board chalked OPEN,
//     a bay tree in a pot, bunting over the door)
//   kept (a green spot): law_planters (two timber planters in flower, a
//     young tree in an iron guard)
//   transit (a stop spot): law_transit_stop (a new stop flag on its pole,
//     a timetable case, a yellow "new" tag, a bench)
//   clinic (a place's door): law_clinic_hours (a board on a post: a green
//     cross on its head, a clock, the hours in lines, a yellow strip for
//     the late ones)

/** A blue ply hoarding panel from (x, y) to the ground row `foot`: its face, a darker base, a highlight at the top. */
function hoardingPanel(c: Cue, x: number, y: number, w: number, foot: number, face = "b", edge = "B") {
  c.rect(x, y, w, foot - y + 1, face);
  c.rect(x, y, w, 1, face === "b" ? "l" : face);
  c.rect(x, foot - 1, w, 2, edge);
  c.rect(x + w - 1, y, 1, foot - y + 1, edge);
}

/** The town's board: a white face with a blue head, lines of text, at (x, y), w wide. */
function townBoard(c: Cue, x: number, y: number, w: number, h: number, faded = false) {
  c.rect(x, y, w, h, faded ? "C" : "c");
  c.rect(x, y, w, 2, faded ? "l" : "b");
  for (let r = y + 3; r < y + h - 1; r += 2) c.rect(x + 1, r, w - 2 - ((r * 3) % 3), 1, faded ? "c" : "C");
}

/** A tower crane: a yellow lattice mast at x from the ground row up to `top`, a jib to the left, a hook. */
function crane(c: Cue, x: number, foot: number, top: number, jib: number) {
  for (let y = top; y <= foot; y++) {
    c.set(x, y, "Y");
    c.set(x + 2, y, "y");
    if ((y - top) % 3 === 0) c.set(x + 1, y, "y");
  }
  c.rect(x - jib, top - 2, jib + 6, 1, "Y");
  c.rect(x - jib, top - 1, jib + 6, 1, "y");
  c.rect(x + 3, top - 3, 3, 3, "i");
  c.rect(x, top - 5, 3, 3, "j");
  const hx = x - jib + 3;
  c.rect(hx, top, 1, 6, "i");
  c.rect(hx - 1, top + 6, 3, 1, "I");
}

/** Bunting on a line from (x0, y) to (x1, y): little flags in red, white and blue. */
function bunting(c: Cue, x0: number, x1: number, y: number) {
  const flags = ["R", "c", "b"];
  for (let x = x0; x <= x1; x++) c.set(x, y + ((x - x0) % 6 === 3 ? 1 : 0), "i");
  for (let x = x0 + 1, k = 0; x + 2 <= x1; x += 3, k++) {
    const f = flags[k % flags.length] as string;
    c.rect(x, y + 1, 2, 1, f);
    c.set(x, y + 2, f);
  }
}

/** A young tree in an iron guard, its foot at (x, y). */
function youngTree(c: Cue, x: number, y: number) {
  c.paste(x - 3, y - 15, `
    ..mmm..
    .mnnnm.
    mnnMnnm
    nnMnnNn
    .nNnNn.
    ..nNn..`);
  c.rect(x, y - 9, 1, 9, "W");
  for (const gx of [x - 2, x + 2]) c.rect(gx, y - 5, 1, 6, "i");
  c.rect(x - 2, y - 5, 5, 1, "I");
  c.rect(x - 2, y - 2, 5, 1, "i");
}

function lawWorksSite(): CueDef {
  const c = new Cue(6, 6);
  crane(c, 15, 2, -14, 16);
  // The hoarding across the site, its panels jointed, the town's board on it.
  for (let x = -6; x < 22; x += 7) hoardingPanel(c, x, 2, 7, 13);
  townBoard(c, 1, 4, 11, 7);
  cone(c, 19, 15);
  return c.def({ shadow: { box: [-6, 11, 21, 14], height: 12 } });
}

function lawWorksStalled(): CueDef {
  const c = new Cue(6, 6);
  // The hoarding bare ply, a panel gone, the board faded; weeds along its foot.
  for (const x of [-6, 1, 15]) hoardingPanel(c, x, 3, 7, 13, "w", "W");
  c.rect(8, 6, 7, 8, "k");
  c.rect(8, 6, 1, 8, "W");
  c.line(9, 13, 14, 7, "W");
  townBoard(c, 1, 5, 9, 6, true);
  for (let x = -6; x < 22; x += 2) c.rect(x, 12 + ((x * 3) % 3), 1, 3 - ((x * 3) % 3), (x * 7) % 3 === 0 ? "N" : "n");
  return c.def({ shadow: { box: [-6, 11, 21, 14], height: 10 } });
}

function lawWorksAbandoned(): CueDef {
  const c = new Cue(6, 6);
  // Panels down in long grass, one still leaning, graffiti on it, a buddleia gone wild.
  for (let y = 8; y < 16; y++) for (let x = -6; x < 22; x++) if (y > 9 || (x * 5) % 3 !== 0) c.set(x, y, (x * 3 + y * 5) % 7 === 0 ? "N" : (x + y) % 5 === 0 ? "m" : "n");
  c.rect(-5, 11, 9, 3, "w");
  c.rect(-5, 13, 9, 1, "W");
  c.rect(6, 13, 8, 2, "k");
  c.rect(6, 14, 8, 1, "W");
  c.line(14, 13, 19, 1, "w");
  c.line(15, 13, 20, 1, "w");
  c.line(16, 13, 21, 1, "W");
  c.set(17, 7, "3");
  c.set(18, 6, "4");
  c.set(18, 5, "6");
  c.paste(-4, -4, `
    ..4.4..
    .444.4.
    4.4M44.
    .MMnM..
    ..nNn..
    ...N...
    ...N...
    ...N...`);
  return c.def({ shadow: { box: [-6, 11, 21, 14], height: 4 } });
}

function lawWorksOpen(): CueDef {
  const c = new Cue(4, 4);
  // Two poles with bunting between them.
  for (const x of [-3, 18]) {
    c.rect(x, -10, 1, 25, "i");
    c.set(x, -11, "I");
  }
  bunting(c, -3, 18, -9);
  // The plaque on its plinth: stone, a polished plate, a step.
  c.rect(3, 3, 9, 10, "s");
  c.rect(3, 3, 9, 1, "t");
  c.rect(11, 3, 1, 10, "S");
  c.rect(5, 5, 5, 5, "Y");
  c.rect(5, 5, 5, 1, "j");
  c.rect(6, 7, 3, 1, "y");
  c.rect(2, 13, 11, 2, "T");
  youngTree(c, 15, 15);
  return c.def({ shadow: { box: [2, 11, 17, 14], height: 12 } });
}

function lawWorksApproved(): CueDef {
  const c = new Cue(2, 6);
  // A planning notice on two stakes: the town's head, lines of text.
  for (const x of [0, 9]) c.rect(x, -2, 1, 16, "W");
  townBoard(c, -2, -11, 14, 10);
  // Survey pegs across the ground, strung with red tape.
  const pegs: readonly (readonly [number, number])[] = [
    [13, 6],
    [20, 9],
    [16, 14],
    [6, 15],
  ];
  for (const [x, y] of pegs) {
    c.rect(x, y - 3, 1, 4, "w");
    c.set(x, y - 3, "R");
  }
  for (let k = 0; k < pegs.length - 1; k++) {
    const a = pegs[k] as readonly [number, number];
    const b = pegs[k + 1] as readonly [number, number];
    c.line(a[0], a[1] - 2, b[0], b[1] - 2, "R");
  }
  return c.def({ shadow: { box: [-2, 12, 12, 14], height: 14 } });
}

function lawTransitStop(): CueDef {
  const c = new Cue(4, 4);
  // A bench at the kerb, a new flag on its pole, a timetable case, a yellow "new" tag.
  c.rect(-3, 9, 9, 2, "w");
  c.rect(-3, 9, 9, 1, "k");
  for (const x of [-2, 4]) c.rect(x, 11, 1, 3, "i");
  c.rect(10, -9, 1, 23, "i");
  c.paste(7, -16, `
    ..RRR..
    .RcccR.
    RcbbbcR
    RcbcbcR
    RcbbbcR
    .RcccR.
    ..RRR..`);
  c.rect(11, -6, 6, 9, "c");
  c.rect(11, -6, 6, 2, "b");
  c.rect(16, -6, 1, 9, "C");
  for (const y of [-3, -1, 1]) c.rect(12, y, 4, 1, "C");
  c.rect(4, -5, 6, 3, "Y");
  c.rect(4, -5, 6, 1, "y");
  c.set(9, -6, "i");
  return c.def({ shadow: { box: [-3, 10, 17, 13], height: 26 } });
}

function lawClinicHours(): CueDef {
  const c = new Cue(2, 2);
  // A board on a post by the door: a green cross on its white head, a clock, the hours, a yellow strip for the late ones.
  c.rect(7, -2, 2, 17, "W");
  c.rect(0, -16, 16, 15, "c");
  c.rect(15, -16, 1, 15, "C");
  c.rect(0, -16, 16, 4, "n");
  c.rect(7, -15, 2, 2, "c");
  c.rect(6, -14, 4, 1, "c");
  c.paste(1, -11, `
    .CCC.
    C.c.C
    C.cCC
    C...C
    .CCC.`);
  for (const y of [-11, -9, -7]) c.rect(7, y, 7, 1, "C");
  c.rect(1, -5, 14, 3, "Y");
  c.rect(1, -5, 14, 1, "y");
  c.rect(3, -4, 10, 1, "W");
  return c.def({ shadow: { box: [7, 13, 9, 15], height: 16 } });
}

function lawHomesBoard(): CueDef {
  const c = new Cue(4, 4);
  // A tall board on two posts: the town's blue head, a row of new homes, lines.
  for (const x of [0, 15]) c.rect(x, -2, 2, 17, "W");
  c.rect(-3, -14, 22, 13, "c");
  c.rect(-3, -14, 22, 3, "b");
  c.rect(-3, -11, 22, 1, "B");
  for (const hx of [-1, 6, 13]) {
    c.rect(hx + 1, -10, 2, 1, "K");
    c.rect(hx, -9, 4, 1, "K");
    c.rect(hx, -8, 4, 3, "L");
    c.set(hx + 1, -7, "g");
    c.set(hx + 2, -6, "x");
  }
  c.rect(-1, -4, 15, 1, "C");
  c.rect(-3, -1, 22, 1, "C");
  cone(c, 8, 15);
  return c.def({ shadow: { box: [0, 12, 16, 14], height: 16 } });
}

function lawRentNotice(): CueDef {
  const c = new Cue(0, 0);
  // A notice board on a post by the door: a red head, two sheets pinned.
  c.rect(10, -2, 2, 17, "W");
  c.rect(3, -14, 15, 13, "k");
  c.rect(3, -14, 15, 1, "w");
  c.rect(17, -14, 1, 13, "W");
  c.rect(4, -13, 13, 3, "R");
  c.rect(4, -9, 7, 7, "c");
  c.rect(12, -9, 5, 6, "c");
  for (const y of [-7, -5, -3]) c.rect(5, y, 5, 1, "C");
  c.rect(13, -7, 3, 1, "C");
  c.rect(13, -5, 2, 1, "C");
  c.set(7, -9, "R");
  c.set(14, -9, "b");
  return c.def({ shadow: { box: [10, 13, 12, 15], height: 16 } });
}

function lawGrantOpen(): CueDef {
  const c = new Cue(2, 2);
  // Bunting over the door, an A-board chalked OPEN on the step, a bay tree in a pot.
  bunting(c, -2, 17, -14);
  c.rect(1, 2, 8, 12, "W");
  c.rect(2, 3, 6, 9, "x");
  c.rect(3, 4, 4, 1, "c");
  c.rect(3, 6, 1, 3, "c");
  c.rect(6, 6, 1, 3, "c");
  c.rect(3, 9, 4, 1, "c");
  c.rect(3, 6, 4, 1, "c");
  c.set(1, 14, "W");
  c.set(8, 14, "W");
  c.rect(11, 9, 5, 5, "v");
  c.rect(11, 9, 5, 1, "u");
  c.rect(12, 14, 3, 1, "U");
  c.rect(13, 4, 1, 5, "W");
  c.paste(10, -3, `
    .MnM.
    MnnnM
    nnmnn
    MnnnM
    .MnM.`);
  return c.def({ shadow: { box: [1, 12, 15, 14], height: 12 } });
}

function lawPlanters(): CueDef {
  const c = new Cue(4, 4);
  // Two timber planters in flower and a young tree between them.
  for (const x of [-3, 11]) {
    c.rect(x, 8, 9, 6, "w");
    c.rect(x, 8, 9, 1, "k");
    c.rect(x, 13, 9, 1, "W");
    c.rect(x + 4, 9, 1, 5, "W");
    for (let k = 0; k < 9; k++) {
      c.set(x + k, 7, k % 2 === 0 ? "n" : "N");
      c.set(x + k, 6 - (k % 3 === 0 ? 1 : 0), ["R", "4", "Y", "6", "c"][(k + x + 10) % 5] as string);
    }
  }
  youngTree(c, 8, 15);
  return c.def({ shadow: { box: [-3, 11, 19, 14], height: 8 } });
}

// ---------------------------------------------------------------------------
// Disasters you can see in the street (M6 checklist, "The player's impact",
// item 3): a sinkhole's road through its story, and the marks a flood leaves
// on the homes it reached. The engine names the cue (`TownScarView.cue`); the
// street's dress pass names the flood's (one per damaged home, on its
// doorstep), and the homes the displaced left stand boarded (the plot state).
//
//   sinkhole (road):  sinkhole_open (the road fallen into a pit, its crust
//     broken, a pipe in the far wall, barriers behind and tape in front, a
//     hazard sign) · sinkhole_works (steel road plates over most of it, a
//     small digger at its edge, cones) · sinkhole_filled (an irregular patch
//     of fresh concrete over the same galleries, the road cracked round it) ·
//     sinkhole_road (a new square of road on firm ground, clean seams)
//   flood (doorstep): flood_sandbags (a wall of sandbags across the door, a
//     muddy puddle) · flood_tidemark (the tide line on the wall, a ruined
//     carpet rolled out front) · flood_skip (a skip of sodden carpet, a
//     mattress and a chair) · flood_boarded (a ply sheet over the door, a
//     notice on it)
//   storm (doorstep): storm_slates (slates blown off the roof broken on the
//     step, a branch torn down across it) · storm_tarp (a blue tarpaulin
//     roped over the roof's edge above the door, weighted at its foot)
//   fire (doorstep):  fire_scorched (the wall above the door blackened by
//     smoke, the door charred) · fire_fenced (a mesh fence panel on its
//     blocks across the burnt doorway, a danger sign)

/** The pit's shape: inside an irregular ellipse round (8, 7), 1 at its edge, 0 at its middle; > 1 outside. */
function pit(x: number, y: number, rx: number, ry: number): number {
  return ((x - 8) / rx) ** 2 + ((y - 7) / ry) ** 2 + ((x * 7 + y * 13) % 5) * 0.04;
}

/** The hole: its far wall's layers (asphalt, soil, rock), dark depths, water at the bottom, broken crust round it. */
function hole(c: Cue, rx: number, ry: number, plated = false) {
  for (let y = -1; y < 16; y++) {
    for (let x = -12; x < 29; x++) {
      const d = pit(x, y, rx, ry);
      if (d < 1) {
        // The far wall shows its layers near the top of the pit.
        const top = y - 7 + Math.sqrt(Math.max(0, 1 - ((x - 8) / rx) ** 2)) * ry;
        c.set(x, y, top < 1.2 ? "Z" : top < 2.6 ? "U" : plated ? "O" : top < 3.6 ? "T" : d < 0.1 ? "_" : d < 0.22 ? "^" : d < 0.55 ? "O" : "x");
      } else if (d < 1.25) c.set(x, y, (x + y) % 3 === 0 ? "d" : "Z");
    }
  }
  // Slabs of the road's crust tipped into the pit, and the broken pipe in the far wall.
  c.paste(-2, 3, `
    zZZ.
    .zZZ
    ..zZ`);
  c.paste(14, 6, `
    .zzZ
    zZZ.
    ZZ..`);
  if (!plated) {
    c.rect(5, 3, 5, 2, "i");
    c.rect(5, 3, 5, 1, "I");
    c.rect(10, 3, 1, 2, "O");
    c.set(10, 5, "^");
  }
  // Cracks running off into the road.
  c.line(-10, 2, -13, 0, "x");
  c.line(26, 12, 28, 14, "x");
  c.line(20, 1, 23, -1, "x");
}

/** A road works sign on its legs, the sign's foot at (x, y). */
function sign(c: Cue, x: number, y: number) {
  c.paste(x - 4, y - 12, `
    ....A....
    ...AAA...
    ...AcA...
    ..AcxcA..
    ..AcxcA..
    .AcccccA.
    .AccxccA.
    AAAAAAAAA
    ....i....
    ...i.i...
    ..i...i..
    .i.....i.`);
}

function sinkholeOpen(): CueDef {
  const c = new Cue(15, 15);
  hole(c, 15, 6.5);
  // Barriers behind it, tape round the front on two pins, a sign at the side.
  barrier(c, -10, -4, 13);
  barrier(c, 6, -5, 14);
  for (const x of [-13, 29]) {
    c.rect(x, 7, 1, 9, "i");
    c.set(x, 6, "I");
  }
  tape(c, -13, 8, -10, -2);
  tape(c, 29, 8, 19, -3);
  tape(c, -13, 14, 29, 14);
  tape(c, -13, 15, 29, 15);
  sign(c, 24, 15);
  return c.def({ shadow: { box: [-13, -2, 29, 15], height: 6 } });
}

/** A small yellow digger facing left, its tracks' foot at (x, y), its bucket down at its left. */
function digger(c: Cue, x: number, y: number) {
  c.rect(x, y - 3, 13, 3, "x");
  c.rect(x + 1, y - 4, 11, 1, "I");
  for (let k = x + 1; k < x + 12; k += 4) c.set(k + 1, y - 2, "i");
  c.rect(x + 2, y - 9, 10, 5, "Y");
  c.rect(x + 2, y - 9, 10, 1, "j");
  c.rect(x + 2, y - 5, 10, 1, "y");
  c.rect(x + 9, y - 10, 4, 5, "y");
  // The cab, glazed.
  c.rect(x + 3, y - 15, 6, 6, "Y");
  c.rect(x + 4, y - 14, 4, 4, "g");
  // The boom out to the left and the arm down into the hole, the bucket at its end.
  c.line(x + 3, y - 8, x - 3, y - 14, "Y");
  c.line(x + 3, y - 7, x - 3, y - 13, "y");
  c.line(x - 3, y - 14, x - 6, y - 6, "Y");
  c.line(x - 4, y - 14, x - 7, y - 6, "y");
  c.rect(x - 9, y - 6, 5, 3, "i");
  c.rect(x - 9, y - 6, 5, 1, "I");
}

function sinkholeWorks(): CueDef {
  const c = new Cue(15, 15);
  hole(c, 15, 6.5, true);
  // Steel road plates over most of the pit, bolted, the gap at the digger's end still open.
  for (const [px, py] of [
    [-11, 1],
    [-1, 0],
    [-6, 7],
    [4, 7],
  ] as const) {
    c.rect(px, py, 10, 7, "I");
    c.rect(px, py + 6, 10, 1, "i");
    c.rect(px + 9, py, 1, 7, "i");
    for (const [bx, by] of [
      [1, 2],
      [7, 2],
      [1, 5],
      [7, 5],
    ] as const) c.set(px + bx, py + by, "x");
  }
  barrier(c, -10, -5, 24);
  digger(c, 17, 13);
  for (const [x, y] of [
    [-12, 15],
    [-4, 15],
    [4, 15],
  ] as const) cone(c, x, y);
  return c.def({ shadow: { box: [-13, -3, 29, 15], height: 12 } });
}

function sinkholeFilled(): CueDef {
  const c = new Cue(15, 15);
  // An irregular slab of fresh concrete over the hole, a darker sealed edge, the road cracked round it where it settled.
  for (let y = -1; y < 16; y++) {
    for (let x = -12; x < 29; x++) {
      const d = pit(x, y, 14, 6.2);
      if (d < 0.82) c.set(x, y, (x * 3 + y * 5) % 11 === 0 ? "P" : "q");
      else if (d < 1) c.set(x, y, "Q");
    }
  }
  for (const [x0, y0, x1, y1] of [
    [-12, 4, -14, 3],
    [-10, 12, -12, 14],
    [26, 2, 28, 0],
    [26, 12, 28, 13],
  ] as const) c.line(x0, y0, x1, y1, "x");
  // The new manhole cover over the shored shaft.
  c.rect(6, 5, 5, 4, "i");
  c.rect(6, 5, 5, 1, "I");
  c.set(8, 7, "x");
  return c.def();
}

function sinkholeRoad(): CueDef {
  const c = new Cue(15, 15);
  // A square of new road: smooth fresh tarmac, sealed seams, a few chips catching the light, square edges.
  c.rect(-13, -2, 43, 18, "z");
  c.rect(-12, -1, 41, 16, "Z");
  for (let k = 0; k < 24; k++) c.set(-11 + ((k * 17) % 39), ((k * 7) % 15) - 1, "d");
  c.rect(-12, -1, 41, 1, "z");
  return c.def();
}

function floodSandbags(): CueDef {
  const c = new Cue(2, 2);
  // A little muddy water still lying in front of the step.
  for (let y = 9; y < 15; y++) for (let x = 2; x < 15; x++) if (((x - 8) / 6.5) ** 2 + ((y - 12) / 3) ** 2 + ((x * 5 + y * 3) % 4) * 0.06 < 1) c.set(x, y, (x * 3 + y) % 7 === 0 ? "u" : "~");
  // Two rows of plump hessian sandbags across the door, the upper row set back and staggered.
  const bag = (x: number, y: number) =>
    c.paste(x, y, `
      .FFFF.
      FffffS
      fffffS
      .SSSS.`);
  for (const x of [1, 6, 11]) bag(x - 1, 0);
  for (const x of [-1, 4, 9, 14]) bag(x - 1, 3);
  return c.def();
}

function floodTidemark(): CueDef {
  const c = new Cue(2, 2);
  // The wall stained to the height the water reached, its tide line ragged, the door's foot with it.
  for (let x = -2; x < 18; x++) {
    const top = -7 + ((x * 5) % 3 === 0 ? 1 : 0);
    c.set(x, top, "U");
    for (let y = top + 1; y < 0; y++) c.set(x, y, (x + y) % 4 === 0 ? "U" : "u");
  }
  // A sodden carpet rolled out in front, and a ruined armchair.
  c.rect(-1, 6, 12, 4, "8");
  c.rect(-1, 6, 12, 1, "7");
  c.rect(-1, 9, 12, 1, "9");
  for (const x of [2, 6, 9]) c.set(x, 7, "u");
  c.rect(11, 9, 6, 5, "v");
  c.rect(11, 9, 6, 1, "r");
  c.rect(11, 8, 1, 6, "u");
  c.rect(16, 8, 1, 6, "u");
  c.rect(12, 14, 4, 1, "U");
  return c.def();
}

function floodSkip(): CueDef {
  const c = new Cue(3, 3);
  // A skip by the door, full of a household's wet things: carpet, a mattress on end, a chair's legs.
  c.rect(-1, 6, 18, 7, "a");
  c.rect(-2, 6, 20, 1, "r");
  c.rect(-1, 12, 18, 1, "A");
  c.rect(16, 6, 1, 7, "A");
  c.rect(2, 8, 2, 3, "A");
  c.rect(12, 8, 2, 3, "A");
  c.rect(0, 13, 16, 1, "o");
  c.rect(1, -3, 5, 9, "c");
  c.rect(1, -3, 5, 1, "C");
  c.set(3, 0, "u");
  c.set(4, 2, "u");
  c.rect(6, 3, 6, 3, "8");
  c.rect(6, 3, 6, 1, "7");
  c.line(12, 5, 15, 0, "w");
  c.line(14, 5, 17, 1, "w");
  c.rect(12, 1, 4, 2, "k");
  return c.def();
}

function floodBoarded(): CueDef {
  const c = new Cue(0, 0);
  // A ply sheet over the door, screwed at its corners, a notice taped to it; on the step, a bag of rubbish.
  c.rect(3, -14, 10, 16, "k");
  c.rect(3, -14, 10, 1, "w");
  c.rect(12, -14, 1, 16, "W");
  for (const [x, y] of [
    [4, -13],
    [11, -13],
    [4, 0],
    [11, 0],
  ] as const) c.set(x, y, "x");
  c.rect(6, -9, 4, 5, "c");
  c.rect(6, -9, 4, 1, "R");
  c.rect(7, -7, 2, 1, "C");
  c.rect(1, 9, 5, 5, "O");
  c.set(3, 8, "O");
  c.rect(1, 9, 2, 1, "o");
  return c.def();
}

function stormSlates(): CueDef {
  const c = new Cue(3, 3);
  // A branch torn down across the step, still in leaf.
  c.line(-3, 13, 17, 8, "W");
  c.line(-3, 14, 17, 9, "w");
  c.line(3, 11, 1, 6, "W");
  c.line(10, 10, 13, 4, "W");
  c.line(14, 8, 18, 5, "W");
  for (const [x, y] of [
    [1, 5],
    [13, 3],
    [16, 3],
    [0, 10],
  ] as const)
    c.paste(x - 2, y - 1, `
      .NM.
      MNnM
      .MN.`);
  // Slates blown off the roof, broken on the pavement.
  for (const [x, y] of [
    [2, 3],
    [8, 1],
    [6, 14],
    [12, 13],
  ] as const) {
    c.rect(x, y, 4, 1, "e");
    c.set(x + 1, y + 1, "E");
    c.set(x + 2, y + 1, "x");
  }
  return c.def();
}

function stormTarp(): CueDef {
  const c = new Cue(2, 2);
  // A blue tarpaulin roped over the roof's edge above the door, its folds and a torn corner flapping.
  c.rect(-1, -16, 18, 9, "b");
  for (const x of [2, 7, 12]) c.rect(x, -16, 1, 9, "B");
  c.rect(-1, -16, 18, 1, "l");
  c.set(16, -8, ".");
  c.set(15, -8, "l");
  // Ropes from its eyelets down to the weights on the step: a block and a tyre.
  c.line(0, -8, 1, 10, "x");
  c.line(16, -8, 14, 10, "x");
  c.rect(-1, 10, 4, 4, "s");
  c.rect(-1, 10, 4, 1, "t");
  c.rect(12, 10, 5, 4, "O");
  c.rect(13, 11, 3, 2, "o");
  // Slates stacked by the door to go back up.
  c.rect(5, 11, 6, 3, "e");
  c.rect(5, 11, 6, 1, "E");
  return c.def();
}

function fireScorched(): CueDef {
  const c = new Cue(1, 1);
  // Smoke has blackened the wall above the door in a plume that widens as it rises.
  for (let y = -16; y < -2; y++) {
    const half = 3 + Math.floor((-y - 2) / 3);
    for (let x = 8 - half; x <= 8 + half; x++) {
      const edge = x === 8 - half || x === 8 + half;
      c.set(x, y, edge ? "o" : (x * 3 + y) % 5 === 0 ? "x" : "O");
    }
  }
  // The door burnt through, a few embers still glowing at its foot, charred timber on the step.
  c.rect(4, -3, 8, 14, "O");
  c.rect(5, -2, 6, 12, "o");
  for (const [x, y] of [
    [6, 8],
    [9, 9],
    [7, 10],
  ] as const) c.set(x, y, "R");
  c.set(8, 9, "H");
  c.rect(0, 12, 7, 2, "O");
  c.rect(9, 13, 7, 1, "W");
  c.set(10, 12, "O");
  return c.def();
}

function fireFenced(): CueDef {
  const c = new Cue(3, 3);
  // The burnt doorway behind, dark.
  c.rect(4, -12, 8, 14, "O");
  // A mesh fence panel across it on two concrete blocks, a danger sign wired to it.
  c.rect(-2, -8, 20, 1, "i");
  c.rect(-2, 8, 20, 1, "i");
  c.rect(-2, -8, 1, 17, "i");
  c.rect(17, -8, 1, 17, "i");
  for (let y = -7; y < 8; y++) for (let x = -1; x < 17; x++) if ((x + y) % 3 === 0) c.set(x, y, "I");
  c.rect(-3, 9, 5, 3, "s");
  c.rect(14, 9, 5, 3, "s");
  c.rect(-3, 9, 5, 1, "t");
  c.rect(14, 9, 5, 1, "t");
  c.rect(5, -4, 6, 5, "Y");
  c.rect(5, -4, 6, 1, "R");
  c.rect(7, -2, 2, 2, "x");
  return c.def();
}

/**
 * Every cue the kit draws, by the name content uses (`faults.jsonc` `cue`);
 * the prop is `cue_<name>`. Variants: the cues with a van have a second,
 * mirrored look (the van on the other side), which the street picks to keep
 * the van off a house front.
 */
export function faultCueProps(): Record<string, readonly CueDef[]> {
  const cues: Record<string, readonly CueDef[]> = {
    lamp_dark: [lampDark()],
    lamp_van: [lampVan(false), lampVan(true)],
    lamp_new: [lampNew()],
    drain_flooded: [drainFlooded()],
    drain_cones: [drainCones()],
    drain_new: [drainNew()],
    pothole: [pothole()],
    road_cones: [roadCones()],
    tarmac_new: [tarmacNew()],
    shelter_taped: [shelterTaped()],
    shelter_van: [shelterVan(false), shelterVan(true)],
    shelter_new: [shelterNew()],
    swing_taped: [swingTaped()],
    swing_van: [swingVan(false), swingVan(true)],
    swing_new: [swingNew()],
    fault_open: [faultOpen()],
    fault_repairing: [faultRepairing()],
    fault_new: [faultNew()],
    sinkhole_open: [sinkholeOpen()],
    sinkhole_works: [sinkholeWorks()],
    sinkhole_filled: [sinkholeFilled()],
    sinkhole_road: [sinkholeRoad()],
    flood_sandbags: [floodSandbags()],
    flood_tidemark: [floodTidemark()],
    flood_skip: [floodSkip()],
    flood_boarded: [floodBoarded()],
    storm_slates: [stormSlates()],
    storm_tarp: [stormTarp()],
    fire_scorched: [fireScorched()],
    fire_fenced: [fireFenced()],
    law_works_approved: [lawWorksApproved()],
    law_works_site: [lawWorksSite()],
    law_works_open: [lawWorksOpen()],
    law_works_stalled: [lawWorksStalled()],
    law_works_abandoned: [lawWorksAbandoned()],
    law_homes_board: [lawHomesBoard()],
    law_rent_notice: [lawRentNotice()],
    law_grant_open: [lawGrantOpen()],
    law_planters: [lawPlanters()],
    law_transit_stop: [lawTransitStop()],
    law_clinic_hours: [lawClinicHours()],
  };
  return Object.fromEntries(Object.entries(cues).map(([k, v]) => [`cue_${k}`, v]));
}

/** The cue names drawn (without the `cue_` prefix). */
export const FAULT_CUES: readonly string[] = Object.keys(faultCueProps()).map((k) => k.slice(4));
/** The disasters' cues: a sinkhole's road through its story (the engine names it), and a flood's marks on a home's doorstep (the street's dress pass names them, in this order by the home's rank). */
export const SINKHOLE_CUES = ["sinkhole_open", "sinkhole_works", "sinkhole_filled", "sinkhole_road"] as const;
export const FLOOD_CUES = ["flood_skip", "flood_sandbags", "flood_tidemark", "flood_boarded"] as const;
/** A storm's and a fire's marks on a doorstep (their own, with the flood's skip and boarded door between them). */
export const STORM_CUES = ["storm_slates", "storm_tarp"] as const;
export const FIRE_CUES = ["fire_scorched", "fire_fenced"] as const;
/** The laws' marks (the engine names each: mandate-protocol `LAW_CUES`); the works' four follow a project's stage. */
export const LAW_CUES = ["law_works_approved", "law_works_site", "law_works_open", "law_works_stalled", "law_works_abandoned", "law_homes_board", "law_rent_notice", "law_grant_open", "law_planters", "law_transit_stop", "law_clinic_hours"] as const;
export const WORKS_STAGE_CUES = ["law_works_approved", "law_works_site", "law_works_open", "law_works_stalled", "law_works_abandoned"] as const;
/** The stand-ins for a cue with no drawing, by status. */
export const FALLBACK_CUES = { open: "fault_open", repairing: "fault_repairing", fixed: "fault_new" } as const;
