// App state (Zustand). Simulation data shown here is a cache of the latest
// view model from the engine; the engine stays authoritative.
import { create } from "zustand";
import { reducedMotion, useSettings } from "./settings";
import { engine, engineFailed, expectKind } from "../engine/client";
import type { OverviewView } from "../engine/protocol/OverviewView";
import type { MapView } from "../engine/protocol/MapView";
import type { ScenarioView } from "../engine/protocol/ScenarioView";
import type { StorytellerView } from "../engine/protocol/StorytellerView";
import type { ParamValue } from "../engine/protocol/ParamValue";
import type { PolicyPreviewView } from "../engine/protocol/PolicyPreviewView";
import type { OfficeView } from "../engine/protocol/OfficeView";
import type { CampaignView } from "../engine/protocol/CampaignView";
import type { CommandDto } from "../engine/protocol/CommandDto";
import type { PocketView } from "../engine/protocol/PocketView";
import type { TownPlacesView } from "../engine/protocol/TownPlacesView";
import type { PlacePanelView } from "../engine/protocol/PlacePanelView";
import type { CharacterView } from "../engine/protocol/CharacterView";
import type { DecisionView } from "../engine/protocol/DecisionView";
import type { StoryView } from "../engine/protocol/StoryView";
import type { LocationDto } from "../engine/protocol/LocationDto";
import type { LocationView } from "../engine/protocol/LocationView";
import type { DateView } from "../engine/protocol/DateView";
import type { EventView } from "../engine/protocol/EventView";
import type { ImpactLineView } from "../engine/protocol/ImpactLineView";
import type { QueryDto } from "../engine/protocol/QueryDto";
import type { NotebookView } from "../engine/protocol/NotebookView";
import type { PeopleView } from "../engine/protocol/PeopleView";
import type { ArcView } from "../engine/protocol/ArcView";
import { freshKeys } from "../components/notebook/notebookModel";
import type { TalkView } from "../engine/protocol/TalkView";
import type { ExchangeView } from "../engine/protocol/ExchangeView";
import type { AboutRefDto } from "../engine/protocol/AboutRefDto";
import type { CanvassView } from "../engine/protocol/CanvassView";
import type { PersonRefView } from "../engine/protocol/PersonRefView";
import type { TalkTargetDto } from "../engine/protocol/TalkTargetDto";
import type { TermReviewView } from "../engine/protocol/TermReviewView";
import type { SkipProgressView } from "../engine/protocol/SkipProgressView";
import type { SkipSummaryView } from "../engine/protocol/SkipSummaryView";
import type { RecapView } from "../engine/protocol/RecapView";
import type { SkipTargetDto } from "../engine/protocol/SkipTargetDto";
import type { LegacyView } from "../engine/protocol/LegacyView";
import type { AsksView } from "../engine/protocol/AsksView";
import type { PromiseMenuView } from "../engine/protocol/PromiseMenuView";
import type { DraftProgressView } from "../engine/protocol/DraftProgressView";
import { findRoute, sameLocation } from "./routing";
import type { RunModeDto } from "../engine/protocol/RunModeDto";
import type { WorldSizeDto } from "../engine/protocol/WorldSizeDto";
import { EMPTY_TRANSLATOR, Translator } from "../i18n/fluent";
import { saveStore } from "../persistence/indexedDbStore";
import { SaveConflictError, deviceId, randomHex, type RunRecord, type RunSummary } from "../persistence/saveStore";
import { encodeRunFile } from "../persistence/runFile";
import { noteCommand, recordError } from "./reportStore";
import { isWide, placeTab, readFolds, readMapScope, readNotebookTab, readPocketDocked, readPocketTab, readQuickMode, readRecentOpenings, rememberOpening, writeFolds, writeMapScope, writeNotebookTab, writePocketDocked, writePocketTab, writeQuickMode, type MapScope, type NotebookTab, type PocketSide, type PocketTab } from "./devicePrefs";
import type { DraftView } from "../engine/protocol/DraftView";
import type { OpeningView } from "../engine/protocol/OpeningView";
import type { RequestBody } from "../engine/protocol/RequestBody";
import type { CareerCardView } from "../engine/protocol/CareerCardView";
import type { WorldCodeCheckView } from "../engine/protocol/WorldCodeCheckView";
import { sceneView, useScene } from "../components/exchange/sceneStore";
import { useDoor } from "../components/doors/doorStore";
import { useWhy } from "../components/why/whyStore";
import { useImpactSheet } from "../components/impact/impactSheetStore";
import { useProposal } from "../components/proposal/proposalStore";
import { clearAnnouncer } from "../components/Announcer";
import { setLookRun } from "../components/portrait/look";

export type { MapScope, NotebookTab, PocketSide, PocketTab } from "./devicePrefs";

/** The draft (DEC-101 §3) sits between the title and the game: the openings of a new world, before play. */
type Screen = "title" | "draft" | "game";

/** A new game's choices on the title screen. */
export interface NewGameOpts {
  seed?: string;
  size: WorldSizeDto;
  mode: RunModeDto;
  scenario: string | null;
  storyteller?: string | null;
  localKnowledge?: boolean;
}
/** Main view of the game screen: the town (places), or the pocket's country views. */
export type GameView = "town" | "overview";

/** Longest walk shown before an auto-routed action (DEC-079: short, skippable). */
export const WALK_MS = 600;

/**
 * The night between two turns, shown when the player ends one (owner,
 * 2026-11-19): the light goes to night, a card shows the new date, dawn
 * brings the new turn's morning. The engine works out the turn meanwhile;
 * whatever opens after a turn (election night) waits for the passage.
 */
export interface Passage {
  /** dusk: the light going to night; night: the date card, waiting for the engine if need be; dawn: into the morning. */
  phase: "dusk" | "night" | "dawn";
  /** The day played in the turn that ends (DEC-114), and its weekday key. */
  from: DateView;
  fromWeekday: string;
  /** The new turn's day played, once the engine has answered. */
  to: DateView | null;
  toWeekday: string;
  /** What the fortnight held (the engine's `OverviewView.passage`): told on the card. */
  fortnight: EventView[];
  /** What the turn changed because of the player (the engine's `OverviewView.impact`): told on the card. */
  impact?: ImpactLineView[];
  /** Days the turn spans (`OverviewView.turn_days`). */
  days: number;
  /** Counts passages (a new one restarts the timeline). */
  id: number;
}

/**
 * Inside a place (DEC-088): the interior the player walked into from the
 * street. The engine has the player at the place (as after `visit`); the room
 * is presentation, composed on the client from the recipe and a keyed seed.
 */
export interface TalkAsked {
  text: string;
  /** The exchange id the question was asked after (null: the first). */
  after: number | null;
  /** The question has been put up (after the person's opener). */
  qShown: boolean;
}

export interface InteriorState {
  location: LocationDto;
  place: number;
  /** The recipe's id (the room itself comes with the place view, `interiorPlace.interior`). */
  recipe: string;
  /** The town layout's seed (the room's seed is keyed by it and the place). */
  townSeed: number;
  /** Counts entries (a new one remounts the room). */
  id: number;
}

interface ActiveRun {
  runId: string;
  mode: RunModeDto;
  revision: number;
}

/**
 * What is wrong with saving the running game: `failed` (the device refused it, for example for want of space; play
 * goes on and every action tries again), `quitting` (the same, as the player leaves: what is not saved would be
 * lost), `elsewhere` (another tab has played this run on: this one is behind and must not go on).
 */
export type SaveTrouble = "failed" | "quitting" | "elsewhere";

