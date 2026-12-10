---
status: "draft"
revision: "1"
date: "2026-12-10"
parent: "zendo.md"
prev: "visual-evidence-snapshots.md"
level: "the perception tests: what the user can notice in time, the guidelines, and the GIF evidence"
note: "Draft from issue #122 and the answers of the user on 2026-12-10. Not reviewed by the user. The IDs are proposals until the review."
---

# Visual evidence: perception

Parent: [zendo](zendo.md). Siblings: [Visual evidence](visual-evidence.md),
[The pictures](visual-evidence-pictures.md) and [The snapshots](visual-evidence-snapshots.md). The
time that the user waits for the result of an action is in
[Responsiveness](responsiveness.md).

## Perception tests

A perception test is a scenario whose snapshot keeps the time between its frames. It shows what the
user perceives over time: an animation, a short state, a blink, a change that comes too fast to
notice. Only a perception test makes a GIF; each other change shows as PNG pictures, because a GIF
is heavier (User, 2026-12-10). A perception test checks its times against the guidelines below.

## Guidelines

| Guideline | Value | Strength | Source |
| --------- | ----- | -------- | ------ |
| A reaction feels instant | at most 100 ms | Research classic | Nielsen, response time limits |
| The flow of thought holds | at most 1 s | Research classic | Nielsen, response time limits |
| The attention holds | at most 10 s | Research classic | Nielsen, response time limits |
| A visual change is perceived | about 230 ms (one cycle of perception) | Model | Card, Moran and Newell, Model Human Processor |
| Flashes of an area | at most 3 in any second | Standard | WCAG 2.2, 2.3.1 and 2.3.2 |
| Motion that runs with other content | a way to stop it after 5 s | Standard | WCAG 2.2, 2.2.2 |
| A transition is followed | 200 to 500 ms | Practice | Design guidance, SAP Fiori timing |
| A short message is read | at least 500 ms on the screen | Practice | SAP Fiori timing |

A value of the strength "Practice" is a default that a measurement can replace.

## Detailed requirements

| ID      | Pattern  | Requirement | Source |
| ------- | -------- | ----------- | ------ |
| EVID-35 | Optional | Where a change alters what the user perceives over time, the change shall come with a perception test, and the workflow shall show its snapshot as a GIF. | User, 2026-12-10 |
| EVID-36 | Unwanted | If a state that a perception test names as one to notice stays on the screen less than 230 ms, then the perception test shall fail. | Design; Model Human Processor |
| EVID-37 | Unwanted | If an area of the screen changes between light and dark more than 3 times in any second, then the perception test shall fail. | Design; WCAG 2.3.2 |
| EVID-38 | Unwanted | If a short message that a perception test names stays on the screen less than 500 ms, then the perception test shall fail. | Design; SAP Fiori |
| EVID-39 | Ubiquitous | The GIF of a perception test shall show each frame for its time in the snapshot, at least 20 ms, and shall mark a frame that is shorter in the snapshot. | Design |

### Tests

**`a_short_state_fails_its_perception_test`** (unit test; verifies EVID-36, EVID-38)

- Given a scenario where a state to notice shows for 150 ms and a message for 300 ms.
- When its perception test runs.
- Then it fails and names both, with their times and the limits of 230 ms and 500 ms.

**`a_fast_blink_fails_its_perception_test`** (unit test; verifies EVID-37)

- Given a scenario where an area blinks 4 times in one second.
- When its perception test runs.
- Then it fails and names the area and the count.

**`a_gif_keeps_the_times_of_its_frames`** (unit test; verifies EVID-35, EVID-39)

- Given the snapshot of a perception test with frames of 10 ms, 120 ms and 600 ms.
- When the test renderer draws the GIF.
- Then the frames show for 20 ms (marked), 120 ms and 600 ms.

## Sources

- Nielsen, [Response Times: The 3 Important Limits](https://www.nngroup.com/alertbox/response-times.html).
- W3C, [Understanding SC 2.3.1](https://www.w3.org/WAI/WCAG22/Understanding/three-flashes-or-below-threshold.html)
  and [Understanding SC 2.2.2](https://www.w3.org/WAI/WCAG22/Understanding/pause-stop-hide).
- Val Head, [How fast should your UI animations be?](https://valhead.com/?p=2978), on the Model
  Human Processor.
- SAP, [Fiori design: timing](https://www.sap.com/design-system/fiori-design-web/v1-154/foundations/interaction/timing).
