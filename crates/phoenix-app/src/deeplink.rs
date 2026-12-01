use std::sync::atomic::{AtomicU64, Ordering};

use futures::{StreamExt, channel::mpsc};
use gpui::{App, Context, Global, WeakEntity};

use crate::{app::PhoenixApp, model::Id};

pub use phoenix_desktop::deeplink::*;

pub struct AppTarget(pub WeakEntity<PhoenixApp>);

impl Global for AppTarget {}

pub fn set_target(app: WeakEntity<PhoenixApp>, cx: &mut App) {
    cx.set_global(AppTarget(app));
}

pub fn serve(mut rx: mpsc::UnboundedReceiver<Message>, cx: &mut App) {
    cx.spawn(async move |cx| {
        while let Some(msg) = rx.next().await {
            let mut waited = 0;
            loop {
                let ready = cx.update(|cx| cx.try_global::<AppTarget>().and_then(|t| t.0.upgrade()).is_some());
                if ready || waited >= RETRY_FOR {
                    break;
                }
                waited += 1;
                cx.background_executor().timer(RETRY_EVERY).await;
            }
            cx.update(|cx| deliver(msg, cx));
        }
    })
    .detach();
}

fn deliver(msg: Message, cx: &mut App) {
    focus(msg.token, cx);
    let Some(url) = msg.url else { return };
    let Some(app) = cx.try_global::<AppTarget>().and_then(|t| t.0.upgrade()) else { return };
    tracing::info!("open url target={:?}", parse(&url).map(|t| kind(&t)));
    app.update(cx, |a, cx| a.open_deep_link(&url, cx));
}

fn kind(t: &Target) -> &'static str {
    match t {
        Target::Invite { .. } => "invite",
        Target::Template { .. } => "template",
        Target::Channel { message: Some(_), .. } => "message",
        Target::Channel { channel: Some(_), .. } => "channel",
        Target::Channel { guild: Some(_), .. } => "guild",
        Target::Channel { .. } => "home",
        Target::Other(_) => "other",
    }
}

#[cfg(target_os = "linux")]
fn focus(token: Option<String>, cx: &mut App) {
    if let Some(t) = token {
        crate::tray::activation::provide(t);
    }
    crate::tray::activate(cx);
}

#[cfg(not(target_os = "linux"))]
fn focus(_token: Option<String>, cx: &mut App) {
    for w in cx.windows() {
        let _ = w.update(cx, |_, window, _| window.activate_window());
    }
}

static GENERATION: AtomicU64 = AtomicU64::new(0);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Step {
    Done,
    Wait,
}

impl PhoenixApp {
    pub fn open_deep_link(&mut self, url: &str, cx: &mut Context<Self>) -> bool {
        let Some(t) = parse(url) else { return false };
        match t {
            Target::Other(_) => {}
            Target::Invite { code, event } => self.open_invite_link(code, event, cx),
            Target::Template { code } => self.open_template_link(code, cx),
            Target::Channel { guild, channel: Some(c), message } => self.open_channel_link(guild, c, message, cx),
            t @ Target::Channel { .. } => self.route_when_ready(t, cx),
        }
        true
    }

    pub fn open_channel_link(&mut self, guild: Option<Id>, channel: Id, message: Option<Id>, cx: &mut Context<Self>) {
        let target = Target::Channel { guild, channel: Some(channel), message };
        if !self.channels.contains_key(&channel)
            && let Some(t) = self.nav.find_thread(channel).cloned()
        {
            self.channels.insert(channel, t);
        }
        let fetch = !self.channels.contains_key(&channel) && guild.is_some_and(|g| self.guilds.iter().any(|x| x.id == g));
        if !fetch {
            return self.route_when_ready(target, cx);
        }
        self.parity_request(crate::commands::ParityRequest::FetchThread { id: channel }, cx, move |a, r, cx| {
            if let Ok(crate::commands::ParityReply::Thread(ch)) = r {
                a.channels.entry(channel).or_insert(ch);
            }
            a.route_when_ready(target, cx);
        });
    }

