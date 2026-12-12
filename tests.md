# Tests

Live release, real account.

## Live memory

| Test | Before | After |
|---|---|---|
| RSS | 569–605 MB | 327–428 MB |
| USS | 565 MB | 340–370 MB |
| Anonymous | 198–235 MB | 136–167 MB |
| File-backed | 367 MB | 184–268 MB |
| Heap | 177 MB | 114–119 MB |
| Mapped font pages | 175 MB | 0 MB |

`frames 2000`, mock backend, dev build.

## Rendered rows on demand

| Test | Before | After |
|---|---|---|
| RSS after load | 719 MB | 697 MB |
| RSS end | 747 MB | 755 MB |
| idle p50 | 13.6 ms | 15.7 ms |
| scroll_chat_wheel p50 | 29.6 ms | 30.5 ms |
| scroll_chat_wheel_cached p50 | 14.2 ms | 13.6 ms |
| scroll_chat_fast p50 | 26.6 ms | 31.5 ms |

## Allocator, settled

| Test | glibc | Phoenix allocator |
|---|---|---|
| RSS after load | 607 MB | 637 MB |
| RSS after idle trim | 664 MB | 703 MB |
| idle p50 | 17.4 ms | 16.7 ms |
| scroll_chat_wheel p50 | 36.8 ms | 35.6 ms |
| scroll_chat_fast p50 | 32.0 ms | 29.0 ms |
