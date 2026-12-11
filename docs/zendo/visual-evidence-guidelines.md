---
status: "draft"
revision: "1"
date: "2026-12-10"
parent: "zendo.md"
prev: "visual-evidence-perception.md"
level: "the guidelines of perception that the perception tests rest on, with their research and sources"
note: "Draft from issue #122 and the answers of the user on 2026-12-10. Not reviewed by the user. Split from visual-evidence-perception.md to keep each document within 1,000 words. It holds no requirement."
---

# Visual evidence: the guidelines of perception

Parent: [zendo](zendo.md). Siblings: [Perception](visual-evidence-perception.md), the requirements
that rest on these guidelines; [Visual evidence](visual-evidence.md);
[The pictures](visual-evidence-pictures.md); and [The snapshots](visual-evidence-snapshots.md).

## Guidelines

Each guideline comes from research or from a standard on research, never from design practice; the
last row is a fact of the format. A limit that a requirement takes from a guideline is "Derived".

| Guideline | Value | Kind | Source |
| --------- | ----- | ---- | ------ |
| One cycle of the perceptual processor | about 100 ms, from 50 to 200 ms | Model from experiments | Card, Moran and Newell 1983 |
| Response times of a conversation with a computer | 0.1 s and 2 s | Analysis | Miller 1968 |
| A reaction feels instant; the flow of thought holds; the attention holds | 0.1 s; 1 s; 10 s | Synthesis | Card, Robertson and Mackinlay 1991; Nielsen 1993 |
| A second target in a fast stream of masked pictures is often missed (attentional blink) | about 180 to 450 ms after the first | Experiment | Raymond, Shapiro and Arnell 1992 |
| Silent reading of adults | 238 words a minute on average; most adults read non-fiction at 175 to 300 | Meta-analysis of 190 studies | Brysbaert 2019, abstract |
| General flash: a pair of opposite changes of relative luminance by 0.1 or more of the maximum, the darker state below 0.80; red flash: a pair of opposite changes that involves a saturated red | at most 3 in any second | Standard from research on photosensitive seizures | WCAG 2.2, 2.3.1 and 2.3.2 |
| Motion that starts by itself, lasts more than 5 s and runs with other content | a way to pause, stop or hide it | Standard | WCAG 2.2, 2.2.2 |
| Content that leaves after a time | a way to keep it longer | Standard | WCAG 2.2, 2.2.1 |
| The delay of a GIF frame | steps of 10 ms; Firefox and WebKit show a delay of 10 ms or less as 100 ms | Format; behavior of browsers | GIF89a; Mozilla bug 232822; WebKit bug 26455 |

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
- CompuServe, Graphics Interchange Format, Version 89a, 1990;
  [Mozilla bug 232822](https://bugzilla.mozilla.org/show_bug.cgi?id=232822) and
  [WebKit bug 26455](https://bugs.webkit.org/show_bug.cgi?id=26455) (fixed in 2010) on the shortest
  delay.
