// Mandate's master palette (decision D3; PIXEL_ART_TOOL.md §6): our own, at
// most 128 colours, designed in OKLCH and frozen to hex. Anchors:
//   - the darkest neutral is the app's --bg (#11131a); --surface and --border
//     are the asphalt family's darks;
//   - warm lights come from the --accent gold (#e8b44c);
//   - the logo flag (#eb6834) is the signage accent, and the three party
//     colours (#2a78d6, #eb6834, #1baf7a) are ramps for posters and awnings;
//   - skin ramps are anchored on the Monk Skin Tone scale (CC BY 4.0),
//     spanning it from MST 1 to MST 10, shadows leaning red, not grey;
//   - everything else is hue-shifted: shadows cooler, highlights warmer.
// Never pure black or white.
import { buildPalette, type PaletteSpec, type RampSpec } from "../../src/core/palette";

const INK = "#11131a";
/** Outline colours (D2), shared so the outlines of a crowd read as one family: cool, warm, foliage, and a softer one for light skin. */
export const LINES = { cool: "#181b2a", warm: "#26181a", green: "#11251b", skin: "#3e2722" } as const;
/**
 * Softer outlines for people (round 2: the owner found the figures "a little
 * too 3d ish"): a lighter line per material family, so the outline reads as
 * an edge, not a heavy sticker border. Light skin gets a mid-brown contrast
 * tone, so a pale face never reads as a blank mask. Materials darker than
 * their soft line keep the hard line (see characters.ts).
 */
export const SOFT_LINES = { cool: "#272b44", warm: "#3a2724", green: "#1d3829", skin: "#7d5546" } as const;

/** World ramps: ground, materials, foliage, lights. No outline (tiles and buildings have none, D2) unless props use them. */
const WORLD: RampSpec[] = [
  { name: "ink", anchor: "#2f3446", fixed: [INK, "#1a1d27", "#2f3446"], darker: 0, lighter: 0, line: INK },
  { name: "asphalt", anchor: "#4a4f63", darker: 1, lighter: 1, dL: 0.07, shift: 6, line: LINES.cool },
  { name: "paving", anchor: "#aaa293", darker: 2, lighter: 1, dL: [0.08, 0.1], shift: 10, line: LINES.warm },
  { name: "stone", anchor: "#d5c6a4", darker: 2, lighter: 1, dL: [0.08, 0.1], shift: 12, line: LINES.warm },
  { name: "grass", anchor: "#5e9646", darker: 2, lighter: 1, dL: 0.08, shift: 14, line: LINES.green },
  { name: "foliage", anchor: "#3e7c46", darker: 2, lighter: 1, dL: 0.09, shift: 16, line: LINES.green },
  { name: "wood", anchor: "#7d5537", darker: 1, lighter: 1, dL: 0.1, shift: 12, line: LINES.warm },
  { name: "brick", anchor: "#a64b3a", darker: 2, lighter: 1, dL: [0.08, 0.09], shift: 10, line: LINES.warm },
  { name: "render", anchor: "#e2d2af", darker: 2, lighter: 1, dL: [0.07, 0.08], shift: 14, line: LINES.warm },
  { name: "slate", anchor: "#56607e", darker: 2, lighter: 1, dL: 0.08, shift: 8, line: LINES.cool },
  { name: "terracotta", anchor: "#b9603f", darker: 2, lighter: 1, dL: 0.08, shift: 12, line: LINES.warm },
  { name: "glass", anchor: "#5e7f9c", darker: 1, lighter: 2, dL: 0.1, shift: 10, line: LINES.cool },
  { name: "iron", anchor: "#3d4458", darker: 0, lighter: 1, dL: 0.12, shift: 8, line: LINES.cool },
  { name: "water", anchor: "#3d79b8", darker: 1, lighter: 1, dL: 0.1, shift: 10, line: LINES.cool },
  { name: "earth", anchor: "#8d7150", darker: 0, lighter: 1, dL: 0.08, shift: 10, line: LINES.warm },
  { name: "field", anchor: "#b39b56", darker: 0, lighter: 1, dL: 0.08, shift: 12, line: LINES.warm },
  // Light: the accent gold, warmer and paler toward the core of a lit window.
  { name: "lamp", anchor: "#e8b44c", darker: 1, lighter: 2, dL: [0.1, 0.12], shift: 10, coolHue: 40, warmHue: 95, chromaLight: 0.6, line: LINES.warm },
  { name: "chalk", anchor: "#ece5d6", fixed: ["#cfc8bb", "#ece5d6"], darker: 0, lighter: 0, line: LINES.cool },
  // Signage and party colours (posters, awnings, flags).
  { name: "flag", anchor: "#eb6834", darker: 1, lighter: 1, dL: 0.1, shift: 10, line: LINES.warm },
  { name: "party_blue", anchor: "#2a78d6", darker: 1, lighter: 1, dL: 0.1, shift: 8, line: LINES.cool },
  { name: "party_green", anchor: "#1baf7a", darker: 1, lighter: 1, dL: 0.1, shift: 8, line: LINES.green },
];

/**
 * Skins, light to deep, spanning the Monk Skin Tone scale. Round 10 (owner,
 * 2026-12-26: people "more distinct and charming"): each is the scale's tone
 * as it looks lit by the street's warm daylight. Laid on flat, the scale's own
 * swatches lost the face at both ends: MST 1 read as chalk, and MST 10 as a
 * silhouette, the same near-black as its own eyes and hair.
 */
export const SKIN_ANCHORS = ["#f8dcc8", "#edc49b", "#d6a272", "#ab744b", "#7e4f37", "#5f3928"] as const;

