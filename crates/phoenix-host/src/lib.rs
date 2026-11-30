use std::sync::Arc;

use gpui::{Context, SharedString};
use phoenix_model::{Channel, Guild, Id, Presence, User};

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Nav {
    Home,
    Guild(Id),
    Channel(Id),
    DirectMessage(Id),
    Profile(Id),
    ProfileSettings,
}

pub trait AppHost: Sized + 'static {
    type Backend: ?Sized + phoenix_backend::backend::Backend + Send + Sync + 'static;
    type Prefs: 'static;
    type Settings: 'static;

    fn backend(&self) -> &Arc<Self::Backend>;

    fn me(&self) -> &User;
    fn user(&self, id: Id) -> Option<&User>;
    fn guilds(&self) -> &[Guild];
    fn guild(&self, id: Id) -> Option<&Guild> {
        self.guilds().iter().find(|g| g.id == id)
    }
    fn channel(&self, id: Id) -> Option<&Channel>;
    fn presence_of(&self, user: Id) -> Presence;
    fn selected_guild(&self) -> Option<Id>;
    fn selected_channel(&self) -> Option<Id>;

    fn prefs(&self) -> &Self::Prefs;
    fn prefs_mut(&mut self) -> &mut Self::Prefs;
    fn settings(&self) -> Option<&Self::Settings>;
    fn settings_mut(&mut self) -> Option<&mut Self::Settings>;

    fn navigate(&mut self, to: Nav, cx: &mut Context<Self>);
    fn toast(&mut self, msg: SharedString, cx: &mut Context<Self>);
}
