// Auto-routing (DEC-079 rule 2): which of the engine's routes a command uses.
// The engine says where each action is done (PocketView.routes) and validates
// every command; this only maps a command to its action key.
import type { CommandDto } from "../engine/protocol/CommandDto";
import type { LocationDto } from "../engine/protocol/LocationDto";
import type { LocationView } from "../engine/protocol/LocationView";
import type { OfficeView } from "../engine/protocol/OfficeView";
import type { PocketView } from "../engine/protocol/PocketView";
import type { RouteView } from "../engine/protocol/RouteView";

export interface RouteKey {
  action: string;
  lateNight: boolean;
  neighborhood: number | null;
}

/** The action key of a command, or null for movement and time. */
export function routeKey(cmd: CommandDto, office: OfficeView | null): RouteKey | null {
  const k = (action: string, lateNight = false, neighborhood: number | null = null): RouteKey => ({ action, lateNight, neighborhood });
  switch (cmd.type) {
    case "cast_vote":
      return k("vote");
    case "file":
      return k("file");
    case "draft_policy":
    case "draft_family": // a proposal is drafted at the clerk's desk too (DEC-092)
      return k("draft");
    case "amend_policy": {
      // Drafts are revised at the clerk's desk, bills on the chamber floor.
      const draft = office?.bills.find((b) => b.id === cmd.policy)?.status === "draft";
      return k(draft ? "draft" : "amend");
    }
    case "introduce_policy":
      return k("introduce");
    case "withdraw_policy":
      return k("withdraw");
    case "act": {
      const a = cmd.action;
      switch (a.type) {
        case "canvass":
          return k("canvass", false, a.neighborhood);
        case "town_hall":
          return k("town_hall", false, a.neighborhood);
        case "advertise":
        case "rest":
        case "dip_funds":
          return k(a.type);
        case "casework": // the services desk (DEC-097 §2)
          return k("casework");
        case "investigate": // the records, the paper's files, the union hall's archive (E9)
          return k("investigate");
      }
      return null;
    }
    case "scene": {
      // A verb whose result is a scene (EXCHANGE_SCENES §17): done where the verb is.
      const v = cmd.verb;
      if (v.type === "interview") return k("press");
      return k(v.type, false, v.neighborhood);
    }
    case "end_turn":
    case "advance_days":
    case "move_to":
    case "go":
    case "meet":
    case "answer_decision": // decisions are answered from anywhere (DEC-079)
    case "notebook_seen": // looking at the notebook, anywhere (K5)
    case "talk": // where the person is; the talk panel walks there first (DEC-093)
    case "set_directives": // time skips (DEC-012): no place, no slot
    case "skip":
    case "cancel_skip":
    case "step_away": // stepping away from politics (M6 note 23): from anywhere, at any time
    case "respond_ask": // asks are answered from anywhere (DEC-097 §2)
    case "promise": // a promise is made from anywhere while campaigning
    case "arc_exchange": // a scene (DEC-112): begun inside `go` at its place, then played there
      return null;
  }
}

export function routeFor(pocket: PocketView | null, key: RouteKey): RouteView | undefined {
  return pocket?.routes.find((r) => r.action === key.action && r.late_night === key.lateNight && r.neighborhood === key.neighborhood);
}

export function findRoute(pocket: PocketView | null, office: OfficeView | null, cmd: CommandDto): RouteView | undefined {
  const key = routeKey(cmd, office);
  return key ? routeFor(pocket, key) : undefined;
}

/**
 * Where a button for `cmd` walks first (DEC-088, amended 2026-12-09): in the default mode, away from where it is
 * done, the place it reads "Go to …"; null in quick mode, here already, or where no route is known (it reads as
 * its own action then).
 */
export function goFirst(pocket: PocketView | null, office: OfficeView | null, quick: boolean, cmd: CommandDto): LocationView | null {
  if (quick) return null;
  const route = findRoute(pocket, office, cmd);
  return route?.to && !route.here ? route.to : null;
}

export function sameLocation(a: LocationDto, b: LocationDto): boolean {
  if (a.type !== b.type) return false;
  if (a.type === "street" && b.type === "street") return a.neighborhood === b.neighborhood;
  if (a.type === "place" && b.type === "place") return a.place === b.place;
  return true;
}
