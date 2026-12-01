# phoenix-search-ui

Message search: query parsing, filters and the result list.

## Contents

`query.rs`, `filters.rs`.

## Dependencies

- Uses: `phoenix-api`, `phoenix-host`, `phoenix-i18n`, `phoenix-model`, `phoenix-theme`, `phoenix-ui-kit`.
- Used by: `phoenix-app`.

## Testing

Has unit tests next to the code. Builds and tests go through the integrator (`phoenix-submit`), not a local cargo run. The crate's own tests are `cargo test -p phoenix-search-ui`.

## Owner zone

Search. Architecture overview: [docs/ARCHITECTURE.md](../../docs/ARCHITECTURE.md).
