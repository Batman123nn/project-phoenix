# phoenix-profile-ui

Profile popouts, panels and editor pieces: bio, notes, games, profile backgrounds and effects.

## Contents

`bio.rs`, `note.rs`, `games.rs`, `profile_bg.rs`, `fx.rs`.

## Dependencies

- Uses: `phoenix-backend`, `phoenix-base`, `phoenix-host`, `phoenix-i18n`, `phoenix-media`, `phoenix-model`, `phoenix-text`, `phoenix-theme`, `phoenix-ui-kit`.
- Used by: `phoenix-app`.

## Testing

Has unit tests next to the code. Builds and tests go through the integrator (`phoenix-submit`), not a local cargo run. The crate's own tests are `cargo test -p phoenix-profile-ui`.

## Owner zone

Profile. Architecture overview: [docs/ARCHITECTURE.md](../../docs/ARCHITECTURE.md).
