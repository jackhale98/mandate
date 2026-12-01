// Where a room's labels go (M6 checklist, "Interiors: crowded rooms on a phone"). A crowded room (a dozen
// people in the party office) on a 390 px phone has no space for everyone's name, so:
//
// - Each person shows a small icon over their head, of two kinds that differ in shape, not only colour
//   (`iconKind`): a quiet plain dot for anyone, and the "!" (the accent bubble) for someone with something
//   for the player (the engine's `has_news`: the street tag's "!" marker). The icon is a button with a 44 px
//   hit area (./interior.css); its accessible name says who and what the icon means, as the full tag's does.
// - The full name shows for whoever the player stands by, those within about two tiles of the player, and
//   the person the player is walking up to (a tap on someone anywhere names them); on a desktop, hover
//   names an icon too (CSS).
// - Hotspots are few and always named: placed first, and nothing else is placed over a hotspot's name.
// - Nothing overlaps a name: a name that would is lifted clear, or shown as the icon; an icon with no room
//   left is not shown (the figure is still tapped, and the room's List names everyone, DEC-051).
//
// Pure (screen boxes in, placements out), so it is unit-tested; ./interiorView measures and applies it.

/** A label's box, CSS px in the view. */
export interface Box {
  x: number;
  y: number;
  w: number;
  h: number;
}

export interface Size {
  w: number;
  h: number;
}

/**
 * Someone's icon: `alert`, the "!" bubble, for someone with something for the player (the street tag's `news`
 * marker); `dot`, a small plain dot, for anyone else (someone to talk to). A room where everyone wanted
 * attention would read as one where nobody does.
 */
export type IconKind = "dot" | "alert";

/** The icon for a tag's marker (../hub/hubView `PersonMarker`; none is `talk`). */
export const iconKind = (marker?: string): IconKind => (marker === "news" ? "alert" : "dot");

/**
 * The icons' sizes (CSS px, ./interior.css `.interior-tag-icon`): narrower than a tile, so neighbours' icons fit
 * side by side. The dot is round and small; the "!" a wider bubble.
 */
export const ICONS: Readonly<Record<IconKind, Size>> = { dot: { w: 6, h: 6 }, alert: { w: 14, h: 12 } };

/** The CSS px per art pixel `ICONS` are sized for; a room drawn bigger grows them (`iconSizes`). */
const ICON_BASE = 1.5;
/** Icons grow with the room up to this factor (on a desktop the room is far bigger; a label need not be). */
const ICON_GROW = 1.5;

/** How far an icon may drop onto a head at `ICON_BASE`: about the head's height. */
const ICON_DROP = 16;

/** How far an icon may drop onto a head for a room drawn at `cssPerArt` CSS px per art pixel (the head grows with the room). */
export const iconDrop = (cssPerArt: number) => Math.round(ICON_DROP * Math.max(1, cssPerArt / ICON_BASE));

/** The icons' sizes for a room drawn at `cssPerArt` CSS px per art pixel: they grow with the people, within limits. */
export function iconSizes(cssPerArt: number): Record<IconKind, Size> {
  const f = Math.min(ICON_GROW, Math.max(1, cssPerArt / ICON_BASE));
  const at = (s: Size): Size => ({ w: Math.round(s.w * f), h: Math.round(s.h * f) });
  return { dot: at(ICONS.dot), alert: at(ICONS.alert) };
}

/** A gap kept between labels. */
const GAP = 2;

/** A hotspot's label: centred on `x`, its bottom at `y`. */
export interface SpotLabel {
  id: string;
  x: number;
  y: number;
  size: Size;
}

/** Someone's label: centred on `x`, its bottom at `y` (over their head). */
export interface PersonLabel {
  key: string;
  x: number;
  y: number;
  /** Their name tag's size. */
  name: Size;
  /** Their icon's size (`ICONS`). */
  icon: Size;
  /** The player stands by them: their name is placed first. */
  near: boolean;
  /** The player is walking up to them (a tap on them): their name is placed next. */
  approached?: boolean;
  /** Their name is wanted (near, walked up to, within reach). */
  named: boolean;
  /** Tiles from the player (the nearest are named first). */
  dist: number;
  /** The bottom `y` of a name hung under their feet: the last place tried for a name. */
  below?: number;
  /** How far (CSS px) the icon may drop onto their head and face when there is no room over it (default 16; `iconDrop`). */
  drop?: number;
}

