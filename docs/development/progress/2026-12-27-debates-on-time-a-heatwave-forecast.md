# Debates on time, a heatwave forecast, and the big moments face to face

**Date:** 2026-12-27
**Status:** Done.

The three things the owner approved after the playtest of 2026-12-26 ("Yes let's do it"). Decisions: [DEC-120](../../design/decisions/DEC-120.md) (it revises one answer of DEC-112) and [DEC-121](../../design/decisions/DEC-121.md).

- **Missing debates.** A rival's debate could be announced, prepared for, and never open, because only one scene was allowed in each chapter. An announced scene can now be held on any day until its last. Over 64 careers of 45 turns, 20 of 64 rival debates could never be held; now none.
- **The heatwave warning.** The forecast is a warning you can act on, and it had usually passed before the player's next turn: 41 of 49 were missed. Now none of 41 are.
- **The big moments on the conversation screen.** Someone says it to the player's face, and the figures follow: how a crisis ended (36 endings, each with a line from one of its people), the first law, election night counted in parts with the opponent's and the party's words, the last word in a debate, and every decision.
- **Who asks.** 30 of the 78 decisions had no scene and named nobody who was asking. Each has an asker now, with a line. The validator refuses a crisis ending, a scene or a decision that nobody speaks for.
- **Nothing new is simulated for the third part:** the speakers, lines and count are worked out in the views, so the save format stays at 69.
- **Tests:** `mandate-wasm/tests/moments.rs`, `web/e2e/moments.spec.ts` (phone and desktop), `Moments.test.tsx`, `DecisionSheet.test.tsx`, and validator tests in `mandate-content/tests/{arcs,exchange,narrative}.rs`.
