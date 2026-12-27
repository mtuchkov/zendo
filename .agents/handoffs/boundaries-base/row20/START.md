# Row 20: the manual pass, for a new session

Parent: [boundaries-base.md](../../boundaries-base.md). The user walks ten scenarios in zendo; the
session drives: it reads the steps, runs the commands of the driver, and records what the user
reports. The scenarios are in [scenarios.md](scenarios.md); `S` is `/data0/tmp-s4/manual-pass`.

1. **Set up, without asking the user.** Run
   `.agents/handoffs/boundaries-base/row20/setup.sh` from the worktree of the session (about 10
   minutes, in the background). It checks the disk, removes an old rig that no process uses, clones
   and builds the tip of `origin/boundaries/base` in release mode, makes the test data, installs
   the scripts and the checks into `S`, opens the edit gate and takes the first snapshot. It ends
   with the tip and `ready`. Exit 3 is a full disk (wait and run again); exit 4 lists the
   processes that use the rig: tell the user, stop nothing on your own.
2. **Give the user scenario s1**, then each next one, one scenario at a time: first its goal, then
   its rows, each action with what the user sees right after it. Answer in Russian; keep the keys and the quoted screen
   texts as they are.
3. **Run the commands of the driver** where a scenario says so: **Before** when you give the
   scenario, each **Driver** row when the user says they finished the row above it, and **After**,
   the check script, after its last row. Show the user the `FAIL` lines of a check, if any.
4. **Record each difference** in the words of the user, with the scenario, the step and its test,
   in a list in this folder (`results.md`). Do no troubleshooting: no reading of code, no
   explanation, no fix, no second try unless the user asks for one. A `FAIL` of a check is a
   difference too.
5. **Never touch the files of the rig** (`S/repo`, `S/home`, the gates beyond the scenario) before
   the user confirms the step that the command belongs to.
6. **At the end**, after the user confirms the last step of s10: `ps -eo pid,args | grep
   /data0/tmp-s4/manual-pass`, stop each listed process by its pid, then
   `rm -r /data0/tmp-s4/manual-pass`. Commit `results.md` on `boundaries/base` and report the
   list to the user.

The pass starts no real agent: zendo runs with `--mock` and the scratch `HOME` of `S/home`
(`music = false`). Do not start zendo from the session: the user starts `S/run.sh` in a terminal
of their own (step 1 of s1).
