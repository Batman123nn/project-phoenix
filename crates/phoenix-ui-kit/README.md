# phoenix-ui-kit

Reusable GPUI primitives with no app dependency: avatars, controls, context menus, tooltips, modal frame, scrollbars, focus rings, hover helpers, popout motion, shadows, squircles.

## Contents

`controls.rs`, `context_menu.rs`, `tooltip.rs`, `modal.rs`, `scrollbar.rs`, `avatar.rs`, `guild_icon.rs`, `focus_ring.rs`, `popout_motion.rs`, `a11y.rs`, `bidi.rs`, `unsaved.rs`.

## Dependencies

- Uses: `phoenix-base`, `phoenix-i18n`, `phoenix-media`, `phoenix-model`, `phoenix-text`, `phoenix-theme`.
- Used by: `phoenix-app`, `phoenix-chat-ui`, `phoenix-discord`, `phoenix-modals-ui`, `phoenix-pickers-ui`, `phoenix-profile-ui`, `phoenix-search-ui`, `phoenix-settings-ui`.

## Testing

Has unit tests next to the code. Builds and tests go through the integrator (`phoenix-submit`), not a local cargo run. The crate's own tests are `cargo test -p phoenix-ui-kit`.

## Owner zone

Visual / components. Architecture overview: [docs/ARCHITECTURE.md](../../docs/ARCHITECTURE.md).
