---
name: ui-timing
description: Use when designing or changing what the screen of zendo shows over time - a busy
  mark, a message, a pulse, a blink, scrolling, the hover of the mouse, text that streams into the
  transcript - and when setting a timing value of the screen.
---

# Timing of the screen

This skill gives the timing values that the design of a panel of zendo starts from. The Design
sections of the specifications refer to it. Its status is draft until the user reviews it. The
perception tests check the values that come from research
([Perception](../../docs/zendo/visual-evidence-perception.md), EVID-36, EVID-37, EVID-38 and
EVID-41).

Each value has a strength:

- **Research**: an experiment, a model from experiments, or a meta-analysis.
- **Synthesis**: a summary of research by its authors, such as the limits of 0.1 s, 1 s and 10 s.
- **Derived**: a limit that this project takes from research; the row names the research.
- **Standard**: a standard that rests on research.
- **Practice**: a value of design systems and of common terminal programs. A practice value is a
  default. Where it differs from a research value, the draft pull request shows both as an A/B
  pair of GIFs, and the user chooses (EVID-42).

## Values

| Moment | Value | Strength | Source |
| ------ | ----- | -------- | ------ |
| The screen answers a key or a click | the next frame, at most 100 ms | Synthesis | Card, Robertson and Mackinlay 1991; Nielsen 1993; [Responsiveness](../../docs/zendo/responsiveness.md) |
| A busy mark shows | when the action takes more than 1 s | Derived | Nielsen 1993: below 1 s no special feedback is needed |
| A busy mark, once shown, stays | at least 200 ms | Derived | Card, Moran and Newell 1983 |
| Progress shows as a percent or as steps | when the action takes more than 10 s | Synthesis | Card, Robertson and Mackinlay 1991; Nielsen 1993; Myers 1985 on percent-done marks |
| A short message stays | at least 200 ms plus 343 ms for each word | Derived | Brysbaert 2019; EVID-38 |
| A message that leaves by itself | a way to keep it longer | Standard | WCAG 2.2, 2.2.1 |
| An error message stays | until the user acts on it | Practice | Common design systems |
| A second change that the user must notice | stays until at least 700 ms after the first, or the two merge into one | Derived | Raymond, Shapiro and Arnell 1992; EVID-41 |
| An area flashes (general or red flash) | at most 3 times in any second | Standard | WCAG 2.2, 2.3.1 and 2.3.2; EVID-37 |
| Motion that runs beside other content for more than 5 s | a setting stops it | Standard | WCAG 2.2, 2.2.2 |
| One frame of a spinner | 80 to 120 ms | Practice | Common terminal spinners |
| The cursor blinks | 530 ms on, 530 ms off | Practice | The default of common terminals |
| A pulse that draws attention | one period of at least 1 s | Practice | Common design systems |
| An overlay or a panel moves in | no motion in a terminal; if it moves, 100 to 200 ms, at most 300 ms | Practice | Val Head; Material motion; SAP Fiori |

## Rules of thumb

- Prefer no motion. A terminal draws in cells, and a move of a few cells reads as a jump, not as a
  motion. A change of color or of weight shows a change of state better.
- Merge changes. When two states would follow each other within 700 ms, show the end state only.
- Keep the busy mark quiet. A spinner is one cell or a few cells; it changes its glyph, not the
  brightness of an area, so it is no flash in the sense of WCAG.
- Give time to read. A message that leaves by itself stays at least its reading time (EVID-38),
  and the user can keep it longer; a message that needs an answer stays until the answer.
- Let the user stop motion. A pulse or an animation that runs longer than 5 s next to other content
  has a setting that stops it.
- Keep the hover still. A mark under the mouse changes only when the mouse moves onto another
  target, not on each cell; a move of the mouse with no button redraws nothing else. A hover that
  changes on each cell flashes more than 3 times a second (EVID-37) with states shorter than
  200 ms (EVID-36).
- Scroll with the wheel. One step of the wheel moves the view by the same number of lines, in the
  next frame (at most 100 ms), with no jump and no redraw of other areas.
- Keep the place of the reader. When new text comes into the transcript and the user has scrolled
  up, the view stays, and a mark shows the number of new lines. When the user reads the end, the
  view follows, but the first line of the new text stays on the screen: a jump past text that the
  user has not read loses the place, because the slow reader needs 343 ms a word (EVID-38).

## A/B candidates

These practice values differ from a value of research or derived from it. A change that sets one of
them shows both values as an A/B pair (EVID-42):

| Moment | Research or derived | Practice |
| ------ | ------------------- | -------- |
| A busy mark, once shown, stays | 200 ms, the slow end of one cycle of perception | 500 ms, the minimum time of a loading mark in design systems |
| A short message of one word stays | 543 ms, the reading time at the slow end | about 3 s (SAP Fiori), 4 to 10 s (Material snackbar) |

## Sources

The research sources are in [Perception](../../docs/zendo/visual-evidence-perception.md).
In addition:

- Nielsen, Usability Engineering, Academic Press, 1993: the limits of 0.1 s, 1 s and 10 s.
- Myers, The importance of percent-done progress indicators for computer-human interfaces, CHI 1985.
- Val Head, [How fast should your UI animations be?](https://valhead.com/?p=2978)
- SAP, [Fiori design: timing](https://www.sap.com/design-system/fiori-design-web/v1-154/foundations/interaction/timing).
- Material Design, the guidelines of motion and duration.
