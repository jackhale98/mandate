# The game in the landing page's look

**Date:** 2026-12-26
**Status:** done. Asked for by the owner on 2026-12-26: the notebook, the panels, the menu screens and the map take the landing page's look; conversations and debates keep theirs. It replaces the earlier order (mock-ups agreed first): the owner left the choices to what the present UI suggests, and judges the built screens.

## The look
- **One palette.** `web/src/theme.css` has the landing page's names and values (`web/landing/src/styles.css`) and gives them their roles in the game. `theme.test.ts` holds the two palettes together, the two light blocks to each other, and every text colour to 4.5:1 on each ground.
- **Type.** Georgia for headings, names, figures and story text. The system font for what is used rather than read: buttons, fields, small print, labels, tables and dense rows. Section labels are small spaced capitals.
- **Form.** Paper, ink and rules in place of rounded cards. A sheet is a page with an ink edge and a double rule under its head; its cards are sections under one rule. A card on its own is an ink-ruled box. What is chosen is a block of ink. The main action has the landing page's button with its hard shadow. Lists are ruled with dots.
- **The maps.** The town's and the country's art is unchanged. Their labels are printed on paper with square corners, and their bars, legends and lists follow the panels.
- **The career card** is a front page in a double frame (the owner's queue of 2026-11-26).

## Conversations and debates
They keep their look exactly. `.dlg-layer` (`web/src/components/talk/talk.css`) sets back what they share with the rest. Checked against the build before: every computed style of every element in ten steps of a talk and three states of a debate, on phone and desktop, dark and light. No difference.

## Fixed on the way (audit §4)
- The recap's text is no longer squeezed by the "Why?" button.
- The town map's layer menu is styled.
- Status colours have light values, all at 4.5:1 or more.
- `.error` has a style.
- The dock button's glyph is centred.
- A place's long name is no longer squeezed by the "slots left" tag.

## Left
The rest of audit §4 (clarity and layout) is open.
