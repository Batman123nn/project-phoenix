# phoenix-desktop

Desktop platform glue with no dependency on `PhoenixApp`.

- `notify/`: notification content and D-Bus toasts.
- `deeplink/`: `discord://` link parsing and single-instance forwarding.
- `autostart.rs`, `activation.rs`: login autostart and window activation.
- `sound_assets.rs`: loading the client's sound files from the local install.
- `tray.rs`: StatusNotifierItem D-Bus item, menu and icons.
- `updater.rs`, `local_update.rs`: release check and local build watch.

Depends on phoenix-api, phoenix-base, phoenix-i18n, phoenix-model, phoenix-text, phoenix-theme and phoenix-voice. Used by phoenix-app, which keeps the app state, command handling and GPUI spawn glue.

Test: `cargo test -p phoenix-desktop`.
