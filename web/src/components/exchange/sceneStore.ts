// The scene on screen (DEC-112; EXCHANGE_SCENES §7): which scene is open, the
// engine's view of it (`ArcSceneView`), and the commands that play it. The
// store decides nothing: it sends `ArcExchange` (inside `Go` to begin, as a
// visit beat is begun) and asks the engine for the view again. What it keeps
// of its own is what it showed: the prompt each round was put with and the
// line the player chose, so the reaction can be said with the same words.
//
// The plain list (quick mode's form of a scene, §7.3) follows the device's
// Settings: with quick mode on, or less motion asked for (by the device or by
// Settings), a scene opens as the plain list. The scene's own switch overrides
// that for the scene it is flipped in, for the visit. Presentation only, kept
// on this device; nothing reaches the engine.
import { create } from "zustand";
import { engine, expectKind } from "../../engine/client";
import type { ArcSceneView } from "../../engine/protocol/ArcSceneView";
import type { CommandDto } from "../../engine/protocol/CommandDto";
import type { SceneOptionView } from "../../engine/protocol/SceneOptionView";
import type { TextView } from "../../engine/protocol/TextView";
import { idle, useGame } from "../../state/gameStore";
import { type MotionPref, systemReducedMotion, useSettings } from "../../state/settings";

/** What was on screen when a round was answered. */
export interface Said {
  prompt: TextView;
  option: SceneOptionView;
}

/** A scene's own key: its run and its beat. */
export const sceneKey = (o: { arc: number; beat: string }) => `${o.arc}:${o.beat}`;

/** How a scene opens unless its own switch says otherwise: the plain list in quick mode or with less motion. */
export function plainByDefault(quickMode: boolean, motion: MotionPref): boolean {
  return quickMode || (motion === "system" ? systemReducedMotion() : motion === "reduce");
}

interface SceneState {
  /** The scene open, by its run and `<stage>.<beat>`. */
  open: { arc: number; beat: string } | null;
  view: ArcSceneView | null;
  /** The scenes whose own switch was flipped this visit (by `sceneKey`): true for the plain list, false for the stage. */
  plainFor: Record<string, boolean>;
  /** Each round answered, as it was shown (by round number). */
  said: Record<number, Said>;
  /** Open a scene (from Today or the arc's sheet): the sheets over it give way. */
  openScene(arc: number, beat: string): Promise<void>;
  refresh(): Promise<void>;
  /** Turn up: go to its place and begin, in one request. */
  begin(): Promise<void>;
  say(option: SceneOptionView): Promise<void>;
  /** Walk out: the rounds left are forfeited. */
  leave(): Promise<void>;
  close(): void;
  /** The open scene's own switch: overrides the Settings for that scene. */
  setPlain(plain: boolean): void;
}

/** The engine's view of a scene (null: refused, or no such scene the player knows of). */
export async function sceneView(arc: number, beat: string): Promise<ArcSceneView | null> {
  try {
    return expectKind(await engine().request({ kind: "query", payload: { type: "arc_exchange", arc, beat } }), "arc_exchange");
  } catch {
    return null;
  }
}

export const useScene = create<SceneState>((set, get) => {
  /** "Take your place" was pressed and is on its way: a second press adds nothing. */
  let beginning = false;
  /** Send a command for the open scene, then read the scene again. The scene says what happened: no toast over it. */
  const send = async (cmd: CommandDto) => {
    const game = useGame.getState();
    await game.command(cmd);
    useGame.getState().dismissToast();
    await get().refresh();
  };
  const act = (o: { arc: number; beat: string }, a: Extract<CommandDto, { type: "arc_exchange" }>["act"]): CommandDto => ({ type: "arc_exchange", arc: o.arc, beat: o.beat, act: a });
  return {
    open: null,
    view: null,
    plainFor: {},
    said: {},

    async openScene(arc, beat) {
      const g = useGame.getState();
      g.setPocketOpen(false);
      if (g.arc) void g.openArc(null);
      const view = await sceneView(arc, beat);
      set({ open: { arc, beat }, view, said: {} });
    },

    async refresh() {
      const o = get().open;
      if (!o) return;
      const view = await sceneView(o.arc, o.beat);
      // Gone (its arc ended and the player knows nothing of it): the scene closes.
      if (!view) set({ open: null, view: null, said: {} });
      else set({ view });
    },

    async begin() {
      const o = get().open;
      if (!o || beginning) return;
      beginning = true;
      try {
        // Pressed while the game files what the pocket has just shown (the notebook beside Today, on a wide screen): the
        // press is kept, not dropped.
        await idle();
        const v = get().view;
        if (get().open !== o || !v) return;
        const to = v.route?.to ?? v.place;
        const begin = act(o, { type: "begin" });
        await send(to && !v.route?.here ? { type: "go", location: to.location, then: begin } : begin);
      } finally {
        beginning = false;
      }
    },

    async say(option) {
      const o = get().open;
      const v = get().view;
      if (!o || !v || !v.prompt) return;
      set({ said: { ...get().said, [v.round]: { prompt: v.prompt.text, option } } });
      await send(act(o, { type: "say", option: option.id }));
    },

    async leave() {
      const o = get().open;
      if (!o) return;
      await send(act(o, { type: "leave" }));
    },

    close() {
      set({ open: null, view: null, said: {} });
    },

    setPlain(plain) {
      const o = get().open;
      if (o) set({ plainFor: { ...get().plainFor, [sceneKey(o)]: plain } });
    },
  };
});

/** Whether the open scene shows as the plain list: its own switch if flipped, else the Settings (quick mode, motion). */
export function usePlain(): boolean {
  const quick = useGame((s) => s.quickMode);
  const motion = useSettings((s) => s.motion);
  const own = useScene((s) => (s.open ? s.plainFor[sceneKey(s.open)] : undefined));
  return own ?? plainByDefault(quick, motion);
}