interface GameState {
  screen: Screen;
  booting: boolean;
  busy: boolean;
  error: string | null;
  saveTrouble: SaveTrouble | null;
  /** The one save format this build reads (null until the engine is ready): a run saved in an older one cannot be opened. */
  saveFormat: number | null;
  tr: Translator;
  overview: OverviewView | null;
  map: MapView | null;
  office: OfficeView | null;
  campaign: CampaignView | null;
  pocket: PocketView | null;
  town: TownPlacesView | null;
  /** The open place panel (follows the player when an action routes them). */
  openPlace: LocationDto | null;
  place: PlacePanelView | null;
  /** The open character sheet (DEC-031), over the place panel. */
  character: CharacterView | null;
  /** The open decision sheet (DEC-077 §4): pending, or its aftermath once answered. */
  decision: DecisionView | null;
  /** The story so far (DEC-033), when open. */
  story: StoryView | null;
  /** Term in review (DEC-012), when open: directives and the points to skip to. */
  termReview: TermReviewView | null;
  /** A skip under way: the engine's progress after its last chunk. */
  skipProgress: SkipProgressView | null;
  /** The player asked to stop the skip (taken at the next safe point). */
  skipCancel: boolean;
  /** What happened while the player was away (the interrupt or homecoming summary), when shown. */
  skipSummary: SkipSummaryView | null;
  /** The night's recap ("While you were away", M6): the latest night's after a turn, or the one asked for. */
  recap: RecapView | null;
  /** The recap's sheet is open. */
  recapOpen: boolean;
  /** The night's moments are being told (DEC-121); the recap opens after them. */
  momentsOpen: boolean;
  /** The act's Legacy record and epilogue (DEC-006), when open. */
  legacy: LegacyView | null;
  /** The career card (M6 note 23), once the act is over and it has been asked for. */
  careerCard: CareerCardView | null;
  /** The engine is making the card (the first time, it rates the opening). */
  cardLoading: boolean;
  /** The "Step away from politics" confirmation is open. */
  stepAwayOpen: boolean;
  /** Asks and promises on record (DEC-097 §2): loaded with the story so far (its promises). */
  asks: AsksView | null;
  /** The promise picker (campaigning), when open. */
  promiseMenu: PromiseMenuView | null;
  /** The notebook (DEC-091, K5), while its tab is open. */
  notebook: NotebookView | null;
  /**
   * Seen marks (K5): the entries that were new when the player opened the
   * notebook, kept marked "new" while they look. The engine forgets them
   * as new (`notebook_seen`), so the badge clears and stays clear.
   */
  notebookFresh: string[];
  /** Everyone the player has heard of (DEC-113: one query for the People tab), while the Notebook is shown. */
  people: PeopleView | null;
  /** The search typed in the Notebook (null: the search field is closed). */
  notebookQuery: string | null;
  /** The arc sheet (A3), when open: one arc as the player knows it. */
  arc: ArcView | null;
  /** Folds the player opened (or closed) this session, by key: `true` open, `false` closed (DEC-113 §3.5). */
  folds: Record<string, boolean>;
  /** The talk panel (DEC-093): whom the player is talking to, as the engine offers it. */
  talk: TalkView | null;
  /** Whom the talk panel is for: someone stored, or a passer-by here (met as the talk starts). */
  talkTo: TalkTargetDto | null;
  /** The panel is for a late-night conversation (the late slot). */
  talkLate: boolean;
  /**
   * The player's question in this conversation, shown over them once the person's opener is said. Kept here, not in the
   * dialogue's own state: meeting a passer-by rebuilds the dialogue while the engine answers, and the question must outlive it.
   */
  talkAsked: TalkAsked | null;
  setTalkAsked(update: TalkAsked | null | ((a: TalkAsked | null) => TalkAsked | null)): void;
  /** The latest exchange in the talk panel (what was said, what was learned). */
  exchange: ExchangeView | null;
  pocketOpen: boolean;
  /** The pocket's open side (DEC-113: Today or the Notebook), remembered per device. */
  pocketTab: PocketSide;
  /** The Notebook's open tab, remembered per device. */
  notebookTab: NotebookTab;
  /** Wide screens: the pocket stays open beside the town (remembered per device). */
  pocketDocked: boolean;
  /** Quick mode (DEC-051, DEC-088): going to a place opens its panel, not its room. Remembered on this device. */
  quickMode: boolean;
  /** Bumped to move the keyboard into the pocket's open tab (the "Skip to Places" link). */
  pocketFocus: number;
  /** The map overlay over the street, full screen: the town map (DEC-086) or the country's. */
  townMapOpen: boolean;
  /** Which map the overlay shows, remembered per device. */
  mapScope: MapScope;
  view: GameView;
  /** Auto-routing in progress: where the player is walking to (an action's walk, or a list's "Go": brisk and skippable). */
  walking: LocationView | null;
  /** The walk under way ends at this works' site on those streets (Today's "See it", DEC-099), not at their streets' cell. */
  walkWorks: number | null;
  /** Shown after an election the player took part in. */
  electionNight: boolean;
  /** The night's recap opens when the player leaves election night (it tells its own night first). */
  recapAfterNight: boolean;
  /** The night between turns, while it is shown. */
  passage: Passage | null;
  /** The interior the player is in (DEC-088), or null in the street. */
  interior: InteriorState | null;
  /** The place view for the interior (who is here, what it offers now), refreshed after every command. */
  interiorPlace: PlacePanelView | null;
  /** Opens when the passage ends (it never covers the passage): election night, else the night's recap. */
  afterPassage: { electionNight: boolean; recap?: boolean };
  toast: { key: string; args: Record<string, string> } | null;
  progress: { stage: string; fraction: number } | null;
  /** The new game's draft, once auditioned (the engine's view: no score). */
  draft: DraftView | null;
  /** The audition under way: the forward scan (a slice per worker message), then forks played of those planned (one per message). */
  draftProgress: DraftProgressView | null;
  /** The choices the draft's world was made with (another draft rerolls the seed only). */
  draftOpts: NewGameOpts | null;
  /** The draft's world seed (the engine's, from its overview): its towns' layouts are drawn from it. */
  draftSeed: string | null;
  run: ActiveRun | null;
  runs: RunSummary[];
  /** Starting worlds from the content registry (title screen). */
  scenarios: ScenarioView[];
  /** Storyteller profiles (DEC-033), chosen at new game. */
  storytellers: StorytellerView[];
  boot(): Promise<void>;
  refreshRuns(): Promise<void>;
  /** Runs saved before names were kept: read whose they are from each save, once, and keep it in the index. */
  fillRunNames(): Promise<void>;
  /** `localKnowledge`: "Start with local knowledge" (DEC-091, off by default). */
  newGame(opts: NewGameOpts): Promise<void>;
  /**
   * A new world, then its draft of openings (DEC-101 §3): the draft screen shows the audition's progress, then
   * the openings. Nothing is saved until one is chosen.
   */
  draftGame(opts: NewGameOpts): Promise<void>;
  /** Begin play on the draft's opening `index` (its place in `draft.openings`). */
  chooseOpening(index: number): Promise<void>;
  /** Begin play on the draft's challenger start, chosen outright (`draft.challenger`; DEC-101 amended). */
  chooseChallenger(): Promise<void>;
  /** Begin play on a drafted opening by `request` (an opening's place, or the challenger's); `chosen` is remembered for variety. */
  beginOpening(chosen: OpeningView, request: RequestBody): Promise<void>;
  /** Other openings: a new world with a new seed and the same choices. */
  rerollDraft(): Promise<void>;
  /** Back to the title, dropping the draft's world. */
  leaveDraft(): void;
  /** The engine's estimate for a draft with these parameters (the UI never computes it). */
  previewPolicy(template: string, params: ParamValue[]): Promise<PolicyPreviewView | null>;
  loadMap(): Promise<void>;
  loadOffice(): Promise<void>;
  loadCampaign(): Promise<void>;
  /** Refresh the office and campaign views together. */
  refreshDesk(): Promise<void>;
  closeElectionNight(): void;
  /** Run a player command, save the whole game (Ironman), and refresh views. */
  /** `deferToast`: keep the outcome's toast until `perform`'s walk is over (it shows it on arrival). */
  command(cmd: CommandDto, opts?: { deferToast?: boolean }): Promise<number | null>;
  /**
   * Run a command where it is done (auto-routing, DEC-079). Where the player is, or for the one-tap actions (rest,
   * advertise, dip into funds: BEING_THERE §2), or in quick mode: walk there first if needed, then act. Elsewhere in
   * the default mode (DEC-088, amended 2026-12-09: walking first): walk there and open the place, and act nothing;
   * the player takes the action there. Null when nothing was done.
   */
  perform(cmd: CommandDto): Promise<number | null>;
  /**
   * Go to a location from a list (DEC-088, amended 2026-12-09). The default mode with the street shown: the brisk,
   * skippable walk there (as an action's), then in: a place's room, else its panel (a neighbourhood's streets:
   * their own "List" opens it again). Quick mode, or no street: there at once, and its panel opens.
   * `then` runs on arrival (a conversation, a scene), in either mode.
   */
  visit(location: LocationDto, then?: () => Promise<void> | void): Promise<void>;
  /**
   * Talk to someone from a list (DEC-088, amended: lobbying face to face). Here: the talk opens. Elsewhere, in the
   * default mode: walk to where they are (`at`, else where the engine's routines have them), go in, and the talk
   * opens there. Quick mode keeps the list's talk: `quick` "talk" (the default) opens it wherever the player is, after
   * going to `at` at once when given; "place" goes to where they are and opens its panel (the People tab's Go).
   */
  goToPerson(to: TalkTargetDto, opts?: { at?: LocationDto | null; quick?: "talk" | "place" }): Promise<void>;
  /** A scene from a list (DEC-112): the default mode walks to its place first and opens it there; quick mode opens it at once. */
  goToScene(arc: number, beat: string): Promise<void>;
  /** Open a location's panel without moving. */
  openPanel(location: LocationDto | null): Promise<void>;
  /**
   * Walk in from the street (DEC-088): move there (free) and enter the place's
   * interior when its view carries one the client can draw (`canEnter` gives
   * its recipe id), else open its panel. Quick mode opens the panel (no rooms).
   * Lists and the town map use `visit`, which ends here.
   */
  walkIn(location: LocationDto, townSeed: number, canEnter: (interior: unknown) => string | null): Promise<void>;
  /** Out of the interior, back to the street at its door. */
  leaveInterior(): void;
  /** Open (or close, with null) a character's sheet. */
  openCharacter(id: number | null): Promise<void>;
  /** Meet a passer-by where the player is, then open their sheet. */
  meet(slot: number): Promise<void>;
  /** Open (or close, with null) a decision's sheet. */
  openDecision(id: number | null): Promise<void>;
  /** Answer a decision; the sheet then shows its aftermath. */
  answer(id: number, option: string): Promise<void>;
  /** Open (or close) the story so far. */
  openStory(open: boolean): Promise<void>;
  /** Open (or close) Term in review (DEC-012). */
  openTermReview(open: boolean): Promise<void>;
  /** Set one standing directive (the engine validates it). */
  setDirective(directive: string, option: string): Promise<void>;
  /** Skip to a point the engine offers: a turn at a time, showing progress, until done or cancelled; then the summary. */
  skip(target: SkipTargetDto): Promise<void>;
  /** Stop the skip at the next safe point (between turns). */
  cancelSkip(): void;
  closeSkipSummary(): void;
  /** The night's moments are told (DEC-121): on to its recap. */
  closeMoments(): void;
  /** Open the night's recap: the latest (no `turn`), or the night that ended `turn` while it is kept. */
  openRecap(turn?: number): Promise<void>;
  closeRecap(): void;
  /** Fetch the latest night's recap (after a turn, and for the paper and the Notebook). */
  loadRecap(): Promise<void>;
  /** Open (or close) the Legacy record and epilogue. */
  openLegacy(open: boolean): Promise<void>;
  /** Ask the engine for the career card (once the act is over); kept in the run file. */
  loadCard(): Promise<void>;
  /** Open (or close) the one confirmation before stepping away. */
  openStepAway(open: boolean): void;
  /** Step away from politics (M6 note 23): the run closes, unfinished; the epilogue opens with the card. */
  stepAway(): Promise<void>;
  /** Read a world code (no game needed): what it starts, or why it cannot. */
  readCode(code: string): Promise<WorldCodeCheckView>;
  /** Start a new game from a world code: the same opening as the card it came from. */
  startFromCode(code: string, mode: RunModeDto): Promise<void>;
  /** Accept or decline an ask (free, from anywhere; DEC-097 §2). */
  respondAsk(ask: number, accept: boolean): Promise<void>;
  /** Casework on an accepted ask ("Sort it out", one slot): walks to where it is done first. */
  casework(ask: number): Promise<void>;
  /** Open (or close) the promise picker (campaigning only): the engine's menu. */
  openPromises(open: boolean): Promise<void>;
  /** Make a campaign promise from the menu; the picker follows what is left. */
  makePromise(template: string, answer: string | null): Promise<void>;
  /** Fetch the notebook (its tab is open). */
  loadNotebook(): Promise<void>;
  /**
   * The player is looking at the notebook: keep what is new marked for
   * this look, and tell the engine it has been seen (the badge clears).
   */
  seeNotebook(): Promise<void>;
  /** The notebook's tab closed: what was new has been seen. */
  leaveNotebook(): void;
  /** Open the talk panel for someone (or close it, with null). */
  openTalk(to: TalkTargetDto | null): Promise<void>;
  /** Talk on a topic (half a slot): the engine composes the reply; the panel shows the exchange. */
  talkAbout(topic: string, about: AboutRefDto | null): Promise<void>;
  /** The talk panel for a late-night conversation, or not. */
  setTalkLate(late: boolean): Promise<void>;
  /** Go (free) to where the person in the talk panel is: walked to and opened there (`goToPerson`); quick mode keeps the panel open. */
  goToTalk(): Promise<void>;
  /** The worries the player can canvass on in a neighbourhood, with the engine's match (null if unavailable). */
  previewCanvass(neighborhood: number): Promise<CanvassView | null>;
  /** Who is at a location (the street's passers-by, to walk up to). */
  peopleAt(location: LocationDto): Promise<PersonRefView[]>;
  /** Where someone is now, as the engine's routines have it (the talk view's route: what "Go to them" uses); null if nowhere the player can walk to. */
  whereIs(to: TalkTargetDto): Promise<LocationDto | null>;
  skipWalk(): void;
  /** The street reports the player has reached the walk's destination. */
  arrived(): void;
  /** Whether the walkable street is shown (walks then end on arrival, not after `WALK_MS`). */
  streetWalks: boolean;
  /** The street is shown (or gone): `rooms` is its layout's seed and the rooms it can draw, to walk into on arrival. */
  setStreetWalks(on: boolean, rooms?: StreetRooms): void;
  setPocketOpen(open: boolean): void;
  /** Open the pocket on a side or a Notebook tab; `focus` moves the keyboard into it. */
  openPocket(tab?: PocketTab, focus?: boolean): void;
  /** Wide screens: show the Notebook beside Today, closing what lies over it on the left (a place, a person, a decision, the story, an arc, a conversation). */
  uncoverNotebook(): void;
  /** Show a side, or the Notebook on a tab. */
  setPocketTab(tab: PocketTab): void;
  /** Open (or close, with null) an arc's sheet; a refused query is no such arc (the sheet stays shut). */
  openArc(id: number | null): Promise<void>;
  /** Open or close a fold for the session. */
  setFold(key: string, open: boolean): void;
  setNotebookQuery(q: string | null): void;
  setPocketDocked(docked: boolean): void;
  setQuickMode(on: boolean): void;
  /**
   * "See it" for a works (DEC-099 §4): the brisk, skippable walk in the street to its site on its streets
   * (`location`); in quick mode or without the street, as `visit` (go to its streets, open their panel).
   */
  seeWorks(location: LocationDto, works: number): Promise<void>;
  /** Go to a place from a list (the Places tab, an event's "Go"; M6 note 6): as `visit`. */
  goInto(location: LocationDto): Promise<void>;
  setTownMapOpen(open: boolean): void;
  setMapScope(scope: MapScope): void;
  /** Open the map overlay (over the town, from any view) on a map. */
  openMap(scope: MapScope): void;
  setView(view: GameView): void;
  dismissToast(): void;
  /** End the turn: the engine runs it while the night passes (`passage`). During a passage, finish it first. */
  endTurn(): Promise<void>;
  /** The passage moves to its next phase (the passage card's timeline). */
  setPassagePhase(phase: Passage["phase"]): void;
  /** The passage is over (or skipped once the engine has answered): what waited for it opens. */
  finishPassage(): void;
  saveAndQuit(): Promise<void>;
  /** Try again to save the running game. */
  retrySave(): Promise<void>;
  /** The running game as its run file (`.mandate`), from the engine: for when it cannot be stored. */
  runCopy(): Promise<{ name: string; text: string }>;
  /** Back to the title with what is stored. */
  quitUnsaved(): Promise<void>;
  /** Put the save trouble's message away (it comes back if the next action cannot be saved either). */
  dismissSaveTrouble(): void;
  continueRun(runId: string): Promise<void>;
  deleteRun(runId: string): Promise<void>;
  clearError(): void;
}

