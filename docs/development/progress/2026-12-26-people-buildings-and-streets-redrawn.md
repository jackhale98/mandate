# People, buildings and streets redrawn

**Date:** 2026-12-26
**Status:** Done (the owner's review of the art is open). Rooms for the places without one follow in their own entry.

The owner asked for people "more distinct and charming", then for an audit of the building and town art and its generation code, then for better art around the town. What was found and what changed is in [PIXEL_ART_TOOL.md, round 10](../../design/research/PIXEL_ART_TOOL.md).

- **People:** new skins, faces, hair, beards, hats and glasses; clothes follow the job, grey hair the age; about a million looks instead of 997; a player who looks like nobody else.
- **Engine:** one new field in the views, `elder`, wherever a person is shown. No simulation result changes.
- **Buildings:** landmarks have their own shapes, signs can be read, and each district builds with its own walls, roofs and heights.
- **Streets:** parked cars, shelters, café tables, sheep, beach huts and the rest; squares that differ; streets that join. The layout version stays 2 (DEC-085's pre-release note): a town in a saved run is laid out afresh, since kept plans belong to one build.
- **Fixed on the way:** roads cut off by a kerb, patches of street on a level of their own, upper windows lost to a sign, asphalt at the end of dirt lanes, floating shadows at the mine, a flood that showed nothing in a district without homes standing, and a browser test that raced the first save (`save-safety.spec.ts`).

Open for the owner: 100 of 115 generated towns have a mine.
