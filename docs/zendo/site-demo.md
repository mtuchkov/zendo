---
status: "draft"
revision: "1"
date: "2026-12-15"
parent: "zendo.md"
prev: "site.md"
next: "lofi.md"
level: "the demo and the music of the landing page: what plays when the visitor does nothing, and how the music starts and stops"
note: "Split from site.md on 2026-12-15, to keep each document within two pages. The requirement text is unchanged. Not reviewed by the user."
---

# Demo and music of the landing page

Sources: the requests of the user on 2026-11-13. The page, the field, the glyphs and the buttons
are in [Landing page](site.md); the music of zendo itself is in [Lofi music](lofi.md).

When the visitor does nothing, the page shows how `a` works: it selects "See it in action", opens
the chat, asks "how?", and the agent answers with the install command. The music is on by default
and starts at the first input that the browser allows.

## Detailed requirements

| ID       | Pattern    | Requirement | Source |
| -------- | ---------- | ----------- | ------ |
| DEMO-1   | State      | While the visitor does nothing, the page shall from time to time select "See it in action", press `a`, ask "how?", and let the agent answer with the install command. | User, 2026-11-13 |
| DEMO-2   | Event      | When the visitor clicks "See it in action", the page shall run the demo at once. | Design |
| DEMO-3   | Unwanted   | If the chat of the demo is open, then a move of the mouse shall not close it or stop the answer. | User, 2026-11-13 |
| DEMO-4   | Event      | When the visitor started the demo, the chat shall stay open until the visitor closes it. | User, 2026-11-13 |
| MUSIC-1  | Ubiquitous | The music shall be on by default, and it shall start at the first click, touch or key that the browser allows. | User, 2026-11-13 |
| MUSIC-2  | Event      | When the visitor presses `m` or the music button, the page shall stop the music if it plays, and start it otherwise. | User, 2026-11-13 |
| MUSIC-3  | Ubiquitous | The music shall play without breaks until the visitor stops it, also in a background tab. | User, 2026-11-13 |
| MUSIC-4  | State      | While the music plays, the caret shall blink on the beat and a drop shall fall beside a stone on each bar. | User, 2026-11-13 |

## Open points

| Open question | Affects | Answered by |
| ------------- | ------- | ----------- |
| Should a hint tell the visitor that a click starts the music? | MUSIC-1 | User |