function randomSeed(): string {
  const a = new Uint32Array(2);
  crypto.getRandomValues(a);
  return ((BigInt(a[0] ?? 0) << 32n) | BigInt(a[1] ?? 0)).toString();
}

const errText = (e: unknown) => (e instanceof Error ? e.message : String(e));


let skipResolve: (() => void) | null = null;
/** The walkable street's layout seed and which rooms it can draw (`interior/recipes`' `enterable`), while it is shown. */
export interface StreetRooms {
  seed: number;
  canEnter: (interior: unknown) => string | null;
}
let streetRooms: StreetRooms | null = null;
/** Counts list walks: arriving after a newer one began does nothing. */
let listWalks = 0;
/** The actions done from anywhere in the default mode too, with a short walk (BEING_THERE §2; DEC-088, amended 2026-12-09). */
const ONE_TAP = new Set(["rest", "advertise", "dip_funds"]);
/** Whether a command is one of those (`act` of rest, advertise or dip into funds). */
export function oneTap(cmd: CommandDto): boolean {
  return cmd.type === "act" && ONE_TAP.has(cmd.action.type);
}
/** An outcome held back until the walk to where it happened is over (owner: no result before arriving). */
let heldToast: { key: string; args: Record<string, string> } | null = null;
/** A scene a verb opened at the end of a walk (quick mode): held, as the toast is, until the player arrives. */
let heldScene: { arc: number; beat: string } | null = null;
/** How long an action's walk on the street may take before the result shows anyway (the walk is brisk, about 2.5 s; a stuck route never hides the result). */
export const STREET_WALK_MAX_MS = 4_000;

/** Going somewhere or opening a sheet closes the pocket, unless it is docked open beside the town; an arc's sheet closes either way (it opened over the pocket). */
const pocketAfterMove = (s: { pocketOpen: boolean; pocketDocked: boolean }) => ({ pocketOpen: s.pocketOpen && s.pocketDocked && isWide(), arc: null });
let passageCount = 0;
/** How long the engine is left alone before idle work takes a play (ms). */
const IDLE_QUIET_MS = 800;
let interiorCount = 0;

/** What opens once the night has passed: its moments, where it had one (DEC-121), then its recap. */
const tellNight = (r: RecapView | null) => (r && r.moments.length > 0 ? { momentsOpen: true } : { recapOpen: true });

/**
 * What a run puts on the screen for a moment (a toast, the night's passage, election night, a skip's progress), reset
 * whenever a run is left or another begins (playtest 2026-12-15: "4 days later. Tuesday, October 19" outlived its run,
 * the career card and the title screen, into a new game).
 */
const RUN_MOMENT_RESET = { toast: null, passage: null, afterPassage: { electionNight: false }, electionNight: false, momentsOpen: false, walking: null, skipProgress: null, skipCancel: false } as const;

/** The sheets kept in their own stores (a door, a scene, a Why?, a bill's impact, a proposal) and the live region's words: closed and emptied with the run. */
function clearRunSheets() {
  useDoor.getState().close();
  useScene.getState().close();
  useWhy.getState().close();
  useImpactSheet.getState().close();
  useProposal.getState().close();
  clearAnnouncer();
}

/** Until no command is running: an arrival, or a press on a scene's "Take your place", is never dropped as a command sent
 *  while the engine answers another. */
export function idle(): Promise<void> {
  if (!useGame.getState().busy) return Promise.resolve();
  return new Promise((resolve) => {
    const off = useGame.subscribe((st) => {
      if (st.busy) return;
      off();
      resolve();
    });
  });
}

