# phoenix-nav-ui

Navigation pieces: guild rail and channel list drag and drop, guild badges.

## Contents

`rail_dnd.rs`, `channel_dnd.rs`, `guild_badge.rs`.

## Dependencies

- Uses: `phoenix-backend`, `phoenix-model`, `phoenix-theme`.
- Used by: `phoenix-app`.

## Testing

Has unit tests next to the code. Builds and tests go through the integrator (`phoenix-submit`), not a local cargo run. The crate's own tests are `cargo test -p phoenix-nav-ui`.

## Owner zone

Navigation. Architecture overview: [docs/ARCHITECTURE.md](../../docs/ARCHITECTURE.md).
