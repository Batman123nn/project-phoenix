use std::{
    sync::atomic::Ordering,
    time::Duration,
};

use futures::{StreamExt, channel::mpsc};
use gpui::{App, Global, WeakEntity};

pub use phoenix_desktop::tray::*;

pub fn state_of(a: &crate::app::PhoenixApp) -> TrayState {
    let connected = a.vc.voice_channel.is_some();
    let dms = || a.channels.values().filter(|c| c.guild.is_none());
    let mentions = a.guilds.iter().map(|g| g.mentions).sum::<u32>() + dms().map(|c| c.mentions).sum::<u32>();
    let pending = a.nav.pending_requests();
    let any_unread = a.guilds.iter().any(|g| g.unread) || dms().any(|c| c.unread);
    let f = if connected { crate::ui::voice_panel::flags(a.me.id) } else { Default::default() };
    TrayState {
        connected,
        muted: a.vc.mic_muted || a.vc.deafened,
        deafened: a.vc.deafened,
        speaking: connected && crate::voice::call::manager().control().transmitting(),
        server_mute: f.server_mute,
        suppress: f.suppress,
        server_deaf: f.server_deaf,
        unread: unread_icon(a.prefs.local.flag("badge", true), any_unread, mentions, pending),
        count: mentions + pending,
    }
}

pub struct Target(pub WeakEntity<crate::app::PhoenixApp>);

impl Global for Target {}

pub fn set_target(cx: &mut App, app: WeakEntity<crate::app::PhoenixApp>) {
    cx.set_global(Target(app.clone()));
    if let Some(e) = app.upgrade() {
        cx.observe(&e, |_, cx| schedule(cx)).detach();
    }
    schedule(cx);
}

struct Feed {
    tx: mpsc::UnboundedSender<TrayState>,
    last: Option<TrayState>,
    queued: bool,
    polling: bool,
}

impl Global for Feed {}

fn schedule(cx: &mut App) {
    let Some(f) = cx.try_global::<Feed>() else { return };
    if f.queued {
        return;
    }
    cx.global_mut::<Feed>().queued = true;
    cx.spawn(async move |cx| {
        cx.background_executor().timer(Duration::from_millis(250)).await;
        cx.update(push);
    })
    .detach();
}

fn push(cx: &mut App) {
    let st = cx.try_global::<Target>().and_then(|t| t.0.upgrade()).map(|t| state_of(t.read(cx)));
    let Some(f) = cx.try_global::<Feed>() else { return };
    let changed = st.is_some() && f.last != st;
    let poll = st.is_some_and(|s| s.connected) && !f.polling;
    let f = cx.global_mut::<Feed>();
    f.queued = false;
    if changed {
        f.last = st;
        if let Some(st) = st {
            let _ = f.tx.unbounded_send(st);
        }
    }
    if poll {
        f.polling = true;
        cx.spawn(async move |cx| {
            loop {
                cx.background_executor().timer(Duration::from_millis(500)).await;
                let on = cx.update(|cx| {
                    push(cx);
                    cx.try_global::<Feed>().and_then(|f| f.last).is_some_and(|s| s.connected)
                });
                if !on {
                    break;
                }
            }
            cx.update(|cx| {
                if cx.has_global::<Feed>() {
                    cx.global_mut::<Feed>().polling = false;
                }
            });
        })
        .detach();
    }
}

pub fn spawn(cx: &mut App) {
    if !cfg!(target_os = "linux") || std::env::var_os("PHOENIX_NO_TRAY").is_some() {
        return;
    }
    let (tx, mut rx) = mpsc::unbounded::<Cmd>();
    let (state_tx, state_rx) = mpsc::unbounded::<TrayState>();
    let labels = Labels {
        open: crate::t!("tray.open").to_string(),
        mute: crate::t!("tray.mute").to_string(),
        deafen: crate::t!("tray.deafen").to_string(),
        suppressed: crate::t!("tray.suppressed").to_string(),
        server_muted: crate::t!("tray.server_muted").to_string(),
        server_deafened: crate::t!("tray.server_deafened").to_string(),
        voice_settings: crate::t!("tray.voice_settings").to_string(),
        check_updates: crate::t!("tray.check_updates").to_string(),
        acknowledgements: crate::t!("tray.acknowledgements").to_string(),
        quit: crate::t!("tray.quit").to_string(),
    };
    let spawned = std::thread::Builder::new().name("phoenix-tray".into()).spawn(move || {
        let icons = icons();
        if let Err(e) = zbus::block_on(serve(tx, state_rx, labels, icons)) {
            tracing::warn!("tray icon unavailable: {e}");
        }
        RUNNING.store(false, Ordering::Relaxed);
    });
    if spawned.is_err() {
        return;
    }
    cx.spawn(async move |cx| {
        while let Some(cmd) = rx.next().await {
            cx.update(|cx| handle(cmd, cx));
            if cmd == Cmd::Quit {
                break;
            }
        }
    })
    .detach();
    cx.set_global(Feed { tx: state_tx, last: None, queued: false, polling: false });
    schedule(cx);
}

pub fn activate(cx: &mut App) {
    let mut token = activation::take();
    for w in cx.windows() {
        let _ = w.update(cx, |_, window, _| {
            let granted = token.as_deref().is_some_and(|t| activation::activate(window, t));
            if granted {
                token = None;
            } else {
                window.activate_window();
            }
        });
    }
}

fn handle(cmd: Cmd, cx: &mut App) {
    let target = cx.try_global::<Target>().and_then(|t| t.0.upgrade());
    match cmd {
        Cmd::Quit => crate::shortcuts::escape::quit_app(cx),
        Cmd::Open => activate(cx),
        Cmd::Acknowledgements => cx.open_url("https://discord.com/acknowledgements"),
        Cmd::CheckUpdates => {
            if let Some(t) = target {
                t.update(cx, |a, cx| {
                    let include_beta = a.prefs.local.beta_channel;
                    crate::updater::spawn_check(include_beta, cx);
                });
            }
        }
        Cmd::ToggleMute | Cmd::ToggleDeafen => {
            if let Some(t) = target {
                t.update(cx, |a, cx| {
                    if cmd == Cmd::ToggleMute {
                        a.vc.mic_muted = !a.vc.mic_muted;
                    } else {
                        a.vc.deafened = !a.vc.deafened;
                    }
                    crate::voice::sync_self_state(a);
                    cx.notify();
                });
            }
        }
        Cmd::VoiceSettings => {
            activate(cx);
            if let Some(t) = target {
                t.update(cx, |a, cx| {
                    crate::ui::settings::open(a, cx);
                    if let Some(s) = a.settings.as_mut() {
                        s.page = crate::ui::settings::Page::VoiceVideo;
                    }
                    cx.notify();
                });
            }
        }
    }
}
