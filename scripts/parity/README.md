# Bulk geometry check against the reference dumps

    python3 scripts/parity/compare_dumps.py 'vanilla-settings-*'          # reports only
    python3 scripts/parity/compare_dumps.py --apply 'vanilla-settings-01*'  # also marks docs/parity rows

For each dump listed in `dump_map.json`, the tool starts a private demo instance (its own Xvfb, `PHOENIX_MOCK=1`, isolated `PHOENIX_CONFIG_DIR`, French locale, window size = the dump's viewport; one instance per viewport and per set of user widths). The user-resizable widths are copied from the dump before measuring: the channel sidebar (`sidebarList_` width → `PHX_SIDEBAR_W`) and the thread sidebar (`threadSidebar` width → `thread_sidebar_width` in the private config). The member list is 268 px in every dump and is not resizable, replays the mapped steps through the automation socket, reads `ui_tree`, pairs Phoenix elements with dump nodes and compares x, y, w, h relative to the anchor (window by default). An element is OK within 1 px.

Pairs come from three sources: explicit `pairs` of a dump, the `labels` table (Phoenix id suffix → dump text, then the first ancestor matching `climb`; `unscroll` cancels the dump's scroll offset of a list), and Phoenix elements whose text equals a dump node's text.

An element is OK when it is within 1 px and its style matches the dump node: text colour (±2 per channel, oklab converted to sRGB), font size, weight and family on nodes that carry text on both sides, and background, radius and opacity wherever `ui_tree` reports them.

Reports (`<dump>.json` with the Phoenix tree, `<dump>.md`, `summary.json` with the throughput) go to `/mnt/windata/project-phoenix/compare/parity-<timestamp>/`, never into git.

A dump with `"isolate": true` gets its own instance (views such as the channel browser survive the reset between dumps). A dump may name a `scene` (shared steps and pairs from `scenes`), add its own `steps` and `pairs`, `drop` scene pairs, and carry a `note` printed in its report.

`--apply` edits the rows listed under `rows` of a dump when every listed element is OK and the row's status cell starts with ✅: it becomes `✅ measured <date>: measured against reference dump <file> (...)`. `row_map.json` is the versioned table that ties docs/parity rows to measured elements across a set of dumps (`dumps` globs). With `--apply`, a ✅ row whose elements are OK in every matching dump becomes `✅ measured <date>: measured against reference dump <file> (...)`; a row with a real gap becomes `⚠ measured <date> against reference dump <file>: <element> off by x y w h px` (or the style gap), keeping the old status after `was`. `--reuse <report dir> --apply` applies the table to an earlier run without measuring again. Run `python3 scripts/progress/treemap.py` afterwards.

`PHX_BIN` selects the directory holding `automation_host` (default `~/discord-phoenix/int-bin`).