export const useGame = create<GameState>((set, get) => {
  /**
   * Work the engine keeps off the start of a game (the rating of a race open as play begins, for the career
   * card): asked for once the town shows, one play a message, while the same run is on screen. A command sent
   * meanwhile waits for at most one play, and the engine finishes the rest before applying it. Each play waits
   * for a quiet moment (nothing else asked of the engine for a while), so a burst of the player's requests
   * never waits behind one play after another (playtest fixes 1: a new game's opening is rated here too).
   */
  function idleWork() {
    const runId = get().run?.runId;
    const here = () => !!runId && get().run?.runId === runId && get().screen === "game";
    void (async () => {
      try {
        for (;;) {
          while (here() && !engine().quietFor(IDLE_QUIET_MS)) await new Promise((r) => setTimeout(r, IDLE_QUIET_MS / 4));
          if (!here()) return;
          const b = await engine().request({ kind: "query", payload: { type: "idle_work" } });
          if (!expectKind(b, "idle_work").more) return;
        }
      } catch {
        // Idle work is never in the player's way: a failure leaves it to the next command.
      }
    })();
  }

  /** The running game as the run's next revision. */
  async function nextRecord(run: { runId: string; mode: RunModeDto; revision: number }, status: "active" | "ended"): Promise<RunRecord> {
    const store = saveStore();
    const revision = run.revision + 1;
    const bytes = await engine().exportSave({
      run_id: run.runId,
      revision,
      parent_revision: run.revision === 0 ? null : run.revision,
      // An id that cannot be read or kept does not stop a copy being made.
      device_id: await deviceId(store).catch(() => randomHex(8)),
      saved_at: new Date().toISOString(),
      run_mode: run.mode,
    });
    const meta = await engine().readSaveMeta(bytes);
    const office = get().office;
    return {
      runId: run.runId,
      mode: run.mode,
      status,
      revision,
      meta,
      bytes,
      updatedAt: meta.saved_at,
      name: get().town?.municipality,
      ...(office ? { player: { name: office.player.name, roleKey: office.player.role_key, home: office.player.municipality } } : {}),
      storyteller: get().overview?.storyteller_name_key,
    };
  }

  let saving: Promise<unknown> = Promise.resolve();
  /** Something has happened in the running game that is not stored. */
  let unsaved = false;

  /**
   * Save the running game as the run's next revision (Ironman: every turn). Whether it is stored: a save that fails
   * never stops the game (what the engine did is done, and the screen must show it); it raises `saveTrouble`. Only
   * a failed engine throws. One at a time, so two saves of this tab never pass for two tabs.
   */
  function save(status: "active" | "ended" = "active"): Promise<boolean> {
    unsaved = true;
    const mine = saving.then(async () => {
      const run = get().run;
      if (!run) return true;
      try {
        const record = await nextRecord(run, status);
        await saveStore().putRun(record, run.revision);
        unsaved = false;
        set({ run: { ...run, revision: record.revision }, saveTrouble: null });
        return true;
      } catch (e) {
        if (engineFailed()) throw e;
        recordError(`save: ${errText(e)}`);
        set({ saveTrouble: e instanceof SaveConflictError ? "elsewhere" : "failed" });
        return false;
      }
    });
    saving = mine.catch(() => undefined);
    return mine;
  }

  /** To the title screen, with the runs as they are stored. */
  async function toTitle() {
    unsaved = false;
    clearRunSheets();
    set({ ...RUN_MOMENT_RESET, screen: "title", overview: null, map: null, office: null, campaign: null, pocket: null, town: null, place: null, character: null, decision: null, story: null, termReview: null, skipSummary: null, recap: null, recapOpen: false, legacy: null, careerCard: null, stepAwayOpen: false, asks: null, promiseMenu: null, arc: null, talk: null, exchange: null, openPlace: null, interior: null, interiorPlace: null, pocketOpen: false, townMapOpen: false, view: "town", electionNight: false, passage: null, afterPassage: { electionNight: false }, run: null, saveTrouble: null });
    await get().refreshRuns();
  }

  /** The town's own view of a location (a place, home, a neighbourhood's streets): what the walk's card names. */
  function viewOf(loc: LocationDto): LocationView | null {
    for (const h of get().town?.neighborhoods ?? []) for (const x of h.spots) if (sameLocation(x.location.location, loc)) return x.location;
    return null;
  }

  /**
   * A list's walk (DEC-088, amended 2026-12-09): the action walk's (`perform`): brisk, about 2.5 s whatever the
   * distance, skippable (the Walking card), and over by STREET_WALK_MAX_MS. The street walks it (`walking`); a works'
   * walk ends at its site (`walkWorks`). `seq`: a newer walk takes over the card.
   */
  async function briskWalk(to: LocationView, works: number | null, seq: number) {
    set({ walking: to, walkWorks: works });
    try {
      await new Promise<void>((resolve) => {
        skipResolve = resolve;
        window.setTimeout(resolve, STREET_WALK_MAX_MS);
      });
    } finally {
      if (seq === listWalks) {
        skipResolve = null;
        set({ walking: null, walkWorks: null });
      }
    }
  }

  /**
   * Arrived from a list's walk: into a place's room when the street can draw it (`walkIn`), else its panel (home, a
   * neighbourhood's streets: their "List" opens it again). `panel` false: come to see someone or something (a talk,
   * a scene, which opens next), so no panel where there is no room.
   */
  async function arriveFromList(location: LocationDto, panel = true) {
    await idle();
    const rooms = streetRooms;
    if (location.type === "place" && rooms) {
      await get().walkIn(location, rooms.seed, rooms.canEnter);
      if (!panel && !get().interior) set({ openPlace: null, place: null });
      return;
    }
    const here = get().pocket?.location.location;
    if (!here || !sameLocation(here, location)) await get().command({ type: "move_to", location });
    if (panel) await get().openPanel(location);
  }

  return {
    screen: "title",
    booting: true,
    busy: false,
    error: null,
    saveTrouble: null,
    saveFormat: null,
    tr: EMPTY_TRANSLATOR,
    overview: null,
    map: null,
    office: null,
    campaign: null,
    pocket: null,
    town: null,
    openPlace: null,
    place: null,
    character: null,
    decision: null,
    story: null,
    termReview: null,
    skipProgress: null,
    skipCancel: false,
    skipSummary: null,
    recap: null,
    recapOpen: false,
    momentsOpen: false,
    legacy: null,
    careerCard: null,
    cardLoading: false,
    stepAwayOpen: false,
    asks: null,
    promiseMenu: null,
    notebook: null,
    notebookFresh: [],
    people: null,
    notebookQuery: null,
    arc: null,
    folds: readFolds(),
    talk: null,
    talkTo: null,
    talkLate: false,
    talkAsked: null,
    setTalkAsked(update) {
      set((s) => ({ talkAsked: typeof update === "function" ? update(s.talkAsked) : update }));
    },
    exchange: null,
    pocketOpen: false,
    pocketTab: readPocketTab(),
    notebookTab: readNotebookTab(),
    pocketDocked: readPocketDocked(),
    quickMode: readQuickMode(),
    pocketFocus: 0,
    townMapOpen: false,
    mapScope: readMapScope(),
    view: "town",
    walking: null,
    walkWorks: null,
    electionNight: false,
    recapAfterNight: false,
    passage: null,
    interior: null,
    interiorPlace: null,
    afterPassage: { electionNight: false },
    toast: null,
    progress: null,
    draft: null,
    draftProgress: null,
    draftOpts: null,
    draftSeed: null,
    run: null,
    runs: [],
    scenarios: [],
    storytellers: [],

    async boot() {
      try {
        await engine().ready;
        set({ saveFormat: engine().saveFormat });
        const locale = expectKind(await engine().request({ kind: "query", payload: { type: "locale", lang: "en" } }), "locale");
        set({ tr: new Translator(locale.lang, locale.ftl) });
        const list = expectKind(await engine().request({ kind: "query", payload: { type: "scenarios" } }), "scenarios");
        set({ scenarios: list.scenarios });
        const tellers = expectKind(await engine().request({ kind: "query", payload: { type: "storytellers" } }), "storytellers");
        set({ storytellers: tellers.storytellers });
        await get().refreshRuns();
      } catch (e) {
        set({ error: errText(e) });
      } finally {
        set({ booting: false });
      }
    },

    async fillRunNames() {
      const missing = get().runs.filter((r) => !r.player && r.meta.format_version === get().saveFormat);
      if (missing.length === 0) return;
      const store = saveStore();
      let changed = false;
      for (const r of missing) {
        try {
          const rec = await store.getRun(r.runId);
          if (!rec || rec.player) continue;
          const s = await engine().readSaveSummary(rec.bytes);
          // The run may have been saved or deleted while the worker read it.
          const now = await store.getRun(r.runId);
          if (!now || now.revision !== rec.revision) continue;
          await store.putRun({ ...now, player: { name: s.player_name, roleKey: s.role_key, home: s.home } }, now.revision);
          changed = true;
        } catch {
          // A corrupt save: its row stays as it is.
        }
      }
      if (changed) await get().refreshRuns();
    },

    async refreshRuns() {
      try {
        set({ runs: await saveStore().listRuns() });
      } catch (e) {
        set({ error: `Saves unavailable: ${errText(e)}` });
      }
    },

    async newGame({ seed, size, mode, scenario, storyteller, localKnowledge }) {
      set({ busy: true, error: null, map: null, progress: { stage: "progress-terrain", fraction: 0 } });
      const off = engine().onProgress((stage, fraction) => set({ progress: { stage, fraction } }));
      try {
        const body = await engine().request({ kind: "new_game", payload: { seed: seed ?? randomSeed(), size, scenario, storyteller: storyteller ?? null, local_knowledge: localKnowledge ?? false, recent_openings: [] } });
        const overview = expectKind(body, "game_started");
        clearRunSheets();
        set({ ...RUN_MOMENT_RESET, overview, office: null, campaign: null, pocket: null, town: null, place: null, character: null, decision: null, story: null, termReview: null, skipSummary: null, recap: null, recapOpen: false, legacy: null, careerCard: null, stepAwayOpen: false, asks: null, promiseMenu: null, notebook: null, notebookFresh: [], people: null, arc: null, notebookQuery: null, talk: null, exchange: null, openPlace: null, interior: null, interiorPlace: null, view: "town", townMapOpen: false, run: { runId: randomHex(16), mode, revision: 0 }, screen: "game" });
        await save();
        await get().refreshDesk();
        idleWork();
      } catch (e) {
        set({ error: errText(e) });
      } finally {
        off();
        set({ busy: false, progress: null });
      }
    },

    async draftGame(opts) {
      const { seed, size, scenario, storyteller, localKnowledge } = opts;
      // The presses roll from the first moment: the world is made under them, then auditioned.
      set({ busy: true, error: null, map: null, screen: "draft", draft: null, draftProgress: null, draftOpts: opts, draftSeed: null, progress: { stage: "progress-terrain", fraction: 0 } });
      const off = engine().onProgress((stage, fraction) => set({ progress: { stage, fraction } }));
      try {
        const body = await engine().request({
          kind: "new_game",
          payload: { seed: seed ?? randomSeed(), size, scenario, storyteller: storyteller ?? null, local_knowledge: localKnowledge ?? false, recent_openings: readRecentOpenings() },
        });
        const started = expectKind(body, "game_started");
        off();
        if (get().screen !== "draft" || get().draftOpts !== opts) return;
        set({ busy: false, progress: null, draftSeed: started.seed, draftProgress: { done: 0, total: 0, scanning: true, months: 0 } });
        // A slice of the forward scan or of a fork a message (each well under a second on a phone, so a
        // reroll or a leave is answered soon), until the draft is made. Two are kept in flight: the worker
        // starts the next slice while this thread handles the last, instead of waiting for it (a slow
        // phone's main thread would leave the worker idle between a hundred-odd messages). A step after the
        // draft is made reads it again; a reroll waits for one slice more.
        const stepRequest = () => engine().request({ kind: "query", payload: { type: "draft_step" } });
        const inFlight = [stepRequest(), stepRequest()];
        try {
          for (;;) {
            const next = inFlight.shift();
            if (!next) break;
            const step = await next;
            // Rerolled or left meanwhile: this world's draft is no longer wanted.
            if (get().screen !== "draft" || get().draftOpts !== opts) return;
            if (step.kind === "draft") {
              set({ draft: step.payload, draftProgress: null });
              break;
            }
            inFlight.push(stepRequest());
            // Most slices of the forward scan change nothing shown: no render for those.
            const p = expectKind(step, "draft_progress");
            const was = get().draftProgress;
            if (!was || was.done !== p.done || was.total !== p.total || was.scanning !== p.scanning || was.months !== p.months) set({ draftProgress: p });
          }
        } finally {
          // Answers no longer wanted (the draft made, or this world left): never an unhandled rejection.
          for (const r of inFlight) r.catch(() => undefined);
        }
      } catch (e) {
        set({ error: errText(e), screen: "title", draftOpts: null });
      } finally {
        off();
        if (get().draftOpts === opts) set({ busy: false, progress: null });
      }
    },

    async chooseOpening(index) {
      const chosen = get().draft?.openings[index];
      if (chosen) await get().beginOpening(chosen, { kind: "choose_opening", payload: { index } });
    },

    async chooseChallenger() {
      const chosen = get().draft?.challenger;
      if (chosen) await get().beginOpening(chosen, { kind: "choose_challenger" });
    },

    async beginOpening(chosen, request) {
      const opts = get().draftOpts;
      if (!opts || get().busy) return;
      set({ busy: true, error: null });
      try {
        const overview = expectKind(await engine().request(request), "game_started");
        rememberOpening(chosen.tag);
        clearRunSheets();
        set({ ...RUN_MOMENT_RESET, overview, office: null, campaign: null, pocket: null, town: null, place: null, character: null, decision: null, story: null, termReview: null, skipSummary: null, recap: null, recapOpen: false, legacy: null, careerCard: null, stepAwayOpen: false, asks: null, promiseMenu: null, notebook: null, notebookFresh: [], people: null, arc: null, notebookQuery: null, talk: null, exchange: null, openPlace: null, interior: null, interiorPlace: null, view: "town", townMapOpen: false, run: { runId: randomHex(16), mode: opts.mode, revision: 0 }, screen: "game", draft: null, draftOpts: null, draftSeed: null });
        await save();
        await get().refreshDesk();
        idleWork();
      } catch (e) {
        set({ error: errText(e) });
      } finally {
        set({ busy: false });
      }
    },

    async rerollDraft() {
      const opts = get().draftOpts;
      if (!opts || get().busy) return;
      // The same choices, a new world (the seed is drawn afresh).
      await get().draftGame({ ...opts, seed: randomSeed() });
    },

    leaveDraft() {
      set({ screen: "title", draft: null, draftProgress: null, draftOpts: null, draftSeed: null, busy: false, progress: null });
    },

    async loadCampaign() {
      try {
        set({ campaign: expectKind(await engine().request({ kind: "query", payload: { type: "campaign" } }), "campaign") });
      } catch (e) {
        set({ error: errText(e) });
      }
    },

    async refreshDesk() {
      try {
        const q = (payload: QueryDto) => engine().request({ kind: "query", payload });
        const [office, campaign, pocket, town] = await Promise.all([q({ type: "office" }), q({ type: "campaign" }), q({ type: "pocket" }), q({ type: "town" })]);
        const open = get().openPlace;
        const place = open ? expectKind(await q({ type: "place", location: open }), "place") : null;
        const who = get().character;
        const character = who ? expectKind(await q({ type: "character", id: who.id }), "character") : null;
        const open_decision = get().decision;
        const decision = open_decision ? expectKind(await q({ type: "decision", id: open_decision.id }), "decision") : null;
        // The notebook follows what is learned while it is shown (on wide screens it sits beside Today).
        const reading = get().pocketOpen && (get().pocketTab === "notebook" || isWide());
        const notebook = reading ? expectKind(await q({ type: "notebook" }), "notebook") : get().notebook;
        const people = reading ? expectKind(await q({ type: "people" }), "people") : get().people;
        // The arc sheet follows the arc; refused (the player knows nothing of it), it closes.
        const openArc = get().arc;
        const arc = openArc ? await q({ type: "arc", id: openArc.id }).then((b) => expectKind(b, "arc"), () => null) : null;
        const talking = get().talkTo;
        // A passer-by met elsewhere (or gone with the period) is no longer there to talk to: the panel closes.
        const talk = talking ? await q({ type: "talk", to: talking, late_night: get().talkLate }).then((b) => expectKind(b, "talk"), () => null) : null;
        // Inside a place: its view follows (who is here, what it offers now); moved elsewhere, back to the street.
        const inside = get().interior;
        const pocketNow = expectKind(pocket, "pocket");
        const stays = inside !== null && sameLocation(pocketNow.location.location, inside.location);
        const interiorPlace = stays && inside ? expectKind(await q({ type: "place", location: inside.location }), "place") : null;
        set({
          interior: stays ? inside : null,
          interiorPlace,
          notebook,
          people,
          arc,
          talkTo: talk ? talking : null,
          character,
          decision,
          talk,
          office: expectKind(office, "office"),
          campaign: expectKind(campaign, "campaign"),
          pocket: expectKind(pocket, "pocket"),
          town: expectKind(town, "town"),
          place,
        });
      } catch (e) {
        set({ error: errText(e) });
      }
    },

    async previewPolicy(template, params) {
      try {
        return expectKind(await engine().request({ kind: "query", payload: { type: "policy_preview", template, params } }), "policy_preview");
      } catch {
        // A preview is a convenience: the catalogue keeps its default estimate.
        return null;
      }
    },

    closeElectionNight() {
      const recap = get().recapAfterNight;
      set({ electionNight: false, recapAfterNight: false, ...(recap ? tellNight(get().recap) : {}) });
    },

    async loadOffice() {
      try {
        set({ office: expectKind(await engine().request({ kind: "query", payload: { type: "office" } }), "office") });
      } catch (e) {
        set({ error: errText(e) });
      }
    },

    async command(cmd, opts) {
      const run = get().run;
      if (!run || get().busy) return null;
      set({ busy: true, error: null });
      noteCommand(cmd);
      try {
        const body = await engine().request({ kind: "command", payload: cmd });
        const applied = expectKind(body, "command_applied");
        // A full save after every action (about 90 ms). Nothing is ever replayed,
        // so an app update can never re-roll an outcome the player already saw.
        await save();
        const r = applied.result;
        // A verb whose result is a scene (EXCHANGE_SCENES §17: the interview, the town hall, a speech) names its run
        // and beat: the scene opens, and says what happened itself (no toast over it).
        const opened = r && r.outcome_key.endsWith("-open") && r.args.run !== undefined && r.args.beat !== undefined ? { arc: Number(r.args.run), beat: r.args.beat } : null;
        // Walking somewhere is not news; a decision's aftermath is on its sheet.
        const toast = r && !opened && r.outcome_key !== "outcome-moved" && cmd.type !== "answer_decision" && cmd.type !== "talk" ? { key: r.outcome_key, args: r.args } : null;
        if (opts?.deferToast) {
          heldToast = toast;
          set({ overview: applied.overview, toast: null });
        } else set({ overview: applied.overview, toast });
        await get().refreshDesk();
        if (opened) {
          // The conversation it came from gives way to the scene.
          set({ talk: null, talkTo: null, exchange: null, talkLate: false, talkAsked: null });
          if (opts?.deferToast) heldScene = opened;
          else await useScene.getState().openScene(opened.arc, opened.beat);
          return null;
        }
        return applied.result?.created ?? null;
      } catch (e) {
        set({ error: errText(e) });
        return null;
      } finally {
        set({ busy: false });
      }
    },

    async perform(cmd) {
      const route = findRoute(get().pocket, get().office, cmd);
      if (!route?.to || route.here) return get().command(cmd);
      // Walking first (DEC-088, amended 2026-12-09): away from where it is done, the default mode goes there and in,
      // and the player takes the action there. Rest, advertising and dipping into funds stay one tap anywhere.
      if (!get().quickMode && !oneTap(cmd)) {
        await get().visit(route.to.location);
        return null;
      }
      const to = route.to;
      // A place panel that is open follows the player to where the action is done.
      if (get().openPlace) set({ openPlace: to.location });
      set({ walking: to, ...pocketAfterMove(get()) });
      // The walk ends when the street reports arrival (or after WALK_MS without a street); the
      // outcome is held until then, so the player never reads what happened before getting there.
      const walk = new Promise<void>((resolve) => {
        skipResolve = resolve;
        window.setTimeout(resolve, reducedMotion() ? 0 : get().streetWalks ? STREET_WALK_MAX_MS : WALK_MS);
      });
      heldToast = null;
      heldScene = null;
      try {
        const [id] = await Promise.all([get().command({ type: "go", location: to.location, then: cmd }, { deferToast: true }), walk]);
        if (heldToast) set({ toast: heldToast });
        if (heldScene) {
          const opened: { arc: number; beat: string } = heldScene;
          heldScene = null;
          await useScene.getState().openScene(opened.arc, opened.beat);
        }
        return id;
      } finally {
        heldToast = null;
        heldScene = null;
        skipResolve = null;
        set({ walking: null });
      }
    },

    async visit(location, then) {
      const s = get();
      const seq = ++listWalks;
      const here = s.pocket?.location.location;
      const at = here !== undefined && sameLocation(here, location);
      if (s.quickMode || !s.streetWalks) {
        // Quick mode, or no street to walk in: there at once (free), and its panel.
        set({ ...pocketAfterMove(s), view: "town" });
        if (!at) await s.command({ type: "move_to", location });
        await get().openPanel(location);
        if (then) await then();
        return;
      }
      // Walking first: the sheets give way (the pocket unless docked), out of any other room, and walk.
      const inside = s.interior !== null && sameLocation(s.interior.location, location);
      set({
        ...pocketAfterMove(s),
        view: "town",
        openPlace: null,
        place: null,
        character: null,
        decision: null,
        talk: null,
        talkTo: null,
        exchange: null,
        talkLate: false,
        talkAsked: null,
        ...(inside ? {} : { interior: null, interiorPlace: null }),
      });
      const to = viewOf(location);
      if (!inside && !at && to && !reducedMotion()) await briskWalk(to, null, seq);
      if (seq !== listWalks) return;
      if (!inside) await arriveFromList(location, !then);
      if (then) await then();
    },

    async goToPerson(to, opts) {
      const s = get();
      const at = opts?.at ?? null;
      if (s.quickMode && opts?.quick !== "place") {
        // Quick mode keeps the list's talk: opened wherever the player is (after going to `at` at once, when given).
        const here = s.pocket?.location.location;
        if (at && (!here || !sameLocation(here, at))) {
          // A place panel that is open follows the player.
          if (s.openPlace) set({ openPlace: at });
          await s.command({ type: "move_to", location: at });
        }
        return get().openTalk(to);
      }
      // Where they are now (the engine's routines), unless given.
      let where = at;
      if (!where) {
        try {
          const v = expectKind(await engine().request({ kind: "query", payload: { type: "talk", to, late_night: false } }), "talk");
          if (v.here) return get().openTalk(to);
          where = v.route?.to?.location ?? null;
        } catch {
          where = null;
        }
      }
      // Nowhere to walk to: the talk panel says where they are, or why not.
      if (!where) return get().openTalk(to);
      // Quick mode's "place" (the People tab's and the map's Go): their place's panel, at once.
      if (s.quickMode) return get().visit(where);
      // Face to face: walked to; the talk opens there.
      await get().visit(where, () => get().openTalk(to));
    },

    async goToScene(arc, beat) {
      const scene = useScene.getState();
      if (get().quickMode) return scene.openScene(arc, beat);
      // As "Turn up" goes (`begin`): its route, else its place; walked to, and the scene opens there.
      const v = await sceneView(arc, beat);
      const to = v ? (v.route?.to ?? v.place) : null;
      if (!v || !to || v.route?.here) return scene.openScene(arc, beat);
      await get().visit(to.location, () => useScene.getState().openScene(arc, beat));
    },

    setQuickMode(on) {
      writeQuickMode(on);
      set({ quickMode: on });
    },

    async seeWorks(location, works) {
      const s = get();
      if (s.quickMode || !s.streetWalks) return s.visit(location);
      // Out of any room, the sheets down, and the brisk walk to its site; arriving moves the engine to those streets.
      const seq = ++listWalks;
      set({ ...pocketAfterMove(s), view: "town", openPlace: null, place: null, interior: null, interiorPlace: null });
      const to = viewOf(location);
      if (to && !reducedMotion()) await briskWalk(to, works, seq);
      if (seq === listWalks) await arriveFromList(location);
    },

    async goInto(location) {
      await get().visit(location);
    },

    async walkIn(location, townSeed, canEnter) {
      if (location.type !== "place") return get().visit(location);
      const here = get().pocket?.location.location;
      set({ ...pocketAfterMove(get()), view: "town" });
      if (!here || !sameLocation(here, location)) await get().command({ type: "move_to", location });
      try {
        const v = expectKind(await engine().request({ kind: "query", payload: { type: "place", location } }), "place");
        // Quick mode is fully quick (DEC-088, amended 2026-12-09): a door tapped in the street opens the panel.
        const recipe = v.here && !get().quickMode ? canEnter(v.interior) : null;
        if (recipe) {
          set({ interior: { location, place: location.place, recipe, townSeed, id: ++interiorCount }, interiorPlace: v, openPlace: null, place: null });
          return;
        }
        set({ openPlace: location, place: v });
      } catch (e) {
        set({ error: errText(e) });
      }
    },

    leaveInterior() {
      set({ interior: null, interiorPlace: null });
    },

    async openPanel(location) {
      if (!location) {
        set({ openPlace: null, place: null });
        return;
      }
      // Load first, then open: the sheet slides up at its full height instead of
      // growing once its contents arrive.
      try {
        const place = expectKind(await engine().request({ kind: "query", payload: { type: "place", location } }), "place");
        set({ openPlace: location, place });
      } catch (e) {
        set({ error: errText(e) });
      }
    },

    async openCharacter(id) {
      if (id === null) {
        set({ character: null });
        return;
      }
      try {
        set({ character: expectKind(await engine().request({ kind: "query", payload: { type: "character", id } }), "character") });
      } catch (e) {
        set({ error: errText(e) });
      }
    },

    async meet(slot) {
      const id = await get().command({ type: "meet", slot });
      if (id !== null) await get().openCharacter(id);
    },

    async openDecision(id) {
      if (id === null) {
        set({ decision: null });
        return;
      }
      try {
        // The decision sheet replaces the pocket rather than stacking on top of it.
        set({ decision: expectKind(await engine().request({ kind: "query", payload: { type: "decision", id } }), "decision"), ...pocketAfterMove(get()) });
      } catch (e) {
        set({ error: errText(e) });
      }
    },

    async answer(id, option) {
      await get().command({ type: "answer_decision", decision: id, option });
      // `command` refreshed the open sheet: it now shows the aftermath.
      if (get().decision?.id !== id) await get().openDecision(id);
    },

    async openStory(open) {
      if (!open) {
        set({ story: null });
        return;
      }
      try {
        const asks = expectKind(await engine().request({ kind: "query", payload: { type: "asks" } }), "asks");
        set({ asks, story: expectKind(await engine().request({ kind: "query", payload: { type: "story" } }), "story"), ...pocketAfterMove(get()) });
      } catch (e) {
        set({ error: errText(e) });
      }
    },

    async openTermReview(open) {
      if (!open) {
        set({ termReview: null });
        return;
      }
      try {
        set({ termReview: expectKind(await engine().request({ kind: "query", payload: { type: "term_review" } }), "term_review"), ...pocketAfterMove(get()) });
      } catch (e) {
        set({ error: errText(e) });
      }
    },

    async setDirective(directive, option) {
      if (get().busy) return;
      const cmd: CommandDto = { type: "set_directives", choices: [{ directive, option }] };
      noteCommand(cmd);
      try {
        await engine().request({ kind: "command", payload: cmd });
        await save();
        set({ termReview: expectKind(await engine().request({ kind: "query", payload: { type: "term_review" } }), "term_review") });
      } catch (e) {
        set({ error: errText(e) });
      }
    },

    async skip(target) {
      if (get().busy || !get().run) return;
      set({ busy: true, error: null, skipCancel: false, skipSummary: null, recap: null, recapOpen: false, skipProgress: null });
      try {
        // A turn at a time: the engine keeps the skip between chunks, so the
        // player sees it move and can stop it between turns (a safe point).
        for (;;) {
          if (get().skipCancel) {
            const cancel: CommandDto = { type: "cancel_skip" };
            noteCommand(cancel);
            await engine().request({ kind: "command", payload: cancel });
            break;
          }
          const cmd: CommandDto = { type: "skip", target, limit: 1 };
          noteCommand(cmd);
          const applied = expectKind(await engine().request({ kind: "command", payload: cmd }), "command_applied");
          set({ overview: applied.overview, skipProgress: applied.skip ?? null });
          if (!applied.skip || applied.skip.done) break;
          // Let the screen paint and a Cancel tap land.
          await new Promise((r) => setTimeout(r, 0));
        }
        await save();
        const summary = expectKind(await engine().request({ kind: "query", payload: { type: "skip_summary" } }), "skip_summary");
        set({ skipSummary: summary, termReview: null, skipProgress: null });
        await get().refreshDesk();
      } catch (e) {
        set({ error: errText(e), skipProgress: null });
      } finally {
        set({ busy: false, skipCancel: false });
      }
    },

    cancelSkip() {
      if (get().skipProgress || get().busy) set({ skipCancel: true });
    },

    closeSkipSummary() {
      set({ skipSummary: null });
    },

    async loadRecap() {
      try {
        set({ recap: expectKind(await engine().request({ kind: "query", payload: { type: "recap" } }), "recap") });
      } catch {
        // No night yet, or the engine refused: nothing to tell.
        set({ recap: null });
      }
    },

    async openRecap(turn) {
      try {
        const r = expectKind(await engine().request({ kind: "query", payload: turn === undefined ? { type: "recap" } : { type: "recap", turn } }), "recap");
        if (r) set({ recap: r, recapOpen: true });
      } catch (e) {
        set({ error: errText(e) });
      }
    },

    closeRecap() {
      set({ recapOpen: false });
    },

    closeMoments() {
      set({ momentsOpen: false, recapOpen: true });
    },

    async respondAsk(ask, accept) {
      await get().command({ type: "respond_ask", ask, accept });
    },

    async casework(ask) {
      await get().perform({ type: "act", action: { type: "casework", ask }, late_night: false });
    },

    async openPromises(open) {
      if (!open) {
        set({ promiseMenu: null });
        return;
      }
      try {
        set({ promiseMenu: expectKind(await engine().request({ kind: "query", payload: { type: "promise_menu" } }), "promise_menu"), ...pocketAfterMove(get()) });
      } catch (e) {
        set({ error: errText(e) });
      }
    },

    async makePromise(template, answer) {
      await get().command({ type: "promise", template, answer });
      if (!get().promiseMenu) return;
      try {
        set({ promiseMenu: expectKind(await engine().request({ kind: "query", payload: { type: "promise_menu" } }), "promise_menu") });
      } catch (e) {
        set({ error: errText(e) });
      }
    },

    async openLegacy(open) {
      if (!open) {
        set({ legacy: null });
        return;
      }
      try {
        set({ legacy: expectKind(await engine().request({ kind: "query", payload: { type: "legacy" } }), "legacy"), ...pocketAfterMove(get()) });
      } catch (e) {
        set({ error: errText(e) });
      }
    },

    async loadCard() {
      if (get().cardLoading) return;
      set({ cardLoading: true, progress: null });
      const off = engine().onProgress((stage, fraction) => set({ progress: { stage, fraction } }));
      try {
        const card = expectKind(await engine().request({ kind: "query", payload: { type: "career_card" } }), "career_card");
        set({ careerCard: card });
        // The opening's rating is kept in the run file once measured.
        if (card) await save("ended");
      } catch (e) {
        set({ error: errText(e) });
      } finally {
        off();
        set({ cardLoading: false, progress: null });
      }
    },

    openStepAway(open) {
      set({ stepAwayOpen: open });
    },

    async stepAway() {
      if (!get().run || get().busy) return;
      set({ busy: true, error: null });
      noteCommand({ type: "step_away" });
      try {
        const applied = expectKind(await engine().request({ kind: "command", payload: { type: "step_away" } }), "command_applied");
        await save("ended");
        // Whatever was open (a scene, a talk, a sheet) closes: the run is over.
        useScene.getState().close();
        set({ overview: applied.overview, stepAwayOpen: false, toast: null, decision: null, character: null, talk: null, talkTo: null, exchange: null, openPlace: null, place: null, interior: null, interiorPlace: null, termReview: null, skipSummary: null, recap: null, recapOpen: false, promiseMenu: null, story: null, arc: null, pocketOpen: false, townMapOpen: false });
        await get().refreshDesk();
      } catch (e) {
        set({ error: errText(e), stepAwayOpen: false });
      } finally {
        set({ busy: false });
      }
      if (get().overview?.act?.ended_key) await get().openLegacy(true);
    },

    async readCode(code) {
      return expectKind(await engine().request({ kind: "query", payload: { type: "world_code", code } }), "world_code");
    },

    async startFromCode(code, mode) {
      set({ busy: true, error: null, map: null, progress: { stage: "progress-terrain", fraction: 0 } });
      const off = engine().onProgress((stage, fraction) => set({ progress: { stage, fraction } }));
      try {
        const overview = expectKind(await engine().request({ kind: "start_from_code", payload: { code } }), "game_started");
        clearRunSheets();
        set({ ...RUN_MOMENT_RESET, overview, office: null, campaign: null, pocket: null, town: null, place: null, character: null, decision: null, story: null, termReview: null, skipSummary: null, recap: null, recapOpen: false, legacy: null, careerCard: null, stepAwayOpen: false, asks: null, promiseMenu: null, notebook: null, notebookFresh: [], people: null, arc: null, notebookQuery: null, talk: null, exchange: null, openPlace: null, interior: null, interiorPlace: null, view: "town", townMapOpen: false, run: { runId: randomHex(16), mode, revision: 0 }, screen: "game" });
        await save();
        await get().refreshDesk();
      } catch (e) {
        set({ error: errText(e) });
      } finally {
        off();
        set({ busy: false, progress: null });
      }
    },

    async openTalk(to) {
      if (to === null) {
        set({ talk: null, talkTo: null, exchange: null, talkLate: false, talkAsked: null });
        return;
      }
      try {
        const talk = expectKind(await engine().request({ kind: "query", payload: { type: "talk", to, late_night: false } }), "talk");
        // The talk panel replaces the character sheet and the pocket (unless docked) rather than stacking on them.
        set({ talk, talkTo: to, exchange: null, talkLate: false, talkAsked: null, character: null, ...pocketAfterMove(get()) });
      } catch (e) {
        set({ error: errText(e) });
      }
    },

    async talkAbout(topic, about) {
      const to = get().talkTo;
      if (!to) return;
      const id = await get().command({ type: "talk", to, topic, about, late_night: get().talkLate });
      if (id === null) return;
      try {
        const exchange = expectKind(await engine().request({ kind: "query", payload: { type: "exchange", id } }), "exchange");
        const speaker = exchange.speaker.id;
        // A passer-by is met now: the panel goes on with them as someone the engine knows.
        if (to.type === "ambient" && speaker !== null) {
          const met: TalkTargetDto = { type: "person", person: speaker };
          const talk = expectKind(await engine().request({ kind: "query", payload: { type: "talk", to: met, late_night: get().talkLate } }), "talk");
          set({ exchange, talk, talkTo: met });
        } else set({ exchange });
      } catch (e) {
        set({ error: errText(e) });
      }
    },

    async setTalkLate(late) {
      const to = get().talkTo;
      if (!to) return;
      try {
        set({ talk: expectKind(await engine().request({ kind: "query", payload: { type: "talk", to, late_night: late } }), "talk"), talkLate: late });
      } catch (e) {
        set({ error: errText(e) });
      }
    },

    async goToTalk() {
      const to = get().talk?.route?.to;
      const who = get().talkTo;
      if (!to) return;
      // Walking first: the talk gives way, the player walks there, and it opens again on arrival.
      if (!get().quickMode && who) return get().goToPerson(who, { at: to.location });
      // A place panel that is open follows the player.
      if (get().openPlace) set({ openPlace: to.location });
      await get().command({ type: "move_to", location: to.location });
    },

    async previewCanvass(neighborhood) {
      try {
        return expectKind(await engine().request({ kind: "query", payload: { type: "canvass", neighborhood } }), "canvass");
      } catch {
        // A preview is a convenience: the form still offers a general canvass.
        return null;
      }
    },

    async peopleAt(location) {
      try {
        return expectKind(await engine().request({ kind: "query", payload: { type: "place", location } }), "place").people;
      } catch {
        return [];
      }
    },

    async whereIs(to) {
      try {
        const v = expectKind(await engine().request({ kind: "query", payload: { type: "talk", to, late_night: false } }), "talk");
        return v.here ? null : (v.route?.to?.location ?? null);
      } catch {
        return null;
      }
    },

    streetWalks: false,
    setStreetWalks(on, rooms) {
      streetRooms = on ? (rooms ?? null) : null;
      set({ streetWalks: on });
    },
    arrived() {
      skipResolve?.();
    },
    skipWalk() {
      skipResolve?.();
    },

    setPocketOpen(open) {
      set({ pocketOpen: open });
    },

    async loadNotebook() {
      try {
        const q = (payload: QueryDto) => engine().request({ kind: "query", payload });
        const [notebook, people] = await Promise.all([q({ type: "notebook" }), q({ type: "people" })]);
        set({ notebook: expectKind(notebook, "notebook"), people: expectKind(people, "people") });
      } catch (e) {
        set({ error: errText(e) });
      }
    },

    async seeNotebook() {
      if (!get().run || get().busy || (get().pocket?.notebook_new ?? 0) === 0) return;
      set({ busy: true });
      try {
        const q = (payload: QueryDto) => engine().request({ kind: "query", payload });
        // What is new now stays marked while the player looks.
        const before = expectKind(await q({ type: "notebook" }), "notebook");
        set({ notebook: before, notebookFresh: [...new Set([...get().notebookFresh, ...freshKeys(before)])] });
        noteCommand({ type: "notebook_seen" });
        // A command like any other: the overview (and its state hash) moves with it.
        const applied = expectKind(await engine().request({ kind: "command", payload: { type: "notebook_seen" } }), "command_applied");
        set({ overview: applied.overview });
        await save();
        const [pocket, notebook] = await Promise.all([q({ type: "pocket" }), q({ type: "notebook" })]);
        set({ pocket: expectKind(pocket, "pocket"), notebook: expectKind(notebook, "notebook") });
      } catch (e) {
        set({ error: errText(e) });
      } finally {
        set({ busy: false });
      }
    },

    leaveNotebook() {
      set({ notebookFresh: [] });
    },

    openPocket(tab, focus = false) {
      if (tab) get().setPocketTab(tab);
      // Asked for, the Notebook on a wide screen comes back from under whatever covers it on the left.
      if (tab && placeTab(tab).side === "notebook" && isWide()) get().uncoverNotebook();
      set((s) => ({ pocketOpen: true, pocketFocus: focus ? s.pocketFocus + 1 : s.pocketFocus }));
    },

    setPocketTab(tab) {
      const { side, book } = placeTab(tab);
      writePocketTab(side);
      if (book) writeNotebookTab(book);
      set(book ? { pocketTab: side, notebookTab: book, notebookQuery: null } : { pocketTab: side });
    },

    async openArc(id) {
      if (id === null) {
        set({ arc: null });
        return;
      }
      try {
        // Over the pocket, as a decision is (on wide screens, on the left beside it).
        set({ arc: expectKind(await engine().request({ kind: "query", payload: { type: "arc", id } }), "arc") });
      } catch {
        // Refused: the player knows nothing of it, so there is no such arc to show.
        set({ arc: null });
      }
    },

    setFold(key, open) {
      const folds = { ...get().folds, [key]: open };
      writeFolds(folds);
      set({ folds });
    },

    uncoverNotebook() {
      const s = get();
      if (s.folds["pocket-book-shut"]) s.setFold("pocket-book-shut", false);
      if (s.openPlace) void s.openPanel(null);
      if (s.character) void s.openCharacter(null);
      if (s.decision) void s.openDecision(null);
      if (s.story) void s.openStory(false);
      if (s.arc) void s.openArc(null);
      if (s.talk) void s.openTalk(null);
      if (s.termReview) void s.openTermReview(false);
      if (s.legacy) void s.openLegacy(false);
      if (s.promiseMenu) void s.openPromises(false);
      if (s.skipSummary) s.closeSkipSummary();
      if (s.recapOpen) s.closeRecap();
    },

    setNotebookQuery(q) {
      set({ notebookQuery: q });
    },

    setPocketDocked(docked) {
      writePocketDocked(docked);
      set({ pocketDocked: docked });
    },

    setTownMapOpen(open) {
      set({ townMapOpen: open });
    },

    setMapScope(scope) {
      writeMapScope(scope);
      set({ mapScope: scope });
    },

    openMap(scope) {
      writeMapScope(scope);
      set({ view: "town", townMapOpen: true, mapScope: scope, ...pocketAfterMove(get()) });
    },

    setView(view) {
      set({ view, townMapOpen: false, ...pocketAfterMove(get()) });
    },

    dismissToast() {
      set({ toast: null });
    },

    async loadMap() {
      try {
        set({ map: expectKind(await engine().request({ kind: "query", payload: { type: "map" } }), "map") });
      } catch (e) {
        set({ error: errText(e) });
      }
    },

    async endTurn() {
      if (get().recapOpen || get().momentsOpen) set({ recapOpen: false, momentsOpen: false });
      const running = get().passage;
      if (running) {
        // Ending the turn again while the night passes: let it pass now; if something waited for it, show that first.
        if (!running.to) return;
        const waited = get().afterPassage;
        get().finishPassage();
        if (waited.electionNight || waited.recap) return;
      }
      if (get().busy) return;
      // A door left open belongs to the day that ends (playtest 2: the door sheet survived End turn).
      useDoor.getState().close();
      const from = get().overview;
      set({
        busy: true,
        error: null,
        passage: from ? { phase: "dusk", from: from.day, fromWeekday: from.weekday_key, to: null, toWeekday: "", fortnight: [], days: from.turn_days, id: ++passageCount } : null,
      });
      noteCommand({ type: "end_turn" });
      try {
        const body = await engine().request({ kind: "command", payload: { type: "end_turn" } });
        set({ overview: expectKind(body, "command_applied").overview, toast: null });
        await save();
        const before = get().campaign?.last_election?.day_number ?? null;
        await get().refreshDesk();
        const after = get().campaign;
        const lastDay = after?.last_election?.day_number ?? null;
        // Election night whenever an election was held where the player
        // lives, on a ballot or not (play note 20).
        const night = lastDay !== null && lastDay !== before && (after?.results.length ?? 0) > 0;
        // The night's recap: it opens after the passage after every turn the player has not turned it off for
        // (playtest of 2026-12-15: it opened only on a night that held something notable, so the debate's turn showed
        // none); on election night it opens when the player leaves the night.
        await get().loadRecap();
        const recap = !night && get().recap !== null && useSettings.getState().recapAfterTurn;
        if (night) set({ recapAfterNight: get().recap !== null && useSettings.getState().recapAfterTurn });
        const p = get().passage;
        const ov = get().overview;
        // "N days later" counts between the two days the bar shows (the days played, DEC-114), not the turn's length
        // (playtest fixes 1: "2 weeks later" between dates 13 to 23 days apart).
        const days = ov ? ov.day.day_number - (p?.from.day_number ?? ov.day.day_number) : 0;
        if (p && ov) set({ passage: { ...p, to: ov.day, toWeekday: ov.weekday_key, fortnight: ov.passage, impact: ov.impact ?? [], days: days > 0 ? days : p.days }, afterPassage: { electionNight: night, recap } });
        else if (night) set({ electionNight: true });
        else if (recap) set(tellNight(get().recap));
      } catch (e) {
        set({ error: errText(e), passage: null });
      } finally {
        set({ busy: false });
      }
    },

    setPassagePhase(phase) {
      const p = get().passage;
      if (p && p.phase !== phase) set({ passage: { ...p, phase } });
    },

    finishPassage() {
      const after = get().afterPassage;
      set({ passage: null, afterPassage: { electionNight: false }, ...(after.electionNight ? { electionNight: true } : {}), ...(after.recap ? tellNight(get().recap) : {}) });
    },

    async saveAndQuit() {
      set({ busy: true });
      try {
        // Every action saves: when the last one did, a failure now loses nothing.
        const pending = unsaved;
        if (await save()) await toTitle();
        else if (get().saveTrouble === "failed") {
          if (pending) set({ saveTrouble: "quitting" });
          else await toTitle();
        }
      } catch (e) {
        set({ error: errText(e) });
      } finally {
        set({ busy: false });
      }
    },

    async continueRun(runId) {
      set({ busy: true, error: null });
      try {
        const rec = await saveStore().getRun(runId);
        if (!rec) throw new Error("Save not found");
        const overview = await engine().importSave(rec.bytes);
        unsaved = false;
        clearRunSheets();
        set({ ...RUN_MOMENT_RESET, overview, map: null, office: null, campaign: null, pocket: null, town: null, place: null, character: null, decision: null, story: null, termReview: null, skipSummary: null, recap: null, recapOpen: false, legacy: null, careerCard: null, stepAwayOpen: false, asks: null, promiseMenu: null, notebook: null, notebookFresh: [], people: null, arc: null, notebookQuery: null, talk: null, exchange: null, openPlace: null, interior: null, interiorPlace: null, view: "town", townMapOpen: false, run: { runId, mode: rec.mode, revision: rec.revision }, saveTrouble: null, screen: "game" });
        await get().refreshDesk();
        idleWork();
      } catch (e) {
        set({ error: errText(e) });
      } finally {
        set({ busy: false });
      }
    },

    async deleteRun(runId) {
      await saveStore().deleteRun(runId);
      await get().refreshRuns();
    },

    async retrySave() {
      if (get().busy || !get().run) return;
      set({ busy: true });
      try {
        await save(get().overview?.act?.ended_key ? "ended" : "active");
      } catch (e) {
        set({ error: errText(e) });
      } finally {
        set({ busy: false });
      }
    },

    async runCopy() {
      const run = get().run;
      if (!run) throw new Error("No game is open");
      return encodeRunFile(await nextRecord(run, get().overview?.act?.ended_key ? "ended" : "active"), __APP_VERSION__);
    },

    async quitUnsaved() {
      await toTitle();
    },

    dismissSaveTrouble() {
      set({ saveTrouble: null });
    },

    clearError() {
      set({ error: null });
    },
  };
});

// Every error the app shows is kept for "Report a problem" (the last few).
useGame.subscribe((s, prev) => {
  if (s.error && s.error !== prev.error) recordError(s.error);
});

// People look like themselves for the whole run, from the draft's paper on, and like others in the next one.
useGame.subscribe((s) => {
  const seed = s.overview?.seed ?? s.draftSeed;
  if (seed) setLookRun(seed);
});
