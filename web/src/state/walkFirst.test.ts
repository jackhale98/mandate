// Walking first (DEC-088, amended 2026-12-09): the store decides what a list's
// "Go", "Talk" or act does in each mode. The default mode goes there (`visit`)
// and the action or the talk is taken there; quick mode keeps the lists'
// ways. Rest, advertising and dipping into funds stay one tap anywhere.
import { beforeEach, describe, expect, it, vi } from "vitest";
import type { CommandDto } from "../engine/protocol/CommandDto";
import type { LocationDto } from "../engine/protocol/LocationDto";
import type { PocketView } from "../engine/protocol/PocketView";
import type { TalkView } from "../engine/protocol/TalkView";
import { oneTap, useGame } from "./gameStore";

const request = vi.fn();
vi.mock("../engine/client", async (original) => ({
  ...(await original<typeof import("../engine/client")>()),
  engine: () => ({ request }),
}));

const hall: LocationDto = { type: "place", place: 3 };
const diner: LocationDto = { type: "place", place: 9 };
const streets: LocationDto = { type: "street", neighborhood: 1 };
const view = (location: LocationDto, kind_key: string) => ({ location, kind_key, name: "", neighborhood: 1, neighborhood_name: "Eastgate" });
// The player on Eastgate's streets; canvassing is done here, a town hall meeting at the hall, rest at home.
const pocket = {
  location: view(streets, "streets"),
  routes: [
    { action: "town_hall", late_night: false, neighborhood: 1, to: view(hall, "community_centre"), here: false },
    { action: "canvass", late_night: false, neighborhood: 1, to: view(streets, "streets"), here: true },
    { action: "rest", late_night: false, neighborhood: null, to: view({ type: "home" }, "home"), here: false },
  ],
} as unknown as PocketView;

const visit = vi.fn(async (_: LocationDto, then?: () => unknown) => {
  await then?.();
});
const command = vi.fn(async (_: CommandDto) => 1 as number | null);
const openTalk = vi.fn(async () => {});

function setup(quickMode: boolean) {
  request.mockReset();
  visit.mockClear();
  command.mockClear();
  openTalk.mockClear();
  useGame.setState({ pocket, office: null, quickMode, visit, command, openTalk, streetWalks: true, walking: null, openPlace: null });
}

const townHall: CommandDto = { type: "act", action: { type: "town_hall", neighborhood: 1, policy: null }, late_night: false };
const canvass: CommandDto = { type: "act", action: { type: "canvass", neighborhood: 1 }, late_night: false };
const rest: CommandDto = { type: "act", action: { type: "rest" }, late_night: false };
const talkView = (here: boolean, at: LocationDto | null) => ({ kind: "talk", payload: { here, route: at ? { to: view(at, "diner"), here: false } : null } as unknown as TalkView });

describe("perform", () => {
  it("the default mode: away from where it is done, goes there and acts nothing", async () => {
    setup(false);
    expect(await useGame.getState().perform(townHall)).toBeNull();
    expect(visit).toHaveBeenCalledWith(hall);
    expect(command).not.toHaveBeenCalled();
  });

  it("acts where the player is, in either mode", async () => {
    setup(false);
    await useGame.getState().perform(canvass);
    expect(command).toHaveBeenCalledWith(canvass);
    expect(visit).not.toHaveBeenCalled();
  });

  it("rest, advertising and dipping into funds stay one tap anywhere (a short walk, then the action)", async () => {
    expect([rest, townHall, canvass].map(oneTap)).toEqual([true, false, false]);
    setup(false);
    useGame.setState({ streetWalks: false });
    await useGame.getState().perform(rest);
    expect(visit).not.toHaveBeenCalled();
    expect(command).toHaveBeenCalledWith(expect.objectContaining({ type: "go", then: rest }), { deferToast: true });
  });

  it("quick mode keeps acting from the list (a walk, then the action)", async () => {
    setup(true);
    useGame.setState({ streetWalks: false });
    await useGame.getState().perform(townHall);
    expect(visit).not.toHaveBeenCalled();
    expect(command).toHaveBeenCalledWith(expect.objectContaining({ type: "go", location: hall, then: townHall }), { deferToast: true });
  });
});

describe("goToPerson", () => {
  const ana = { type: "person" as const, person: 5 };
  beforeEach(() => setup(false));

  it("someone here: the talk opens", async () => {
    request.mockResolvedValue(talkView(true, null));
    await useGame.getState().goToPerson(ana);
    expect(visit).not.toHaveBeenCalled();
    expect(openTalk).toHaveBeenCalledWith(ana);
  });

  it("the default mode: walks to where they are, and the talk opens there", async () => {
    request.mockResolvedValue(talkView(false, diner));
    await useGame.getState().goToPerson(ana);
    expect(visit).toHaveBeenCalledWith(diner, expect.any(Function));
    expect(openTalk).toHaveBeenCalledWith(ana);
    // Where it is done, when the list knows it (a verb's place): no question asked.
    request.mockClear();
    await useGame.getState().goToPerson(ana, { at: hall });
    expect(request).not.toHaveBeenCalled();
    expect(visit).toHaveBeenLastCalledWith(hall, expect.any(Function));
  });

  it("nowhere to go: the talk panel says where they are or why not", async () => {
    request.mockResolvedValue(talkView(false, null));
    await useGame.getState().goToPerson(ana);
    expect(visit).not.toHaveBeenCalled();
    expect(openTalk).toHaveBeenCalledWith(ana);
  });

  it("quick mode: the talk from the list (going to `at` at once), or their place's panel", async () => {
    setup(true);
    await useGame.getState().goToPerson(ana);
    expect(openTalk).toHaveBeenCalledWith(ana);
    expect(visit).not.toHaveBeenCalled();
    await useGame.getState().goToPerson(ana, { at: hall });
    expect(command).toHaveBeenCalledWith({ type: "move_to", location: hall });
    expect(visit).not.toHaveBeenCalled();
    openTalk.mockClear();
    await useGame.getState().goToPerson(ana, { at: diner, quick: "place" });
    expect(visit).toHaveBeenCalledWith(diner);
    expect(openTalk).not.toHaveBeenCalled();
  });
});

describe("goToTalk (the talk sheet's Go)", () => {
  it("the default mode walks there and reopens the talk on arrival; quick mode moves at once", async () => {
    setup(false);
    const ana = { type: "person" as const, person: 5 };
    useGame.setState({ talkTo: ana, talk: { here: false, route: { to: view(diner, "diner"), here: false } } as unknown as TalkView });
    await useGame.getState().goToTalk();
    expect(visit).toHaveBeenCalledWith(diner, expect.any(Function));
    expect(openTalk).toHaveBeenCalledWith(ana);

    setup(true);
    useGame.setState({ talkTo: ana, talk: { here: false, route: { to: view(diner, "diner"), here: false } } as unknown as TalkView });
    await useGame.getState().goToTalk();
    expect(visit).not.toHaveBeenCalled();
    expect(command).toHaveBeenCalledWith({ type: "move_to", location: diner });
  });
});
