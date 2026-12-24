use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

use futures::{StreamExt, channel::mpsc};
use gpui::{App, Global, WeakEntity};

use crate::host::DesktopHost;

#[cfg(target_os = "linux")]
mod linux;
#[cfg(target_os = "linux")]
pub use linux::*;
#[cfg(target_os = "linux")]
use linux as platform;
#[cfg(target_os = "linux")]
pub use crate::activation;

#[cfg(windows)]
mod windows;
#[cfg(windows)]
pub use windows::{activation, hide};
#[cfg(windows)]
use windows as platform;

pub static RUNNING: AtomicBool = AtomicBool::new(false);

pub fn running() -> bool {
    RUNNING.load(Ordering::Relaxed)
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct TrayState {
    pub connected: bool,
    pub muted: bool,
    pub deafened: bool,
    pub speaking: bool,
    pub server_mute: bool,
    pub suppress: bool,
    pub server_deaf: bool,
    pub unread: bool,
    pub count: u32,
}

impl TrayState {
    pub fn icon(&self) -> &'static str {
        if self.connected {
            if self.deafened || self.server_deaf {
                "tray-deafened"
            } else if self.muted || self.server_mute || self.suppress {
                "tray-muted"
            } else if self.speaking {
                "tray-speaking"
            } else {
                "tray-connected"
            }
        } else if self.unread {
            "tray-unread"
        } else {
            "tray"
        }
    }

    pub fn mute_checked(&self) -> bool {
        self.muted || self.server_mute || self.suppress
    }

    pub fn deafen_checked(&self) -> bool {
        self.deafened || self.server_deaf
    }
}