/** Each skin's one shade: warm, and never so saturated that it reads as a colour of its own. The four deeper ones are
    colours the palette already has (blonde's shade, wood, wood's shade, the warm line). */
const SKIN_SHADES = ["#e6b69c", "#d29a70", "#b48351", "#7d5537", "#5f3928", "#3e2722"] as const;
const SKIN: RampSpec[] = SKIN_ANCHORS.map((anchor, i) => ({
  name: `skin${i + 1}`,
  anchor,
  // Flat people (round 2): one base and one shadow per skin, no highlight step.
  fixed: [SKIN_SHADES[i] as string, anchor],
  darker: 1,
  lighter: 0,
  line: i < 4 ? LINES.skin : LINES.warm,
}));

/** Hair: black, dark brown, brown, auburn, blonde, grey, ginger, white. */
export const HAIR_NAMES = ["black", "dark_brown", "brown", "auburn", "blonde", "grey", "ginger", "white"] as const;
/** Ginger adds one colour between brick and terracotta; white hair is a cool white, so it parts from the palest skins. */
const HAIR_FIXED: Readonly<Record<number, readonly string[]>> = { 6: ["#94472a", "#cc6a35", "#c58359"], 7: ["#b4bcc6", "#e4e8ea", "#ece5d6"] };
const HAIR: RampSpec[] = (["#2a2322", "#4b3427", "#73502f", "#94472a", "#cfa65f", "#a9a7a6", "#cc6a35", "#e4e8ea"] as const).map((anchor, i) => ({
  name: `hair_${HAIR_NAMES[i]}`,
  anchor,
  ...(HAIR_FIXED[i] ? { fixed: HAIR_FIXED[i] } : {}),
  darker: 1,
  lighter: 1,
  dL: i === 0 ? [0.04, 0.12] : 0.1,
  shift: 14,
  line: LINES.warm,
}));

/** Cloth: what outfits are recoloured from. */
export const CLOTH_NAMES = ["navy", "charcoal", "teal", "sky", "red", "mustard", "green", "plum", "shirt", "denim"] as const;
const CLOTH_ANCHORS: Record<(typeof CLOTH_NAMES)[number], string> = {
  navy: "#2f3d68",
  charcoal: "#4a4f63",
  teal: "#3c8f89",
  sky: "#6596cc",
  red: "#b8473e",
  mustard: "#d0a03c",
  green: "#4f8b4c",
  plum: "#7b4b80",
  shirt: "#cfc8bb",
  denim: "#4d6d9e",
};
const COOL_CLOTH = new Set<string>(["navy", "charcoal", "teal", "sky", "green", "plum", "denim", "shirt"]);
// Charcoal shares the asphalt ramp and shirt white the chalk greys (one palette: materials double as cloth).
const FIXED_CLOTH: Partial<Record<(typeof CLOTH_NAMES)[number], readonly string[]>> = { charcoal: ["#393c4d", "#4a4f63", "#606273"], shirt: ["#aaa293", "#cfc8bb", "#ece5d6"] };
const CLOTH: RampSpec[] = CLOTH_NAMES.map((n) => ({ name: `cloth_${n}`, anchor: CLOTH_ANCHORS[n], ...(FIXED_CLOTH[n] ? { fixed: FIXED_CLOTH[n] } : {}), darker: 1, lighter: 1, dL: n === "navy" || n === "charcoal" ? [0.07, 0.11] : 0.1, shift: 12, line: COOL_CLOTH.has(n) ? LINES.cool : LINES.warm }));

/** The soft outline colours as one-colour ramps (so the outline lint knows them as lines). */
const SOFT: RampSpec[] = Object.entries(SOFT_LINES).map(([k, hex]) => ({ name: `line_${k}`, anchor: hex, fixed: [hex], darker: 0, lighter: 0, line: false }));

/** Warm cheeks on light skins (round 10); the deeper skins take the warm reds the palette has. */
const FACE: RampSpec[] = [{ name: "blush", anchor: "#f0aa94", fixed: ["#f0aa94"], darker: 0, lighter: 0, line: LINES.skin }];

/**
 * Round 4 (D11, palette headroom for town layout v2): ramps whose steps nearly
 * duplicate colours already in the palette reuse them instead of adding their
 * own, below these Oklab ΔE limits (the palette's own limit is 0.012). Every
 * merge here is below 0.031, a step most viewers cannot tell apart at 1×; the
 * ramps keep their names, so no part or kit changes. Before: 124 colours;
 * after: see PIXEL_ART_TOOL.md, "Round 4".
 *   - foliage's shade → grass's base, glass's shade → slate's light, earth → wood's light and stone's base
 *     (each ΔE 0.016–0.018);
 *   - grey hair → the warm greys of paving and chalk (ΔE 0.018–0.026);
 *   - mustard cloth → blonde hair's ramp (ΔE 0.025–0.030);
 *   - sky cloth's base → water's light (ΔE 0.018).
 */
export const RAMP_MERGES: Readonly<Record<string, number>> = {
  foliage: 0.017,
  glass: 0.017,
  earth: 0.019,
  hair_grey: 0.027,
  cloth_mustard: 0.031,
  cloth_sky: 0.019,
};

export const PALETTE_SPEC: PaletteSpec = {
  // Skins after hair and cloth: a colour they share keeps the hair's or the cloth's own outline.
  ramps: [...WORLD, ...HAIR, ...CLOTH, ...SKIN, ...SOFT, ...FACE].map((r) => (RAMP_MERGES[r.name] !== undefined ? { ...r, merge: RAMP_MERGES[r.name] as number } : r)),
  merge: 0.012,
  lineMerge: 0.05,
};

export const buildMandatePalette = () => buildPalette(PALETTE_SPEC);
