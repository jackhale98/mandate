/// <reference types="node" />
// Walking first (DEC-088, amended 2026-12-09): which mode a list's "Go" plays
// is decided in the store (`visit`, `goInto`, `goToPerson`, `goToScene`,
// `perform`), not in each component. A component that moves the player itself
// (`move_to`, `go`) or acts through `perform` would act from afar in the
// default mode, so only the files below may: the store, the street's own moves
// (a tap on open ground, a knock), the scene's "Turn up", and the forms that
// sit at a place (in its panel or a room's hotspot) or that check for
// themselves whether the player is there (the agenda's form, a proposal, an
// ask's casework). A new list entry uses the store's helpers instead.
import { readdirSync, readFileSync, statSync } from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";

const SRC = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "..");
const SKIP_DIRS = new Set(["engine", "fixtures", "dev"]);

function sources(dir: string, out: string[] = []): string[] {
  for (const name of readdirSync(dir)) {
    const p = path.join(dir, name);
    if (statSync(p).isDirectory()) {
      if (!SKIP_DIRS.has(name)) sources(p, out);
    } else if (/\.tsx?$/.test(name) && !/\.test\.tsx?$/.test(name) && !/fixture/.test(name)) out.push(p);
  }
  return out;
}

/** Files that may move the player themselves (`move_to`, `go`). */
const MOVES = new Set(["state/gameStore.ts", "components/TownStreet.tsx", "components/exchange/sceneStore.ts"]);
/** Files that may act through `perform` or `casework` (each at the place, or gated on being there in the default mode). */
const PERFORMS = new Set([
  "state/gameStore.ts",
  // At a place: its panel (hidden away from it in the default mode) or a room's hotspot.
  "screens/PlacePanel.tsx",
  "components/Chamber.tsx",
  "components/BillCard.tsx",
  "components/Desk.tsx",
  "components/CampaignCards.tsx",
  // Gated: away from where it is done, the default mode shows "Go to …" (`visit`) instead.
  "components/ActionForm.tsx",
  "components/proposal/ProposalSheet.tsx",
  "components/asks/Asks.tsx",
  // A secret's dig (E9): gated in the notebook, and at the place in its panel's "Dig into what you've heard".
  "components/notebook/Secrets.tsx",
]);

describe("walking first: lists go through the store", () => {
  const files = sources(SRC).map((f) => [path.relative(SRC, f).split(path.sep).join("/"), readFileSync(f, "utf8")] as const);

  it("only the store, the street and a scene's Turn up move the player themselves", () => {
    const moving = files.filter(([, text]) => /type:\s*"(move_to|go)"/.test(text)).map(([f]) => f);
    expect(moving.filter((f) => !MOVES.has(f))).toEqual([]);
  });

  it("only forms at a place, or gated on being there, act through perform", () => {
    const acting = files.filter(([, text]) => /\b(perform|casework)\s*\(/.test(text) || /\(s\)\s*=>\s*s\.(perform|casework)\b/.test(text)).map(([f]) => f);
    expect(acting.filter((f) => !PERFORMS.has(f))).toEqual([]);
  });
});