pub fn unread_icon(badge: bool, any_unread: bool, mentions: u32, pending: u32) -> bool {
    badge && (any_unread || mentions > 0 || pending > 0)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Cmd {
    Open,
    Quit,
    ToggleMute,
    ToggleDeafen,
    VoiceSettings,
    CheckUpdates,
    Acknowledgements,
}

pub struct Labels {
    pub open: String,
    pub mute: String,
    pub deafen: String,
    pub suppressed: String,
    pub server_muted: String,
    pub server_deafened: String,
    pub voice_settings: String,
    pub check_updates: String,
    pub acknowledgements: String,
    pub quit: String,
}

impl Labels {
    fn load() -> Self {
        Self {
            open: phoenix_i18n::t!("tray.open").to_string(),
            mute: phoenix_i18n::t!("tray.mute").to_string(),
            deafen: phoenix_i18n::t!("tray.deafen").to_string(),
            suppressed: phoenix_i18n::t!("tray.suppressed").to_string(),
            server_muted: phoenix_i18n::t!("tray.server_muted").to_string(),
            server_deafened: phoenix_i18n::t!("tray.server_deafened").to_string(),
            voice_settings: phoenix_i18n::t!("tray.voice_settings").to_string(),
            check_updates: phoenix_i18n::t!("tray.check_updates").to_string(),
            acknowledgements: phoenix_i18n::t!("tray.acknowledgements").to_string(),
            quit: phoenix_i18n::t!("tray.quit").to_string(),
        }
    }

    pub fn voice(&self, label: MuteLabel) -> &str {
        match label {
            MuteLabel::Suppressed => &self.suppressed,
            MuteLabel::ServerMuted => &self.server_muted,
            MuteLabel::ServerDeafened => &self.server_deafened,
            MuteLabel::Mute => &self.mute,
            MuteLabel::Deafen => &self.deafen,
        }
    }

    pub fn item(&self, id: i32) -> &str {
        match id {
            ID_OPEN => &self.open,
            ID_VOICE_SETTINGS => &self.voice_settings,
            ID_UPDATES => &self.check_updates,
            ID_ACK => &self.acknowledgements,
            ID_QUIT => &self.quit,
            _ => "",
        }
    }
}

pub const ID_OPEN: i32 = 1;
pub const ID_SEP_VOICE: i32 = 2;
pub const ID_MUTE: i32 = 3;
pub const ID_DEAFEN: i32 = 4;
pub const ID_VOICE_SETTINGS: i32 = 5;
pub const ID_SEP_META: i32 = 6;
pub const ID_ACK: i32 = 7;
pub const ID_SEP_QUIT: i32 = 8;
pub const ID_QUIT: i32 = 9;
pub const ID_UPDATES: i32 = 10;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MuteLabel {
    Mute,
    Suppressed,
    ServerMuted,
    Deafen,
    ServerDeafened,
}

pub fn mute_item(s: &TrayState) -> (MuteLabel, bool) {
    if s.suppress {
        (MuteLabel::Suppressed, false)
    } else if s.server_mute {
        (MuteLabel::ServerMuted, false)
    } else {
        (MuteLabel::Mute, true)
    }
}

pub fn deafen_item(s: &TrayState) -> (MuteLabel, bool) {
    if s.server_deaf {
        (MuteLabel::ServerDeafened, false)
    } else {
        (MuteLabel::Deafen, true)
    }
}

pub fn menu_ids(state: &TrayState) -> Vec<i32> {
    let mut ids = vec![ID_OPEN];
    if state.connected {
        ids.extend([ID_SEP_VOICE, ID_MUTE, ID_DEAFEN, ID_VOICE_SETTINGS]);
    }
    ids.extend([ID_SEP_META, ID_UPDATES, ID_ACK, ID_SEP_QUIT, ID_QUIT]);
    ids
}

pub fn cmd_for(id: i32) -> Option<Cmd> {
    Some(match id {
        ID_OPEN => Cmd::Open,
        ID_MUTE => Cmd::ToggleMute,
        ID_DEAFEN => Cmd::ToggleDeafen,
        ID_VOICE_SETTINGS => Cmd::VoiceSettings,
        ID_UPDATES => Cmd::CheckUpdates,
        ID_ACK => Cmd::Acknowledgements,
        ID_QUIT => Cmd::Quit,
        _ => return None,
    })
}

pub struct Target<H: 'static>(pub WeakEntity<H>);

impl<H: 'static> Global for Target<H> {}

pub fn set_target<H: DesktopHost>(cx: &mut App, app: WeakEntity<H>) {
    cx.set_global(Target(app.clone()));
    if let Some(e) = app.upgrade() {
        cx.observe(&e, |_, cx| schedule::<H>(cx)).detach();
    }
    schedule::<H>(cx);
}

struct Feed {
    tx: mpsc::UnboundedSender<TrayState>,
    last: Option<TrayState>,
    queued: bool,
    polling: bool,
}

impl Global for Feed {}

fn schedule<H: DesktopHost>(cx: &mut App) {
    let Some(f) = cx.try_global::<Feed>() else { return };
    if f.queued {
        return;
    }
    cx.global_mut::<Feed>().queued = true;
    cx.spawn(async move |cx| {
        cx.background_executor().timer(Duration::from_millis(250)).await;
        cx.update(push::<H>);
    })
    .detach();
}

fn push<H: DesktopHost>(cx: &mut App) {
    let st = cx.try_global::<Target<H>>().and_then(|t| t.0.upgrade()).map(|t| t.read(cx).tray_state());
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
                    push::<H>(cx);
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

pub fn spawn<H: DesktopHost>(cx: &mut App) {
    if std::env::var_os("PHOENIX_NO_TRAY").is_some() {
        return;
    }
    let (tx, mut rx) = mpsc::unbounded::<Cmd>();
    let (state_tx, state_rx) = mpsc::unbounded::<TrayState>();
    if !platform::serve(tx, state_rx, Labels::load(), cx) {
        return;
    }
    cx.spawn(async move |cx| {
        while let Some(cmd) = rx.next().await {
            cx.update(|cx| handle::<H>(cmd, cx));
            if cmd == Cmd::Quit {
                break;
            }
        }
    })
    .detach();
    cx.set_global(Feed { tx: state_tx, last: None, queued: false, polling: false });
    schedule::<H>(cx);
}

pub fn activate<H: DesktopHost>(cx: &mut App) {
    H::show_main(cx);
    platform::activate(cx);
}

fn handle<H: DesktopHost>(cmd: Cmd, cx: &mut App) {
    let target = cx.try_global::<Target<H>>().and_then(|t| t.0.upgrade());
    match cmd {
        Cmd::Quit => H::quit(cx),
        Cmd::Open => activate::<H>(cx),
        Cmd::Acknowledgements => cx.open_url("https://discord.com/acknowledgements"),
        Cmd::CheckUpdates | Cmd::ToggleMute | Cmd::ToggleDeafen | Cmd::VoiceSettings => {
            if cmd == Cmd::VoiceSettings {
                activate::<H>(cx);
            }
            if let Some(t) = target {
                t.update(cx, |a, cx| a.tray_command(cmd, cx));
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn icon_follows_the_client_priority() {
        let mut s = TrayState::default();
        assert_eq!(s.icon(), "tray");
        s.unread = true;
        assert_eq!(s.icon(), "tray-unread");
        s.connected = true;
        assert_eq!(s.icon(), "tray-connected");
        s.speaking = true;
        assert_eq!(s.icon(), "tray-speaking");
        s.muted = true;
        assert_eq!(s.icon(), "tray-muted");
        s.deafened = true;
        assert_eq!(s.icon(), "tray-deafened");
    }

    #[test]
    fn server_mute_and_suppress_drive_the_icon_and_lock_the_rows() {
        let base = TrayState { connected: true, ..Default::default() };
        assert_eq!(TrayState { server_mute: true, ..base }.icon(), "tray-muted");
        assert_eq!(TrayState { suppress: true, speaking: true, ..base }.icon(), "tray-muted");
        assert_eq!(TrayState { server_deaf: true, ..base }.icon(), "tray-deafened");
        assert_eq!(mute_item(&base), (MuteLabel::Mute, true));
        assert_eq!(mute_item(&TrayState { server_mute: true, ..base }), (MuteLabel::ServerMuted, false));
        assert_eq!(mute_item(&TrayState { server_mute: true, suppress: true, ..base }), (MuteLabel::Suppressed, false));
        assert_eq!(deafen_item(&base), (MuteLabel::Deafen, true));
        assert_eq!(deafen_item(&TrayState { server_deaf: true, ..base }), (MuteLabel::ServerDeafened, false));
    }

    #[test]
    fn menu_shows_voice_rows_only_when_connected() {
        let idle = menu_ids(&TrayState::default());
        assert_eq!(idle, vec![ID_OPEN, ID_SEP_META, ID_UPDATES, ID_ACK, ID_SEP_QUIT, ID_QUIT]);
        let call = menu_ids(&TrayState { connected: true, ..Default::default() });
        assert_eq!(call, vec![ID_OPEN, ID_SEP_VOICE, ID_MUTE, ID_DEAFEN, ID_VOICE_SETTINGS, ID_SEP_META, ID_UPDATES, ID_ACK, ID_SEP_QUIT, ID_QUIT]);
    }

    #[test]
    fn every_clickable_row_maps_to_a_command() {
        let call = menu_ids(&TrayState { connected: true, ..Default::default() });
        let clickable: Vec<i32> = call.into_iter().filter(|id| ![ID_SEP_VOICE, ID_SEP_META, ID_SEP_QUIT].contains(id)).collect();
        assert!(clickable.iter().all(|&id| cmd_for(id).is_some()));
        assert_eq!(cmd_for(ID_SEP_META), None);
        assert_eq!(cmd_for(ID_QUIT), Some(Cmd::Quit));
    }

    #[test]
    fn unread_icon_follows_the_badge_setting() {
        assert!(unread_icon(true, true, 0, 0));
        assert!(unread_icon(true, false, 2, 0));
        assert!(unread_icon(true, false, 0, 1));
        assert!(!unread_icon(true, false, 0, 0));
        assert!(!unread_icon(false, true, 3, 1));
    }
}
