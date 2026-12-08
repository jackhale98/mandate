// Review sheet for the disasters' cues (M6 checklist, "Disasters you can see
// in the street"). Run from tools/pixelkit:
//   node --import ./bin/hooks.mjs art/mandate/disasterSheets.ts [--out DIR]
// Writes disasters.png: each sinkhole cue on a patch of road between
// pavements, and each flood cue on a doorstep under a terrace's wall, by
// day and at night, at 3×. With `--laws`, writes laws.png instead: the
// laws' marks (M6 checklist, item 3), the works' and planters' on grass, the
// rest on a doorstep.
import { mkdirSync, writeFileSync } from "node:fs";
import path from "node:path";
import { hexToRgb } from "../../src/core/color";
import { blank, blit, type Indexed } from "../../src/core/image";
import { encodePng, type Rgba } from "../../src/node/png";
import { FIRE_CUES, FLOOD_CUES, LAW_CUES, SINKHOLE_CUES, STORM_CUES } from "./faultCues";
import { buildPack } from "./pack";
import { groundTile } from "./tiles";
import { worksLegend } from "./worksParts";

const args = process.argv.slice(2);
const outIdx = args.indexOf("--out");
const laws = args.includes("--laws");
const out = path.resolve(outIdx >= 0 ? (args[outIdx + 1] as string) : "target/pixelkit/disasters");
mkdirSync(out, { recursive: true });

const pack = buildPack();
const rgb = pack.palette.colors.map(hexToRgb);
const T = 16;
const COLS = 5;
const ROWS = 5;
const SCALE = 3;
const night = pack.lighting.entries[Math.floor(1290 / pack.lighting.stepMinutes) % pack.lighting.entries.length];

/** One scene: rows of ground, the cue on the middle column of its row. */
function scene(rows: string[], prop: string, row: number): { img: Indexed; lit: Indexed } {
  const top = T * 2;
  const img = blank(COLS * T, ROWS * T + top);
  const lit = blank(img.w, img.h);
  const L = worksLegend(pack.palette);
  rows.forEach((t, y) => {
    for (let x = 0; x < COLS; x++) {
      if (t !== "wall") blit(img, groundTile(pack.tiles, t, 255, (x * 3 + y) & 7), x * T, top + y * T);
      else
        for (let yy = -2 * T; yy < T; yy++)
          for (let xx = 0; xx < T; xx++) {
            const door = x === 2 && yy >= 2 && xx >= 4 && xx < 12;
            img.px[(top + y * T + yy) * img.w + x * T + xx] = (door ? L.W : (yy & 3) === 3 ? L.X : L.K) as number;
          }
    }
  });
  const b = pack.props[prop]?.[0];
  if (!b) throw new Error(`no prop ${prop}`);
  blit(img, b.albedo, 2 * T - b.ax, top + row * T - b.ay);
  if (b.emissive) blit(lit, b.emissive, 2 * T - b.ax, top + row * T - b.ay);
  return { img, lit };
}

const ON_GREEN = new Set(["law_works_approved", "law_works_site", "law_works_open", "law_works_stalled", "law_works_abandoned", "law_planters"]);
const scenes = laws
  ? LAW_CUES.map((c) => (ON_GREEN.has(c) ? scene(["pavement", "grass", "grass", "grass", "pavement"], `cue_${c}`, 2) : scene(["wall", "pavement", "pavement", "road", "road"], `cue_${c}`, 1)))
  : [
  ...SINKHOLE_CUES.map((c) => scene(["pavement", "road", "road", "road", "pavement"], `cue_${c}`, 2)),
  ...[...FLOOD_CUES, ...STORM_CUES, ...FIRE_CUES].map((c) => scene(["wall", "pavement", "pavement", "road", "road"], `cue_${c}`, 1)),
    ];
const W = scenes[0]?.img.w ?? 0;
const H = scenes[0]?.img.h ?? 0;
const sheet: Rgba = { w: (W * SCALE + 8) * scenes.length, h: (H * SCALE + 8) * 2, data: new Uint8Array((W * SCALE + 8) * scenes.length * (H * SCALE + 8) * 2 * 4) };
scenes.forEach((s, i) => {
  for (const dark of [false, true]) {
    const m = dark && night ? night.mul : ([255, 255, 255] as const);
    const ox = i * (W * SCALE + 8) + 4;
    const oy = (dark ? H * SCALE + 8 : 0) + 4;
    for (let y = 0; y < H; y++)
      for (let x = 0; x < W; x++) {
        const k = s.img.px[y * W + x] as number;
        if (!k) continue;
        const c = rgb[k] as readonly number[];
        const l = (s.lit.px[y * W + x] as number) > 0;
        for (let dy = 0; dy < SCALE; dy++)
          for (let dx = 0; dx < SCALE; dx++) {
            const o = ((oy + y * SCALE + dy) * sheet.w + ox + x * SCALE + dx) * 4;
            for (let j = 0; j < 3; j++) sheet.data[o + j] = l ? (c[j] as number) : Math.round(((c[j] as number) * (m[j] as number)) / 255);
            sheet.data[o + 3] = 255;
          }
      }
  }
});
const file = path.join(out, laws ? "laws.png" : "disasters.png");
writeFileSync(file, encodePng(sheet));
console.log(`wrote ${file} (${sheet.w}×${sheet.h})`);
