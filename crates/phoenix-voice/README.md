# phoenix-voice

Voice and video transport: voice gateway v8, UDP and RTP, transport encryption, codec negotiation, DAVE end-to-end encryption, screen capture and the push-to-talk hotkey. No UI and no app types.

## Contents

`gateway/`, `udp.rs`, `rtp/`, `crypto.rs`, `dave/`, `codec.rs`, `audio/`, `media/`, `screencast.rs`, `session.rs`, `hotkey.rs` / `win_hotkey.rs`.

## Dependencies

- Uses: no other Phoenix crate.
- Used by: `phoenix-app`, `phoenix-backend`, `phoenix-chat-ui`, `phoenix-discord`, `phoenix-media`, `phoenix-mock`, `phoenix-voice-session`.

## Testing

Has unit tests next to the code and integration tests in `tests/`. Builds and tests go through the integrator (`phoenix-submit`), not a local cargo run. The crate's own tests are `cargo test -p phoenix-voice`.

## Owner zone

Voice. Architecture overview: [docs/ARCHITECTURE.md](../../docs/ARCHITECTURE.md).
