# phoenix-moderation-ui

Moderation views: the join flow (onboarding, rules, lurking), member applications, the NSFW gate and verification banners, and the mod view side panel.

## Contents

- `join.rs`: onboarding and member verification models and parsers.
- `application.rs`: member application data.
- `gates.rs`: NSFW age gate, lurker banner and verification banner components.
- `mod_view.rs`: mod view constants, member and role parsing, permission math.
- `view.rs`: the mod view itself (state, header card, info, permissions, audit log and message history panels with their slide), generic over `ModViewHost: ModalsHost`. The app implements the trait and keeps the admin API loading.

## Dependencies

- Uses: `phoenix-backend`, `phoenix-base`, `phoenix-i18n`, `phoenix-modals-ui`, `phoenix-model`, `phoenix-search-ui`, `phoenix-theme`, `phoenix-ui-kit`.
- Used by: `phoenix-app`.

## Testing

Unit tests sit next to the code: `cargo test -p phoenix-moderation-ui`.

## Owner zone

Moderation. Architecture overview: [docs/ARCHITECTURE.md](../../docs/ARCHITECTURE.md).
