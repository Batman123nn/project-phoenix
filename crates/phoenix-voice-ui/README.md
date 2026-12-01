# phoenix-voice-ui

Voice and call UI components: call view layout, call toasts, activities, Go Live and voice effects.

## Contents

`call.rs`, `layout.rs`, `call_toasts.rs`, `activity.rs`, `go_live.rs`, `effects.rs`.

## Dependencies

- Uses: `phoenix-backend`, `phoenix-base`, `phoenix-host`, `phoenix-i18n`, `phoenix-model`.
- Used by: `phoenix-app`, `phoenix-chat-ui`.

## Testing

Has unit tests next to the code. Builds and tests go through the integrator (`phoenix-submit`), not a local cargo run. The crate's own tests are `cargo test -p phoenix-voice-ui`.

## Owner zone

Voice UI. Architecture overview: [docs/ARCHITECTURE.md](../../docs/ARCHITECTURE.md).