/** Where a label goes: its centre `x` and bottom `y`, and its box. */
export interface Placed {
  x: number;
  y: number;
  box: Box;
}

export type PersonPlacement = (Placed & { mode: "name" | "icon" }) | { mode: "hidden" };

export interface LabelLayout {
  spots: Map<string, Placed>;
  people: Map<string, PersonPlacement>;
}

export const overlaps = (p: Box, q: Box) => p.x < q.x + q.w + GAP && p.x + p.w + GAP > q.x && p.y < q.y + q.h + GAP && p.y + p.h + GAP > q.y;

/** Within about two tiles: the player's name-reach (Chebyshev, so the row ahead and the one behind count). */
export const NAME_REACH = 2;

/** Tiles between the player and someone (Chebyshev; fractional while either walks). */
export const tilesApart = (a: { x: number; y: number }, b: { x: number; y: number }) => Math.max(Math.abs(a.x - b.x), Math.abs(a.y - b.y));

/**
 * Lay out a room's labels in a view `width` CSS px wide. `fixed` are boxes already there (the door's label).
 * Hotspots first, each at its place or lifted or dropped clear of the others; then people's names (whoever
 * the player stands by, whoever they walk up to, then those within reach, nearest first), then everyone
 * else's icon, front rows first.
 */
export function layoutLabels(width: number, fixed: readonly Box[], spots: readonly SpotLabel[], people: readonly PersonLabel[]): LabelLayout {
  const placed: Box[] = [...fixed];
  const inX = (x: number, w: number) => Math.min(Math.max(x, w / 2 + GAP), width - w / 2 - GAP);
  const boxAt = (x: number, y: number, s: Size): Placed => {
    const cx = inX(x, s.w);
    return { x: cx, y, box: { x: cx - s.w / 2, y: y - s.h, w: s.w, h: s.h } };
  };
  const clear = (p: Placed) => !placed.some((q) => overlaps(p.box, q));

  const out: LabelLayout = { spots: new Map(), people: new Map() };
  for (const s of spots) {
    const step = s.size.h + GAP;
    const tries = [0, -step, step, -2 * step].map((dy) => boxAt(s.x, s.y + dy, s.size));
    const at = tries.find((p) => clear(p)) ?? (tries[0] as Placed);
    placed.push(at.box);
    out.spots.set(s.id, at);
  }
  const order = [...people].sort((a, b) => Number(b.near) - Number(a.near) || Number(b.approached === true) - Number(a.approached === true) || Number(b.named) - Number(a.named) || a.dist - b.dist || b.y - a.y || a.x - b.x);
  for (const p of order) {
    if (!p.named) continue;
    const step = p.name.h + GAP;
    const tries = [boxAt(p.x, p.y, p.name)];
    // Whoever the player stands by or walks up to is placed first (other names give way to theirs), but never
    // over a hotspot's name: lifted clear of it, or hung under their feet. Anyone else's name that would lie
    // over another label is their icon instead (a name lifted out of the way would cover the heads behind).
    if (p.near || p.approached === true) {
      tries.push(...[-step, -2 * step].map((dy) => boxAt(p.x, p.y + dy, p.name)));
      if (p.below !== undefined) tries.push(boxAt(p.x, p.below, p.name));
    }
    const at = tries.find((t) => clear(t));
    if (at) {
      placed.push(at.box);
      out.people.set(p.key, { mode: "name", ...at });
    }
  }
  for (const p of [...order].sort((a, b) => b.y - a.y || a.x - b.x)) {
    if (out.people.has(p.key)) continue;
    // The icon: over the head, else lower (onto the head and face), higher, or to one side.
    const side = p.icon.w / 2 + GAP;
    const d = p.drop ?? ICON_DROP;
    const tries = [
      [0, 0],
      [0, d / 4],
      [0, d / 2],
      [0, (3 * d) / 4],
      [0, d],
      [0, -(p.icon.h + GAP)],
      ...[d / 2, d, 0].flatMap((dy) => [
        [-side, dy],
        [side, dy],
      ]),
    ].map(([dx, dy]) => boxAt(p.x + (dx ?? 0), p.y + (dy ?? 0), p.icon));
    const at = tries.find((t) => clear(t));
    if (at) {
      placed.push(at.box);
      out.people.set(p.key, { mode: "icon", ...at });
    } else out.people.set(p.key, { mode: "hidden" });
  }
  return out;
}
