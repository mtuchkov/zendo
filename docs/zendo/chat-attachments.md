---
status: "approved"
approved: "2026-12-15"
revision: "1"
date: "2026-12-15"
parent: "zendo.md"
prev: "chat-text-chips.md"
next: "chat-settings.md"
level: "the attachments of the chat input: dropped and pasted files, pasted images, their names, and how they go to the agent"
note: "Split from chat.md on 2026-12-15, to keep each document within two pages. The requirement text is unchanged; chat.md is approved, and these requirements were part of it. Approved by the user on 2026-12-15 (#323)."
---

# Attachments of the chat input

The chat input is in [Chat](chat.md). Text and file chips are in
[Text and file chips](chat-text-chips.md), and what the user sees of an image chip before the
question goes in [Chips of the chat input](chat-chips.md).

**Attachments.** When the user drops files on the terminal, or pastes their paths, the chat input
gets one chip for each file: `[image name]` for an image, `[file name]` for any other file. `ctrl-v`
in the chat pastes an image from the clipboard as an `Image #1` chip, then `Image #2`, and so on;
when the name model has named the image, the chip says `Image: <name>`. zendo sends an image as
image data when the agent takes images, and every other file as a link to it.

## Detailed requirements

| ID        | Pattern    | Requirement | Source |
| --------- | ---------- | ----------- | ------ |
| CLAUDE-16 | Event      | When the user drops or pastes the paths of existing files into the chat input, the system shall show one chip for each file and send the files with the question. | User, 2026-11-12 |
| CLAUDE-17 | Event      | When the user pastes an image from the clipboard into the chat input, the system shall save it and show it as an `Image #n` chip, where n is the lowest number that no chip in the input has. | User, 2026-11-12 |
| CLAUDE-37 | Event      | When the user pastes an image from the clipboard into the chat input, the system shall ask the model that `[name_models]` names (NAMES-12) for a name of 1 to 3 words of what the image shows, without a message in the thread. | User, 2026-11-14 |
| CLAUDE-38 | Event      | When the name of a pasted image comes while its chip is in the chat input, the system shall label the chip `Image: <name>`, unique in the input. | User, 2026-11-14 |
| CLAUDE-39 | Unwanted   | If the agent takes no images or gives no name, then the system shall keep the label `Image #n`. | User, 2026-11-14 |
| CLAUDE-18 | Optional   | Where the agent takes images, the system shall send an attached image as image data; otherwise as a link to the file.         | User, 2026-11-12 |

Tests that verify detailed requirements: `dropped_files_are_paths_and_nothing_else` and
`a_dropped_macos_screenshot_is_one_file` (CLAUDE-16), `pasted_images_are_numbered_chips`
(CLAUDE-17), `a_pasted_image_gets_its_name_from_the_name_model` (mock agent; CLAUDE-37, CLAUDE-38,
CLAUDE-39), `images_and_files_go_with_the_prompt` (mock agent; CLAUDE-16, CLAUDE-18).
