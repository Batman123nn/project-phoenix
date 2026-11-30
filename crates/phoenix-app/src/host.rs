use std::sync::Arc;

use gpui::{Context, SharedString};
pub use phoenix_host::{AppHost, Nav};

use crate::{
    app::PhoenixApp,
    backend::Backend,
    model::{Channel, Guild, Id, Presence, User},
    ui,
};

impl AppHost for PhoenixApp {
    type Backend = dyn Backend;
    type Prefs = ui::settings::Prefs;
    type Settings = ui::settings::SettingsState;

    fn backend(&self) -> &Arc<dyn Backend> {
        &self.backend
    }

    fn me(&self) -> &User {
        &self.me
    }

    fn user(&self, id: Id) -> Option<&User> {
        if id == self.me.id { Some(&self.me) } else { self.users.get(&id) }
    }

    fn guilds(&self) -> &[Guild] {
        &self.guilds
    }

    fn channel(&self, id: Id) -> Option<&Channel> {
        self.channels.get(&id)
    }

    fn presence_of(&self, user: Id) -> Presence {
        PhoenixApp::presence_of(self, user)
    }

    fn selected_guild(&self) -> Option<Id> {
        self.selected_guild
    }

    fn selected_channel(&self) -> Option<Id> {
        self.selected_channel
    }

    fn prefs(&self) -> &ui::settings::Prefs {
        &self.prefs
    }

    fn prefs_mut(&mut self) -> &mut ui::settings::Prefs {
        &mut self.prefs
    }

    fn settings(&self) -> Option<&ui::settings::SettingsState> {
        self.settings.as_ref()
    }

    fn settings_mut(&mut self) -> Option<&mut ui::settings::SettingsState> {
        self.settings.as_mut()
    }

    fn navigate(&mut self, to: Nav, cx: &mut Context<Self>) {
        match to {
            Nav::Home => self.select_guild(None, cx),
            Nav::Guild(g) => self.select_guild(Some(g), cx),
            Nav::Channel(c) => self.select_channel(c, cx),
            Nav::DirectMessage(u) => self.open_dm_with(u, cx),
            Nav::Profile(u) => self.open_profile_modal(u, cx),
            Nav::ProfileSettings => self.open_profile_settings(cx),
        }
    }

    fn toast(&mut self, msg: SharedString, cx: &mut Context<Self>) {
        self.parity_toast(msg, cx);
    }
}
