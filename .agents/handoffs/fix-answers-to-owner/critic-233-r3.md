# Critic r3 of #233 (67a844c8..c9afb827): ACCEPT, 4 low findings, all to fix
1. src/session/mod.rs:280 tell() records fresh facts as told; the thread's older fact may go out next (flicker); the decision relies on nothing running between Told and settle. Fix: decide from the Told answer itself (answered records busy at the answer), or document the order.
2. src/core/app/cli.rs:197-201, step.rs:105 quit_off sends QuitDecided after every step. Fix: send only on quit true->false, or only while terminals wait (read-only query).
3. src/core/terms_io.rs:136-138 QuitDecided means two things; doc comment covers three variants. Fix: rename (QuitOff/QuitOver), one doc line per variant.
4. src/session/pty.rs:173 vs teller.rs:166 foreground group read two ways. Fix: one helper.
