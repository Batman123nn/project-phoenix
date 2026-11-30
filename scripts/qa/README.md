# Real-account QA scenarios

`scripts/qa/run.sh [out dir]` starts the real-account QA host (`PHX_QA_REAL=1`, see docs/AUTOMATION.md), runs `scenarios.py` through `phoenix-mcp`, and closes the host. Output goes to `/mnt/windata/project-phoenix/qa/<date>/` by default: one screenshot per step, `report.md` and `report.json` (private data, never commit or post them).

Writes only happen in the test channels: text `1576039645127385188`, voice `1574900893613039696`. Messages start with `[Test Phoenix] QA <hhmmss>`, sends are spaced by `PHX_QA_GAP` seconds (default 30), and the run deletes only the messages it sent. The mic is muted and the headset deafened before joining voice.

Steps: open channel, send text, typing, mention, emoji, reply, edit, react, unreact, pin, unpin, upload image, slash command list, thread create, poll create, delete own messages, mute, deafen, join voice, leave voice, undeafen, unmute. `PHX_QA_ONLY=send-text,edit` runs a subset.
