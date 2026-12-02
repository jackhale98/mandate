// Works sites in the street (DEC-099; M6 checklist, "The player's impact",
// "make it visible"): the look of a works the engine reports, at its stage,
// from the works art kit's rules (tools/pixelkit/art/mandate/works.ts), on
// the site the dress laid it on (../layoutV2/worksSites). Pure: the same
// works and site give the same look; the provider (./pixelkitArt) composes
// and paints it.
//   - approved: the kit's site board alone on the ground (nothing built yet);
//   - building: the kit's build stage for how far it is built;
//   - open: the finished works, with the sponsor's plaque where the kind has one;
//   - stalled, abandoned: the kit's stalled site at the stage it stopped,
//     decaying with the months it has stood idle (an abandoned works has
//     stood at least the months it takes to give one up).
// A works at a place (an incubator in the campus) keeps the place's building:
// the site stands round it (hoarding, scaffold, cabin, crane, board), and
// once open only the plaque stays.
import { WORKS_KINDS, worksLook, type WorksKind, type WorksLook } from "../../../../tools/pixelkit/art/mandate/works";
import type { TownWorks } from "../townLayout";

const KINDS = new Set<string>(WORKS_KINDS);

/** The kit's look for a works at its stage now, or null for a kind the kit does not draw. */
export function lookFor(w: Pick<TownWorks, "form" | "stage" | "progress" | "months" | "seed" | "keeps">): WorksLook | null {
  if (!KINDS.has(w.form)) return null;
  const kind = w.form as WorksKind;
  let look: WorksLook;
  switch (w.stage) {
    case "approved": {
      const l = worksLook(kind, "building", 0, 0, w.seed);
      look = { ...l, parts: l.parts.filter((p) => p.role === "front" && p.n === 0) };
      break;
    }
    case "building":
      look = worksLook(kind, "building", Math.min(99, w.progress), 0, w.seed);
      break;
    case "open":
      look = worksLook(kind, "open", 100, 0, w.seed);
      break;
    case "stalled":
    case "abandoned":
      look = worksLook(kind, "stalled", w.progress, w.months, w.seed);
      break;
    default:
      return null;
  }
  if (w.keeps) {
    // The place's building stays: no lot, no frame, no new facade; scaffolding may stand against it.
    look = { ...look, parts: look.parts.filter((p) => p.role !== "ground" && (p.role !== "structure" || p.id.startsWith("scaffold"))) };
  }
  return look;
}
