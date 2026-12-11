---
status: "draft"
revision: "1"
date: "2026-12-10"
parent: "zendo.md"
prev: "visual-evidence-snapshots.md"
level: "the perception tests: what the user can notice in time, the guidelines, and the GIF evidence"
note: "Draft from issue #122 and the answers of the user on 2026-12-10. Not reviewed by the user. The IDs are proposals until the review. The guidelines come only from research or from standards that rest on research (User, 2026-12-10)."
---

# Visual evidence: perception

Parent: [zendo](zendo.md). Siblings: [Visual evidence](visual-evidence.md),
[The pictures](visual-evidence-pictures.md) and [The snapshots](visual-evidence-snapshots.md). The
time that the user waits for the result of an action is in
[Responsiveness](responsiveness.md).

## Perception tests

A perception test is a scenario whose snapshot keeps the time between its frames: an animation, a
short state, a blink. Only a perception test makes a GIF, because a GIF is heavier (User,
2026-12-10). It checks its times against the guidelines below. The design values of zendo are in
the [timing blueprint](../guides/ui-timing-blueprint.md).

## Guidelines

Each guideline comes from research or from a standard on research, never from design practice; the
last row is a fact of the format. A limit that a requirement takes from a guideline is "Derived".

| Guideline | Value | Kind | Source |
| --------- | ----- | ---- | ------ |
| One cycle of the perceptual processor | about 100 ms, from 50 to 200 ms | Model from experiments | Card, Moran and Newell 1983 |
| Response times of a conversation with a computer | 0.1 s and 2 s | Analysis | Miller 1968 |
| A reaction feels instant; the flow of thought holds; the attention holds | 0.1 s; 1 s; 10 s | Synthesis | Card, Robertson and Mackinlay 1991; Nielsen 1993 |
| A second target in a fast stream of masked pictures is often missed (attentional blink) | about 180 to 450 ms after the first | Experiment | Raymond, Shapiro and Arnell 1992 |
| Silent reading of adults | 238 words a minute on average, about 175 at the low end of the range for non-fiction | Meta-analysis of 190 studies | Brysbaert 2019 |
| General flash: a pair of opposite changes of relative luminance by 0.1 or more of the maximum, the darker state below 0.80; red flash: a pair of opposite changes that involves a saturated red | at most 3 in any second | Standard from research on photosensitive seizures | WCAG 2.2, 2.3.1 and 2.3.2 |
| Motion that starts by itself, lasts more than 5 s and runs with other content | a way to pause, stop or hide it | Standard | WCAG 2.2, 2.2.2 |
| Content that leaves after a time | a way to keep it longer | Standard | WCAG 2.2, 2.2.1 |
| The delay of a GIF frame | steps of 10 ms; browsers show a delay under 20 ms as 100 ms | Format; behavior of browsers | GIF89a |

## Detailed requirements

| ID      | Pattern  | Requirement | Source |
| ------- | -------- | ----------- | ------ |
| EVID-35 | Event    | When a change alters what the user perceives over time, the change shall come with a perception test, and the workflow shall show its snapshot as a GIF. | User, 2026-12-10 |
| EVID-36 | Unwanted | If a state that a perception test names as one to notice stays on the screen less than 200 ms, the slow end of one cycle of the perceptual processor, then the perception test shall fail. | Derived; Card, Moran and Newell 1983 |
| EVID-37 | Unwanted | If an area of the screen shows more than 3 general flashes, or more than 3 red flashes, in any second, as WCAG 2.2 defines them, then the perception test shall fail. | Design; WCAG 2.3.1 and 2.3.2 |
| EVID-38 | Unwanted | If a short message that a perception test names stays on the screen less than 200 ms plus 343 ms for each of its words, the slow end of silent reading, then the perception test shall fail. | Derived; Card, Moran and Newell 1983; Brysbaert 2019 |
| EVID-39 | Ubiquitous | The GIF of a perception test shall show each frame for its time in the snapshot, rounded half up to 10 ms and at least 20 ms, and shall mark a frame that is shorter than 20 ms in the snapshot. | Design; GIF89a |
| EVID-41 | Unwanted | If a perception test names two changes to notice and the second change is gone from the screen less than 700 ms after the first change came, the end of the blink with a margin (500 ms) plus a slow cycle of perception (200 ms), then the perception test shall fail. | Derived; Raymond, Shapiro and Arnell 1992; Card, Moran and Newell 1983 |
| EVID-42 | Event    | When the agent sets a value of the timing blueprint from practice that differs from a value of research or derived from it, the agent shall show both values as an A/B pair of GIFs in one comment of the draft pull request, so that the user chooses. | User, 2026-12-10 |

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
- Then the frames show for 20 ms (marked), 120 ms and 600 ms; a frame of 125 ms shows for 130 ms.

## Sources

- Card, Moran and Newell, The Psychology of Human-Computer Interaction, Erlbaum, 1983.
- Miller, Response time in man-computer conversational transactions, AFIPS Fall Joint Computer
  Conference, 1968.
- Card, Robertson and Mackinlay,
  [The Information Visualizer, an Information Workspace](https://courses.ischool.berkeley.edu/i213/s99/Readings/p181-card.pdf),
  CHI 1991; Nielsen, Usability Engineering, 1993, summed up in
  [Response Times: The 3 Important Limits](https://www.nngroup.com/alertbox/response-times.html).
- Raymond, Shapiro and Arnell, Temporary suppression of visual processing in an RSVP task: an
  attentional blink?, Journal of Experimental Psychology: Human Perception and Performance, 1992.
- Brysbaert, How many words do we read per minute? A review and meta-analysis of reading rate,
  Journal of Memory and Language 109, 2019,
  [doi:10.1016/j.jml.2019.104047](https://doi.org/10.1016/j.jml.2019.104047).
- W3C, [Understanding SC 2.3.1](https://www.w3.org/WAI/WCAG22/Understanding/three-flashes-or-below-threshold.html),
  [Understanding SC 2.2.2](https://www.w3.org/WAI/WCAG22/Understanding/pause-stop-hide) and
  [Understanding SC 2.2.1](https://www.w3.org/WAI/WCAG22/Understanding/timing-adjustable).
- CompuServe, Graphics Interchange Format, Version 89a, 1990.
