# phoenix-server-pages-ui

Server settings pages of Discord Phoenix, generic over the `Host: ModalsHost` trait defined in `src/lib.rs`.

Contents:
- `safety`, `automod`, `integrations`, `onboarding`, `tag`, `boost`, `analytics`, `template`, `presence`, `delete`, `expr_upload`, `guide_editors`, `community`: the server settings sections and their shared store.
- `boost_layer`: the full screen "Boost this server" layer, with the `BoostHost` trait for its CTA buttons.
- `guild_template`: the guild template link modal, its state and parsing, with the `TemplateHost` trait (default name, create, close).

Depends on phoenix-api, phoenix-backend, phoenix-home-ui, phoenix-i18n, phoenix-media, phoenix-model, phoenix-modals-ui, phoenix-text, phoenix-theme, phoenix-ui-kit, phoenix-voice. Used by phoenix-app, which implements the host traits.

Test: `cargo test -p phoenix-server-pages-ui`.
