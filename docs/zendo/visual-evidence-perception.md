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

A perception test is a scenario whose snapshot keeps the time between its frames. It shows what the
user perceives over time: an animation, a short state, a blink, a change that comes too fast to
notice. Only a perception test makes a GIF; each other change shows as PNG pictures, because a GIF
is heavier (User, 2026-12-10). A perception test checks its times against the guidelines below. The
design values of zendo that rest on these guidelines and on design practice are in the
[timing blueprint](../guides/ui-timing-blueprint.md).

## Guidelines

Each guideline comes from research or from a standard that rests on research. A value of design
practice is no guideline here.

| Guideline | Value | Kind | Source |
| --------- | ----- | ---- | ------ |
| One cycle of perception | about 100 ms, from 50 to 200 ms | Model from experiments | Card, Moran and Newell 1983 |
| A reaction feels instant; the flow of thought holds; the attention holds | 0.1 s; 1 s; 10 s | Research | Miller 1968; Card, Robertson and Mackinlay 1991 |
| A second change that comes 200 to 500 ms after a first one is often missed (attentional blink) | 200 to 500 ms | Experiment | Raymond, Shapiro and Arnell 1992 |
| The meaning of a picture can be caught from one short frame | from 13 ms | Experiment | Potter and others 2014 |
| Silent reading of adults | 238 words a minute, about 252 ms a word | Meta-analysis of 190 studies | Brysbaert 2019 |
| Flashes of an area (a flash is a pair of opposite changes of relative luminance of 10 % or more, the darker state below 0.80) | at most 3 in any second | Standard from research on photosensitive seizures | WCAG 2.2, 2.3.1 and 2.3.2 |
| Motion that starts by itself, lasts more than 5 s and runs with other content | a way to pause, stop or hide it | Standard | WCAG 2.2, 2.2.2 |

## Detailed requirements

| ID      | Pattern  | Requirement | Source |
| ------- | -------- | ----------- | ------ |
| EVID-35 | Event    | When a change alters what the user perceives over time, the change shall come with a perception test, and the workflow shall show its snapshot as a GIF. | User, 2026-12-10 |
| EVID-36 | Unwanted | If a state that a perception test names as one to notice stays on the screen less than 200 ms, the slowest cycle of perception, then the perception test shall fail. | Design; Model Human Processor |
| EVID-37 | Unwanted | If an area of the screen flashes more than 3 times in any second, where a flash is a pair of opposite changes of relative luminance of 10 % or more with the darker state below 0.80, then the perception test shall fail. | Design; WCAG 2.3.2 |
| EVID-38 | Unwanted | If a short message that a perception test names stays on the screen less than 200 ms and 252 ms for each of its words, then the perception test shall fail. | Design; Card, Moran and Newell 1983; Brysbaert 2019 |
| EVID-41 | Unwanted | If a perception test names two changes to notice and the second comes 200 to 500 ms after the first, then the perception test shall fail. | Design; Raymond, Shapiro and Arnell 1992 |
| EVID-42 | Event    | When a value of the timing blueprint differs from a guideline of research, the draft pull request shall show both values as an A/B pair of GIFs in one comment, so that the user chooses. | User, 2026-12-10 |
| EVID-39 | Ubiquitous | The GIF of a perception test shall show each frame for its time in the snapshot, at least 20 ms, and shall mark a frame that is shorter in the snapshot. | Design |

### Tests

**`a_short_state_fails_its_perception_test`** (unit test; verifies EVID-36, EVID-38)

- Given a scenario where a state to notice shows for 150 ms and a message of 3 words for 600 ms.
- When its perception test runs.
- Then it fails and names both, with their times and the limits of 200 ms and 956 ms.

**`a_fast_blink_fails_its_perception_test`** (unit test; verifies EVID-37)

- Given a scenario where an area goes from dark to light and back 4 times in one second, and
  another area 3 times.
- When its perception test runs.
- Then it fails, names the first area and the count 4, and does not name the second area.

**`a_second_change_in_the_blink_fails`** (unit test; verifies EVID-41)

- Given a scenario with two changes to notice, 300 ms apart, and another with two 700 ms apart.
- When their perception tests run.
- Then the first fails and names both changes; the second passes.

**`a_gif_keeps_the_times_of_its_frames`** (unit test; verifies EVID-35, EVID-39)

- Given the snapshot of a perception test with frames of 10 ms, 120 ms and 600 ms.
- When the test renderer draws the GIF.
- Then the frames show for 20 ms (marked), 120 ms and 600 ms.

## Sources

- Card, Moran and Newell, The Psychology of Human-Computer Interaction, Erlbaum, 1983: the Model
  Human Processor.
- Miller, Response time in man-computer conversational transactions, AFIPS Fall Joint Computer
  Conference, 1968.
- Card, Robertson and Mackinlay,
  [The Information Visualizer](https://courses.ischool.berkeley.edu/i213/s99/Readings/p181-card.pdf),
  CHI 1991; summed up by Nielsen,
  [Response Times: The 3 Important Limits](https://www.nngroup.com/alertbox/response-times.html).
- Raymond, Shapiro and Arnell, Temporary suppression of visual processing in an RSVP task: an
  attentional blink?, Journal of Experimental Psychology: Human Perception and Performance, 1992.
- Potter, Wyble, Hagmann and McCourt,
  [Detecting meaning in RSVP at 13 ms per picture](https://pubmed.ncbi.nlm.nih.gov/24374558/),
  Attention, Perception, and Psychophysics, 2014.
- Brysbaert, How many words do we read per minute? A review and meta-analysis of reading rate,
  Journal of Memory and Language 109, 2019,
  [doi:10.1016/j.jml.2019.104047](https://doi.org/10.1016/j.jml.2019.104047).
- W3C, [Understanding SC 2.3.1](https://www.w3.org/WAI/WCAG22/Understanding/three-flashes-or-below-threshold.html)
  and [Understanding SC 2.2.2](https://www.w3.org/WAI/WCAG22/Understanding/pause-stop-hide).
