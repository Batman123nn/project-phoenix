# phoenix-pickers-ui

Emoji, GIF, sticker and soundboard pickers: grid, items, GIF search and picker preferences.

## Contents

`grid.rs`, `item.rs`, `gif.rs`, `parts.rs`, `prefs.rs`, `state.rs`.

## Dependencies

- Uses: `phoenix-backend`, `phoenix-base`, `phoenix-host`, `phoenix-i18n`, `phoenix-media`, `phoenix-modals-ui`, `phoenix-model`, `phoenix-text`, `phoenix-theme`, `phoenix-ui-kit`.
- Used by: `phoenix-app`.
- Dev-only: `phoenix-api`.

## Testing

Has unit tests next to the code. Builds and tests go through the integrator (`phoenix-submit`), not a local cargo run. The crate's own tests are `cargo test -p phoenix-pickers-ui`.

## Owner zone

Pickers. Architecture overview: [docs/ARCHITECTURE.md](../../docs/ARCHITECTURE.md).
