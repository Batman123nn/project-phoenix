# MCP + CDP sweep (scripts/compare/mcp_cdp.py --real)

| view | max delta before | after | status |
| --- | --- | --- | --- |
| server channel (current route, 1280x700 dpr 1.5) | layout 0.7 px on guilds/sidebar/chat/members boxes | — | ✅ layout matches |
| sidebar rows | dw 9 px | — | artefact: Discord measures the `li` without the scroller gutter, Phoenix the full row; pixels line up |
| chat box | dw -17, dh -16 | — | artefact: messagesWrapper includes the scrollbar and the composer gap, Phoenix's chat element does not |
| member list rows | dy up to 196 | — | not comparable: live activity and online counts changed between the two captures (20 vs 18 activities) |
| quest progress card over the user panel | shown in Phoenix only | — | ❓ the client may have dismissed it; to check against the quest dismiss state |
| settings pages, popouts, context menus, pickers, inbox, search | not measured | — | ❌ mcp_cdp.py only measures guilds, sidebar, chat and members; needs selectors per view and real_shots routes for overlays |
