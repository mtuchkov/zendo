#!/bin/sh
# Give agent session 3 a task through the board, as session 4 would: edit plan.md of the main checkout.
S=$(cd "$(dirname "$0")" && pwd) || exit 1
cd "$S/repo" || exit 1
printf '{"jsonrpc":"2.0","id":1,"method":"tools/call","params":{"name":"assign","arguments":{"to":"session:3","text":"Note file: %s\\nadd a requirement"}}}\n' "$S/repo/docs/notes/plan.md" \
  | env -i HOME="$S/home" USER="$USER" PATH="$PATH" "$S/zendo/target/release/zendo" mcp --session 4
