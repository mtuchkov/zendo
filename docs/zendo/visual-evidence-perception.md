---
status: "approved"
approved: "2026-12-10"
revision: "1"
date: "2026-12-10"
parent: "zendo.md"
prev: "visual-evidence-snapshots.md"
next: "visual-evidence-guidelines.md"
level: "the perception tests: what the user can notice in time, the guidelines, and the GIF evidence"
note: "From issue #122 and the answers of the user on 2026-12-10. On 2026-12-10 the user narrowed EVID-43: the progress of an external process needs no stop, and a move of the focus is a stop. The guidelines come only from research or from standards that rest on research (User, 2026-12-10)."
---

# Visual evidence: perception

Parent: [zendo](zendo.md). Siblings: [Visual evidence](visual-evidence.md),
[The pictures](visual-evidence-pictures.md), [The snapshots](visual-evidence-snapshots.md) and
[The guidelines](visual-evidence-guidelines.md), the research and its sources. The
time that the user waits for the result of an action is in
[Responsiveness](responsiveness.md).

## Perception tests

A perception test is a scenario whose snapshot keeps the time between its frames: an animation, a
short state, a blink. Only a perception test makes a GIF, because a GIF is heavier (User,
2026-12-10). It checks its times against [the guidelines](visual-evidence-guidelines.md). The
design values of zendo are in the [timing skill](../../.skills/ui-timing/SKILL.md).

## Detailed requirements

| ID      | Pattern  | Requirement | Source |
| ------- | -------- | ----------- | ------ |
| EVID-35 | Event    | When a change alters what the user perceives over time, the change shall come with a perception test, and the workflow shall show its snapshot as a GIF. | User, 2026-12-10 |
| EVID-36 | Unwanted | If a state that a perception test names as one to notice stays on the screen less than 200 ms, the slow end of one cycle of the perceptual processor, then the perception test shall fail. | Derived; Card, Moran and Newell 1983 |
| EVID-37 | Unwanted | If an area of the screen shows more than 3 general flashes, or more than 3 red flashes, in any second, as WCAG 2.2 defines them, then the perception test shall fail. | Design; WCAG 2.3.1 and 2.3.2 |
| EVID-38 | Unwanted | If a short message that a perception test names stays on the screen less than 200 ms plus 343 ms for each of its words, the slow end of silent reading, then the perception test shall fail. | Derived; Card, Moran and Newell 1983; Brysbaert 2019 |
| EVID-39 | Ubiquitous | The GIF of a perception test shall show each frame for its time in the snapshot, rounded half up to 10 ms and at least 20 ms, and shall mark a frame that is shorter than 20 ms in the snapshot. | Design; GIF89a; Mozilla bug 232822; WebKit bug 26455 |
| EVID-41 | Unwanted | If a perception test names two changes to notice and the second change is gone from the screen less than 700 ms after the first change came, the end of the blink with a margin (500 ms) plus a slow cycle of perception (200 ms), then the perception test shall fail. | Derived; Raymond, Shapiro and Arnell 1992; Card, Moran and Newell 1983 |
| EVID-42 | Event    | When the agent sets a value of the timing skill from practice that differs from a value of research or derived from it, the agent shall show both values as an A/B pair of GIFs in one comment of the draft pull request, so that the user chooses. | User, 2026-12-10 |
| EVID-43 | Unwanted | If a motion that starts by itself runs longer than 5 s beside other content, the perception test does not name it as the progress of an external process, and no action of the user, such as a move of the focus, stops it, then the perception test shall fail. | User, 2026-12-10; WCAG 2.2.2 |

### Tests

**`a_short_state_fails_its_perception_test`** (unit test; verifies EVID-36, EVID-38)

- Given a state to notice that shows 150 ms, and a message of 3 words that shows 1 s.
- When the perception test runs.
- Then it fails and names both, with the limits of 200 ms and 1,229 ms.

**`a_fast_blink_fails_its_perception_test`** (unit test; verifies EVID-37)

- Given an area that flashes 4 times in one second, by a change of relative luminance of 0.5, and
  an area that flashes 3 times.
- When the perception test runs.
- Then it fails and names the first area only.

**`a_second_change_in_the_blink_fails`** (unit test; verifies EVID-41)

- Given second changes to notice that show from 100 to 350 ms, from 300 to 650 ms and from 300 to
  700 ms after the first.
- When the perception tests run.
- Then the first two fail, and the third passes; none fails EVID-36.

**`a_gif_keeps_the_times_of_its_frames`** (unit test; verifies EVID-35, EVID-39)

- Given a snapshot with frames of 10 ms, 120 ms, 600 ms and 125 ms.
- When the renderer draws the GIF.
- Then the frames show for 20 ms (marked), 120 ms, 600 ms and 130 ms.

**`a_long_motion_needs_a_stop`** (unit test; verifies EVID-43)

- Given, each for 6 s beside text: a pulse that nothing stops, a pulse that stops when the focus
  moves to its session, and a spinner named as the progress of a working agent.
- When the perception tests run.
- Then only the first fails.
