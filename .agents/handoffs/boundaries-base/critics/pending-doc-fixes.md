# Doc fixes to fold into the next integration (handoff only)

Source: `/data0/tmp-s4/critic-int-s5.md`.

- Done on `boundaries/base`. F1. The handoff says that two S5 probes timed out and may be defects. That is wrong. Both probes were set up wrongly, so neither is a defect:
  - The heading link in a new note: the cursor sat on row 2, but the typed lines start on row 2 after `# \n\n` (FLOAT-17). With the cursor on the link, on row 4, the jump works.
  - The ctrl-click after a new line: the mock language server answered only at the old position (LSP-17). zendo itself sent the right position, and NAV-8 shows "no definition".

  The evidence is in `/data0/tmp-s4/probe-defects/0001-*.patch`. Replace the entry with this verdict.
- Done on `boundaries/base`. N2. The handoff entry of the S4 decision still names seam modules for `say` and `quit`. Change it so that it names no seam module.

## From the S6 agent critic (critic-s6-agent.md)
- Done on `boundaries/base`. F6: when you integrate `s6-agent2`, fold the fixup commits cf674356 (import order) and cf3205b5 (forks doc test) into the commits they fix, so that every commit passes fmt and the doc tests for bisect.
- Done (the agent pillar after pass 11, in the docs(plan) commit of the integration of passes 6–11). F8: the plan's S6 line shall state the state of the agent pillar: closed, the number of names, and what is left (the chat-view decisions, `ui/thread*`, the `cfg(test)` re-exports, Background/AgentLog), with pass 3 in work.

## From the docs critic (critic-s6-docs.md)
- F3: the message of commit 9bbaa479 says that a test now compares debug text, but no commit makes that change. When you integrate `s6-docs`, reword the message so that it claims only what the commit does.

## From the docs pass-2 critic (critic-s6-docs2.md)
- L2: the message of a8175117 says "the graph does not change", but the `app-graph.*` files change. It also gives the unnameable types as 36→31; the critic counts 34→31. Reword it when you integrate.
- The S6 line of the plan needs an entry for the docs pillar: it is closed, give its name count and the gaps that are left. Do the same for the agent pillar after passes 3–6. (The agent part is done; the docs part is open.)

## For the next integration critic
- Done: [critic-s6-integrate-agent.md](critic-s6-integrate-agent.md) reviewed both; its findings F4 and F5 are fixed in the current files. Two doc commits on boundaries/base had no critic yet: cc3397a5 docs(plan) (the agent state after passes 3–5, the user's decisions of 2026-12-25, and the rewrite of the ~30-names lines in S6 and D-S6-2) and dae773e9 docs(handoff) (the entry for passes 3–5). Review them in the next integration critic.

## From docs pass 3
- Commits 3ceb6216 and 63d8ae97 of s6-docs3 fail the doc tests on their own. 1fef107a fixes them. When you integrate, fold 1fef107a into the commits it fixes, so that each commit passes the doc tests.
- Docs pass-3 critic, F3: the S6 line of the plan shall list the docs pillar state (38 names after pass 3, then the count after pass 4) and what is left.
- Done in the integration of agent passes 6–11 (now `85c93333` and `de74bc83`). Agent pass-7 critic F2: the body of b859fe8b says that the Scan/Stop split stops every mix-up, but the `perform` arm, which returns `Vec<agent::Msg>`, can still add a `Scan` to the answers of a stop. The body of 0a7f0222 claims that the runtime test pins the signal, but it pins only the KILL word. Reword both bodies when you integrate.
- Done in the integration (now `b801715d`). Agent pass-8 critic F1: the body of d1cd51e6 says "no group names a type of a grandchild", which was not true at that commit. Reword it when you integrate.
- Done in the integration (now `ecce1130`). Agent pass-9 critic F1: the body of c4d3966a claims that `Agent` names nothing below the conversation, which is not true at that commit. Reword it when you integrate.
