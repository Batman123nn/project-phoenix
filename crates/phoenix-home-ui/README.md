# phoenix-home-ui

Home views (friends, DM home, shop, quests, Nitro, discovery). For now it holds the navigation state and the add-friend form; the views are still in phoenix-app.

## Contents

`state.rs` (`NavState`), `add_friend.rs`.

## Dependencies

- Uses: `phoenix-backend`, `phoenix-i18n`, `phoenix-model`.
- Used by: `phoenix-app`, `phoenix-discord`.

## Testing

Has unit tests next to the code. Builds and tests go through the integrator (`phoenix-submit`), not a local cargo run. The crate's own tests are `cargo test -p phoenix-home-ui`.

## Owner zone

Home. Architecture overview: [docs/ARCHITECTURE.md](../../docs/ARCHITECTURE.md).
