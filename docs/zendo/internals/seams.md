---
status: "draft"
revision: "4"
date: "2026-12-24"
parent: "internals.md"
prev: "pillars.md"
level: "the seven flows between the pillars, the owner of each decision, and the requirements that the flows still need"
note: "Steps S1 and S2 of the plan of real boundaries (#177), traced from the code of boundaries/base on 2026-12-23, with decision D7, three pillars (User, 2026-12-23 (D7)). Auto-approved for the final review of the user (2026-12-23): the owners, the proposed requirements and the open points wait for that review. Revision 2, after the pilot of seam 2 (step S4, 2026-12-24): the owner of the data decides, and a seam module exists only where one decision needs the data of two pillars (option 1). Auto-approved for the final review of the user (2026-12-24). Revision 3 (step S5, 2026-12-24): seam 7 has no seam module: each question of the quit is decided by the owner of its data, and the root passes the quit on, the documents first. Seam 5: the media group ends the blinks, with what the user sees as facts. Revision 4 (step S5, round 2, 2026-12-24): no module of seams/; where one decision needs the data of two pillars, the nearest common parent, the root, decides (COMP-3). Auto-approved for the final review of the user (2026-12-24)."
---

# Seams between the pillars

Parent: [Internals of the TUI](internals.md). Related: [Pillars over a shared platform](pillars.md).

## What a seam is

A seam is a flow that needs two or more pillars: documents, agent and code navigation. Screen and
input is the ground under them: the session that the user sees, the layout, the keys, the overlays.

Each decision has one owner (Design):

1. A pillar does not know another pillar.
2. The owner of the data decides
   ([ADR 0048](../../architecture/decisions/0048-opaque-modules-and-decisions-with-their-data.md)),
   with facts of the ground and the messages of the other pillars. A change in another pillar goes
   out as a message.
3. The core has no module of seams. Where one decision needs the data of two pillars, the nearest
   common parent, the root, decides (COMP-3).
4. Else the root decides nothing: it passes messages on.

## The seven seams

| # | Seam | Root decides | Pillars decide |
| - | ---- | ----------- | -------------- |
| 1 | The user asks the agent about the text in front of them | the prompt: the note in front and the thread of the agent | docs: place, context, save, the mark, which ends at the turn that the agent tells; agent: queue, fork |
| 2 | The agent changes a file that is open | none | agent: an ended tool call or turn tells a reload; docs: load, merge, conflict, session of a look, focus, look, undo after a save, a move from outside |
| 3 | The agent works on a note: review, recap, title, front matter, names | none | agent: jobs, prompts, queues, names; docs: what a document needs, with its text; recap candidates; an answer as a change; a late title |
| 4 | The user follows a link or a name | none | docs: link or definition at the pointer, search, open, tabs, history; codenav: request, places; agent: its texts, the end of its step |
| 5 | Something needs an answer while the user types elsewhere | none | agent: question, answer; media: the blinks; docs: conflict; the ground: overlays, keys |
| 6 | A message or a fork moves work between sessions | none | agent: board, the target, forks, checkout, with the rules text that docs tells in a message; docs: follow the session |
| 7 | The user quits with unsaved text, a busy agent or terminals | none | docs: saves, a failed write, a text in no file stops once; agent: processes, terminals, a running turn, the quit off |

## Proposed revisions

| ID | Text now | Proposed text |
| -- | -------- | ------------- |
| NOTE-27 | When the answer ends, or the user presses `esc` in the chat or in the note, the system shall remove the arrow. | When the turn of the first question that the user sends from the chat input after the action ends, or the user presses `esc` in the chat or in the note, or the agent exits, the system shall remove the arrow; if that question goes back into the chat input, the system shall wait for the next question that the user sends. |
| COMMAND-7 | When one action of the user saves a note and sends a question to the agent, the runtime shall send the question only after the write of the note ended. | When one action of the user saves a note and sends a question to the agent, or a message of the board goes to the agent, the runtime shall send it only after each write of a note that waits has ended. |

## Proposed requirements

No ID until the review of the user (Design).

| # | Pattern | Proposed requirement | Seam |
| - | ------- | -------------------- | ---- |
| 1 | Unwanted | If the file of the document in write mode is deleted outside zendo, then the system shall keep the document and its unsaved text open. | 2 |
| 2 | Event | When the file of the document in write mode is renamed outside zendo, the system shall keep the document open under the new name. | 2 |
| 3 | Unwanted | If the text of a document changed after the agent started its review, then the system shall show no mark of the review on a changed line. | 3 |
| 4 | Unwanted | If the agent exits while a review or a front matter job waits, then the system shall ask the job again when the agent runs again. | 3 |
| 5 | Event | When a turn of the agent ends or the user stops it, the system shall close each open question and permission request of that turn, answer each as cancelled to the agent, and send no later answer of the user to it. | 5 |
| 6 | Event | When the agent changes a file that is open, the system shall show the change in the document before the turn ends. | 2 |
| 7 | Unwanted | If the system cannot deliver a message of the board, then the system shall keep the message in the inbox and tell the user. | 6 |
| 8 | Ubiquitous | The system shall stop no process at the quit until the user has answered each question of the quit. | 7 |
| 9 | Unwanted | If the user quits zendo while a turn of the agent runs, then the system shall ask the user before it stops the turn. | 7 |
| 10 | Ubiquitous | No module of a pillar of the core shall name a type of another pillar. | all |
| 11 | Ubiquitous | The root of the core shall make each decision that needs the data of two pillars, and no other decision about the data of a pillar. | all |
| 12 | Ubiquitous | The core shall hold no module of seams. | all |

## Known defects

- The moves outside of write mode in `docs/library.rs` cite TOOLS-16 for proposed requirements 1
  and 2.

## Open points

| Open question | Affects | Answered by |
| ------------- | ------- | ----------- |
| Say it here from the float: the context names the note of the float, the prompt names the note behind it (TOOLS-16). Default: the note of the float, which the user sees. | Seam 1 | User |
| Do the documents follow the worktree of a fork, as they follow a session (ADR 0046)? Default: yes. | Seam 6 | User |
| ADR 0045 (approved) needs a change for User, 2026-12-23 (D7): three pillars, the ground, two plain modules, the root deciding a choice of two pillars, the overlays in `screen`. Default: a new ADR that amends it. | ADR 0045, PILLAR-1 | User |
