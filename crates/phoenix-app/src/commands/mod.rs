pub mod builtin;
pub mod exec;
pub mod guide;
pub mod slash;
pub mod state;
pub mod store;

pub use state::{ParityEvent, ParityUi, from_gateway, on_event};

use std::sync::OnceLock;

use gpui::Context;
use parking_lot::Mutex;
use serde_json::Value;

use crate::{
    app::PhoenixApp as App,
    backend::ReadyData,
    model::Id,
};
pub use phoenix_backend::types::events::{GuildEvent};
pub use phoenix_backend::types::commands::{FolderSync, ForumPost, ForumSettings, ForumTag, InventoryEntry, ModAction, OnboardingOption, OnboardingPrompt, ParityReply, ParityRequest, PollAnswerDraft, PostFile, Resync, SlashCommand};

fn session_slot() -> &'static Mutex<String> {
    static S: OnceLock<Mutex<String>> = OnceLock::new();
    S.get_or_init(|| Mutex::new(String::new()))
}

pub fn set_session_id(id: &str) {
    *session_slot().lock() = id.to_owned();
}

pub fn session_id() -> String {
    session_slot().lock().clone()
}

pub fn on_resync(app: &mut App, r: Resync, cx: &mut Context<App>) {
    let (guild, channel) = (app.selected_guild, app.selected_channel);
    let (home, discovery) = (app.nav.home, crate::ui::discovery::current());
    app.apply_ready(r.0, cx);
    app.forums_after_resync();
    crate::ui::quests_page::after_resync();
    if guild.is_none() || app.guilds.iter().any(|g| Some(g.id) == guild) {
        app.select_guild(guild, cx);
    }
    if let Some(c) = channel
        && app.channels.contains_key(&c)
    {
        app.select_channel(c, cx);
    }
    if guild.is_none() && channel.is_none() {
        app.nav.home = home;
    }
    if let Some(tab) = discovery {
        crate::ui::discovery::open(tab);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{backend::Backend, mock::MockBackend};

    #[gpui::test]
    fn resync_rebuilds_and_keeps_selection(cx: &mut gpui::TestAppContext) {
        let backend = std::sync::Arc::new(MockBackend::synchronous());
        let ready = || futures::executor::block_on(backend.login(crate::backend::Credentials::Token("x".into()))).unwrap();
        let first = ready();
        cx.update(gpui_component::init);
        let window = cx.add_window(|w, cx| App::new(backend.clone(), w, cx));
        window
            .update(cx, |app, _, cx| {
                app.apply_ready(first, cx);
                let g = app.guilds[0].id;
                app.select_guild(Some(g), cx);
                let ch = app.guild_channels[&g]
                    .iter()
                    .copied()
                    .find(|c| app.channels[c].kind == crate::model::ChannelKind::Text)
                    .unwrap();
                app.select_channel(ch, cx);
                app.guilds.clear();
                on_resync(app, Resync(ready()), cx);
                assert!(!app.guilds.is_empty());
                assert_eq!(app.selected_guild, Some(g));
                assert_eq!(app.selected_channel, Some(ch));
            })
            .unwrap();
    }

    #[gpui::test]
    fn resync_keeps_the_open_home_page(cx: &mut gpui::TestAppContext) {
        use crate::ui::{discovery, home::data::HomeView};
        let backend = std::sync::Arc::new(MockBackend::synchronous());
        let ready = || futures::executor::block_on(backend.login(crate::backend::Credentials::Token("x".into()))).unwrap();
        let first = ready();
        cx.update(gpui_component::init);
        let window = cx.add_window(|w, cx| App::new(backend.clone(), w, cx));
        window
            .update(cx, |app, _, cx| {
                app.apply_ready(first, cx);
                app.select_guild(None, cx);
                app.chat.create_thread = None;
                app.selected_channel = None;
                app.nav.home = HomeView::Quests;
                on_resync(app, Resync(ready()), cx);
                assert_eq!(app.nav.home, HomeView::Quests);
                assert_eq!(app.selected_guild, None);
                discovery::open(discovery::Tab::Apps);
                on_resync(app, Resync(ready()), cx);
                assert_eq!(discovery::current(), Some(discovery::Tab::Apps));
                discovery::close();
            })
            .unwrap();
    }

    #[gpui::test]
    fn forum_loads_again_after_resync(cx: &mut gpui::TestAppContext) {
        let backend = std::sync::Arc::new(MockBackend::synchronous());
        let ready = || futures::executor::block_on(backend.login(crate::backend::Credentials::Token("x".into()))).unwrap();
        let first = ready();
        cx.update(gpui_component::init);
        let window = cx.add_window(|w, cx| App::new(backend.clone(), w, cx));
        window
            .update(cx, |app, _, cx| {
                app.apply_ready(first, cx);
                let forum = Id(4_242_424);
                let v = app.parity.forums.entry(forum).or_default();
                v.loading = true;
                v.archived_loading = true;
                v.error = Some("Not logged in.".into());
                on_resync(app, Resync(ready()), cx);
                let v = &app.parity.forums[&forum];
                assert!(!v.loading && !v.loaded && !v.archived_loading && v.error.is_none());
                assert_eq!(v.generation, 1);
            })
            .unwrap();
    }

    #[gpui::test]
    fn voice_users_survive_ready_after_supplemental(cx: &mut gpui::TestAppContext) {
        use crate::backend::AppEvent;
        let backend = std::sync::Arc::new(MockBackend::synchronous());
        let ready = || futures::executor::block_on(backend.login(crate::backend::Credentials::Token("x".into()))).unwrap();
        let first = ready();
        cx.update(gpui_component::init);
        let window = cx.add_window(|w, cx| App::new(backend.clone(), w, cx));
        window
            .update(cx, |app, _, cx| {
                app.apply_ready(first, cx);
                let vc = app.channels.values().find(|c| c.kind == crate::model::ChannelKind::Voice && c.guild.is_some()).map(|c| c.id).unwrap();
                let user = crate::model::Id(4242);
                app.handle_event(AppEvent::VoiceStateUpdate { guild: None, channel: Some(vc), user, own: false }, cx);
                let flags = crate::model::VoiceFlags { self_mute: true, self_deaf: true, ..Default::default() };
                app.handle_event(AppEvent::VoiceFlags { user, flags }, cx);
                let mut live = ready();
                for c in live.channels.iter_mut().filter(|c| c.guild.is_some()) {
                    c.voice_users.clear();
                }
                on_resync(app, Resync(live), cx);
                assert!(app.channels[&vc].voice_users.contains(&user), "voice row lost by the ReadyData after READY_SUPPLEMENTAL");
                let f = crate::ui::voice_panel::flags(user);
                assert!(f.self_mute && f.self_deaf);
                app.handle_event(AppEvent::VoiceStateUpdate { guild: app.channels[&vc].guild, channel: None, user, own: false }, cx);
                assert!(!app.channels[&vc].voice_users.contains(&user));
            })
            .unwrap();
    }

    fn voice_app(cx: &mut gpui::TestAppContext) -> gpui::WindowHandle<App> {
        let backend = std::sync::Arc::new(MockBackend::synchronous());
        let first = futures::executor::block_on(backend.login(crate::backend::Credentials::Token("x".into()))).unwrap();
        cx.update(gpui_component::init);
        let window = cx.add_window(|w, cx| App::new(backend.clone(), w, cx));
        window.update(cx, |app, _, cx| app.apply_ready(first, cx)).unwrap();
        window
    }

    fn guild_voice(app: &App) -> (crate::model::Id, crate::model::Id) {
        let c = app.channels.values().find(|c| c.kind == crate::model::ChannelKind::Voice && c.guild.is_some()).unwrap();
        (c.id, c.guild.unwrap())
    }

    #[gpui::test]
    fn dm_call_lists_ourselves_next_to_the_peer(cx: &mut gpui::TestAppContext) {
        use crate::backend::AppEvent;
        let window = voice_app(cx);
        window
            .update(cx, |app, _, cx| {
                let dm = app.channels.values().find(|c| c.guild.is_none() && !c.voice_users.is_empty()).unwrap();
                let (dm, peer) = (dm.id, dm.voice_users[0]);
                let me = app.me.id;
                app.handle_event(AppEvent::VoiceStateUpdate { guild: None, channel: Some(dm), user: peer, own: false }, cx);
                app.handle_event(AppEvent::VoiceStateUpdate { guild: None, channel: Some(dm), user: me, own: true }, cx);
                assert_eq!(app.voice_channel, Some(dm));
                assert_eq!(crate::ui::call_view::members(app, &app.channels[&dm]), [peer, me]);
                assert_eq!(app.channels[&dm].voice_users, [peer], "the DM recipient was overwritten");
                app.handle_event(AppEvent::VoiceStateUpdate { guild: None, channel: None, user: me, own: true }, cx);
                assert_eq!(crate::ui::call_view::members(app, &app.channels[&dm]), [peer]);
            })
            .unwrap();
    }

    #[gpui::test]
    fn leaving_voice_in_another_guild_or_a_dm_keeps_the_member(cx: &mut gpui::TestAppContext) {
        use crate::backend::AppEvent;
        use crate::model::Id;
        let window = voice_app(cx);
        window
            .update(cx, |app, _, cx| {
                let (vc, g) = guild_voice(app);
                let user = Id(5151);
                app.handle_event(AppEvent::VoiceStateUpdate { guild: Some(g), channel: Some(vc), user, own: false }, cx);
                app.handle_event(AppEvent::VoiceStateUpdate { guild: Some(Id(999_001)), channel: None, user, own: false }, cx);
                assert!(app.channels[&vc].voice_users.contains(&user), "a null voice state from another guild removed the member");
                app.handle_event(AppEvent::VoiceStateUpdate { guild: None, channel: None, user, own: false }, cx);
                assert!(app.channels[&vc].voice_users.contains(&user), "a DM call leave removed the guild member");
                let me = app.me.id;
                app.handle_event(AppEvent::VoiceStateUpdate { guild: Some(g), channel: Some(vc), user: me, own: true }, cx);
                app.handle_event(AppEvent::VoiceStateUpdate { guild: Some(Id(999_001)), channel: Some(Id(999_002)), user: me, own: false }, cx);
                app.handle_event(AppEvent::VoiceStateUpdate { guild: Some(Id(999_001)), channel: None, user: me, own: true }, cx);
                assert!(app.channels[&vc].voice_users.contains(&me), "our other session in another guild hid us");
                assert_eq!(app.voice_channel, Some(vc), "a stale leave from another guild ended our call");
                app.handle_event(AppEvent::VoiceStateUpdate { guild: Some(g), channel: None, user, own: false }, cx);
                assert!(!app.channels[&vc].voice_users.contains(&user));
                app.handle_event(AppEvent::VoiceStateUpdate { guild: Some(g), channel: None, user: me, own: true }, cx);
                assert_eq!(app.voice_channel, None);
            })
            .unwrap();
    }

    #[gpui::test]
    fn another_client_taking_voice_in_our_guild_ends_our_call(cx: &mut gpui::TestAppContext) {
        use crate::backend::AppEvent;
        let window = voice_app(cx);
        window
            .update(cx, |app, _, cx| {
                let (vc, g) = guild_voice(app);
                let me = app.me.id;
                app.handle_event(AppEvent::VoiceStateUpdate { guild: Some(g), channel: Some(vc), user: me, own: true }, cx);
                assert_eq!(app.voice_channel, Some(vc));
                app.handle_event(AppEvent::VoiceStateUpdate { guild: Some(g), channel: None, user: me, own: false }, cx);
                assert_eq!(app.voice_channel, Some(vc), "a leave of another client ended our call");
                app.handle_event(AppEvent::VoiceStateUpdate { guild: Some(g), channel: Some(vc), user: me, own: false }, cx);
                assert_eq!(app.voice_channel, None, "another client took our voice and we stayed in the call");
            })
            .unwrap();
    }

    #[gpui::test]
    fn members_heard_on_the_voice_gateway_join_the_list(cx: &mut gpui::TestAppContext) {
        use crate::backend::AppEvent;
        use crate::model::Id;
        use crate::voice::VoiceUiEvent;
        let window = voice_app(cx);
        window
            .update(cx, |app, _, cx| {
                let (vc, g) = guild_voice(app);
                let (a, b, c) = (Id(6161), Id(6262), Id(6363));
                for u in [a, b, c] {
                    crate::voice::roster::forget(u);
                }
                let me = app.me.id;
                app.handle_event(AppEvent::VoiceStateUpdate { guild: Some(g), channel: Some(vc), user: me, own: true }, cx);
                app.handle_event(AppEvent::VoiceStateUpdate { guild: Some(g), channel: Some(vc), user: a, own: false }, cx);
                app.handle_event(AppEvent::Voice(VoiceUiEvent::Clients { users: vec![a, b, me], connected: true }), cx);
                app.handle_event(AppEvent::Voice(VoiceUiEvent::SpeakingFlags { user: c, flags: 1 }), cx);
                let users = app.channels[&vc].voice_users.clone();
                for u in [a, b, c, me] {
                    assert_eq!(users.iter().filter(|x| **x == u).count(), 1, "{u:?} missing or doubled in {users:?}");
                }
                let channels: Vec<_> = app.guild_channels[&g].iter().map(|id| {
                    let mut ch = app.channels[id].clone();
                    ch.voice_users.retain(|u| *u == a || *u == me);
                    ch
                }).collect();
                app.handle_event(AppEvent::GuildChannels { guild: g, channels }, cx);
                assert!(app.channels[&vc].voice_users.contains(&b), "a channel rebuild dropped a member only known from the voice gateway");
                app.handle_event(AppEvent::Voice(VoiceUiEvent::Clients { users: vec![b], connected: false }), cx);
                assert!(!app.channels[&vc].voice_users.contains(&b));
                app.handle_event(AppEvent::VoiceStateUpdate { guild: Some(g), channel: Some(vc), user: c, own: false }, cx);
                app.handle_event(AppEvent::Voice(VoiceUiEvent::Clients { users: vec![a, c], connected: false }), cx);
                assert!(app.channels[&vc].voice_users.contains(&a) && app.channels[&vc].voice_users.contains(&c), "the voice gateway overrode a voice state");
                app.handle_event(AppEvent::Voice(VoiceUiEvent::Clients { users: vec![b], connected: true }), cx);
                app.handle_event(AppEvent::VoiceStateUpdate { guild: Some(g), channel: None, user: me, own: true }, cx);
                assert!(!app.channels[&vc].voice_users.contains(&b), "leaving kept a member only known from the voice gateway");
            })
            .unwrap();
    }

    #[gpui::test]
    fn ready_supplemental_replaces_stale_voice_rows(cx: &mut gpui::TestAppContext) {
        use crate::backend::AppEvent;
        use crate::model::Id;
        let window = voice_app(cx);
        window
            .update(cx, |app, _, cx| {
                let (vc, g) = guild_voice(app);
                let (gone, here) = (Id(7171), Id(7272));
                app.handle_event(AppEvent::VoiceStateUpdate { guild: Some(g), channel: Some(vc), user: gone, own: false }, cx);
                app.handle_event(AppEvent::GuildVoiceReset(g), cx);
                app.handle_event(AppEvent::VoiceStateUpdate { guild: Some(g), channel: Some(vc), user: here, own: false }, cx);
                assert!(!app.channels[&vc].voice_users.contains(&gone));
                assert!(app.channels[&vc].voice_users.contains(&here));
            })
            .unwrap();
    }
}

pub fn parse_event(v: &serde_json::Value) -> Option<GuildEvent> {
    let sid = |k: &str| v.get(k).and_then(|x| x.as_str()).and_then(|x| x.parse::<u64>().ok()).map(Id);
    let time = |k: &str| {
        v.get(k).and_then(|x| x.as_str()).and_then(|x| chrono::DateTime::parse_from_rfc3339(x).ok()).map(|d| d.timestamp())
    };
    let s = |k: &str| v.get(k).and_then(|x| x.as_str()).map(str::to_owned);
    Some(GuildEvent {
        id: sid("id")?,
        name: s("name").unwrap_or_default(),
        description: s("description").unwrap_or_default(),
        start: time("scheduled_start_time").unwrap_or(0),
        end: time("scheduled_end_time"),
        status: v.get("status").and_then(|x| x.as_u64()).unwrap_or(1) as u8,
        channel: sid("channel_id"),
        location: v.get("entity_metadata").and_then(|m| m.get("location")).and_then(|x| x.as_str()).map(str::to_owned),
        user_count: v.get("user_count").and_then(|x| x.as_u64()).unwrap_or(0) as u32,
        creator: sid("creator_id"),
        image: s("image"),
    })
}

#[cfg(test)]
mod event_tests {
    #[test]
    fn parses_scheduled_event() {
        let v = serde_json::json!({
            "id": "12", "name": "Game night", "description": "", "status": 1,
            "scheduled_start_time": "2026-11-30T20:00:00+00:00", "scheduled_end_time": null,
            "channel_id": null, "entity_metadata": { "location": "Paris" }, "user_count": 3
        });
        let ev = super::parse_event(&v).unwrap();
        assert_eq!(ev.id, super::Id(12));
        assert_eq!(ev.location.as_deref(), Some("Paris"));
        assert_eq!(ev.user_count, 3);
        assert_eq!(ev.start, 1_796_068_800);
        assert!(ev.end.is_none());
    }
}

pub fn parse_onboarding(v: &serde_json::Value) -> Vec<OnboardingPrompt> {
    let sid = |v: &serde_json::Value, k: &str| v.get(k).and_then(|x| x.as_str()).and_then(|x| x.parse::<u64>().ok()).map(Id);
    let s = |v: &serde_json::Value, k: &str| v.get(k).and_then(|x| x.as_str()).unwrap_or_default().to_owned();
    let Some(prompts) = v.get("prompts").and_then(|p| p.as_array()) else { return Vec::new() };
    prompts
        .iter()
        .filter_map(|p| {
            let options = p
                .get("options")
                .and_then(|o| o.as_array())
                .map(|o| {
                    o.iter()
                        .filter_map(|o| {
                            let emoji = o.get("emoji");
                            Some(OnboardingOption {
                                id: sid(o, "id")?,
                                title: s(o, "title"),
                                description: s(o, "description"),
                                emoji_id: emoji.and_then(|e| sid(e, "id")),
                                emoji_name: emoji.and_then(|e| e.get("name")).and_then(|x| x.as_str()).map(str::to_owned),
                                animated: emoji.and_then(|e| e.get("animated")).and_then(|x| x.as_bool()).unwrap_or(false),
                                unseen: !seen(v, "onboarding_responses_seen", o),
                            })
                        })
                        .collect()
                })
                .unwrap_or_default();
            Some(OnboardingPrompt {
                id: sid(p, "id")?,
                title: s(p, "title"),
                single_select: p.get("single_select").and_then(|x| x.as_bool()).unwrap_or(false),
                is_new: !seen(v, "onboarding_prompts_seen", p),
                options,
            })
        })
        .collect()
}

fn seen(v: &serde_json::Value, map: &str, item: &serde_json::Value) -> bool {
    let Some(id) = item.get("id").and_then(|x| x.as_str()) else { return false };
    v.get(map).and_then(|m| m.get(id)).is_some_and(|x| !x.is_null())
}

pub fn shows_new_badge(prompt: &OnboardingPrompt, option: &OnboardingOption, selected: bool) -> bool {
    !prompt.is_new && !selected && option.unseen
}

#[cfg(test)]
mod onboarding_tests {
    #[test]
    fn new_badge_needs_a_seen_prompt_and_an_unseen_answer() {
        let v = serde_json::json!({ "onboarding_prompts_seen": { "1": 1700000000 }, "onboarding_responses_seen": { "2": 1700000000 }, "prompts": [
            { "id": "1", "title": "Topics", "options": [{ "id": "2", "title": "AI" }, { "id": "3", "title": "Games" }] },
            { "id": "4", "title": "Fresh", "options": [{ "id": "5", "title": "Art" }] }
        ]});
        let p = super::parse_onboarding(&v);
        assert!(!p[0].is_new && p[1].is_new);
        assert!(!super::shows_new_badge(&p[0], &p[0].options[0], false));
        assert!(super::shows_new_badge(&p[0], &p[0].options[1], false));
        assert!(!super::shows_new_badge(&p[0], &p[0].options[1], true));
        assert!(!super::shows_new_badge(&p[1], &p[1].options[0], false));
    }

    #[test]
    fn parses_prompts() {
        let v = serde_json::json!({ "prompts": [{ "id": "1", "title": "Topics", "single_select": false, "options": [
            { "id": "2", "title": "AI", "description": "", "emoji": { "id": null, "name": "🧠" } },
            { "id": "3", "title": "Games", "description": "Fun", "emoji": { "id": "44", "name": "pad", "animated": true } }
        ]}]});
        let p = super::parse_onboarding(&v);
        assert_eq!(p.len(), 1);
        assert_eq!(p[0].options[0].emoji_name.as_deref(), Some("🧠"));
        assert_eq!(p[0].options[1].emoji_id, Some(super::Id(44)));
        assert!(p[0].options[1].animated);
    }
}