    pub fn open_in_app_link(&mut self, url: &str, cx: &mut Context<Self>) -> bool {
        let lower = url.trim().to_ascii_lowercase();
        if !lower.starts_with("http://") && !lower.starts_with("https://") {
            return false;
        }
        match parse(url) {
            Some(Target::Other(_)) | None => false,
            Some(_) => self.open_deep_link(url, cx),
        }
    }

    pub fn route_when_ready(&mut self, t: Target, cx: &mut Context<Self>) {
        let generation = GENERATION.fetch_add(1, Ordering::Relaxed) + 1;
        let mut opened = false;
        if self.route_step(&t, 0, &mut opened, cx) == Step::Done {
            return;
        }
        cx.spawn(async move |this, cx| {
            let mut opened = opened;
            for tries in 1..=RETRY_FOR {
                cx.background_executor().timer(RETRY_EVERY).await;
                if GENERATION.load(Ordering::Relaxed) != generation {
                    return;
                }
                let step = this.update(cx, |a, cx| a.route_step(&t, tries, &mut opened, cx));
                if !matches!(step, Ok(Step::Wait)) {
                    return;
                }
            }
        })
        .detach();
    }

    fn route_step(&mut self, t: &Target, tries: u32, opened: &mut bool, cx: &mut Context<Self>) -> Step {
        let Target::Channel { guild, channel, message } = *t else { return Step::Done };
        let guild_known = guild.is_none_or(|g| self.guilds.iter().any(|x| x.id == g));
        if *opened {
            let Some(c) = channel.filter(|c| self.sel.channel == Some(*c)) else { return Step::Done };
            return self.jump_when_loaded(c, message, cx);
        }
        match channel {
            Some(c) if self.channels.contains_key(&c) => {
                self.leave_overlays_for_route();
                self.open_channel_chat(c, cx);
                *opened = true;
                cx.notify();
                self.jump_when_loaded(c, message, cx)
            }
            Some(_) if guild.is_some() && guild_known && tries >= GUILD_FALLBACK_AFTER => {
                self.leave_overlays_for_route();
                self.select_guild(guild, cx);
                Step::Done
            }
            Some(_) => Step::Wait,
            None if guild_known && (guild.is_some() || !self.guilds.is_empty() || tries >= GUILD_FALLBACK_AFTER) => {
                self.leave_overlays_for_route();
                self.select_guild(guild, cx);
                Step::Done
            }
            None => Step::Wait,
        }
    }

    fn jump_when_loaded(&mut self, channel: Id, message: Option<Id>, cx: &mut Context<Self>) -> Step {
        let Some(m) = message else { return Step::Done };
        if !self.messages.get(&channel).is_some_and(|e| e.loaded_once && !e.loading) {
            return Step::Wait;
        }
        self.jump_to_message(channel, m, cx);
        Step::Done
    }

    fn leave_overlays_for_route(&mut self) {
        self.parity.inbox.open = false;
        crate::ui::discovery::close();
    }

    pub fn open_invite_link(&mut self, code: String, event: Option<Id>, cx: &mut Context<Self>) {
        crate::ui::modals::accept_invite::open_loading(&code);
        cx.notify();
        let req = match event {
            Some(e) => crate::ui::home::data::NavRequest::FetchInviteEvent(code.clone(), e),
            None => crate::ui::home::data::NavRequest::FetchInvite(code.clone()),
        };
        self.nav_request(req, cx, move |this, res, cx| {
            let preview = match res {
                Ok(crate::ui::home::data::NavReply::Invite(p)) => Some(*p),
                _ => None,
            };
            match preview {
                Some(p) => match crate::ui::modals::accept_invite::member_route(this, &p) {
                    Some(t) => {
                        crate::ui::modals::accept_invite::close_if(&code);
                        this.route_when_ready(t, cx);
                    }
                    None => crate::ui::modals::accept_invite::show(&code, Ok(p)),
                },
                None => crate::ui::modals::accept_invite::show(&code, Err(())),
            }
            cx.notify();
        });
    }
}

