use std::sync::OnceLock;

use phoenix_api::{Cache, GatewayEvent, models::Snowflake};

use crate::types::notify_prefs::NotifyPrefs;

pub trait GatewayHooks: Send + Sync {
    fn on_gateway(&self, notify: &NotifyPrefs, cache: &Cache, me: Snowflake, ev: &GatewayEvent);
}

static HOOKS: OnceLock<Box<dyn GatewayHooks>> = OnceLock::new();

pub fn install(hooks: Box<dyn GatewayHooks>) {
    let _ = HOOKS.set(hooks);
}

pub fn on_gateway(notify: &NotifyPrefs, cache: &Cache, me: Snowflake, ev: &GatewayEvent) {
    if let Some(h) = HOOKS.get() {
        h.on_gateway(notify, cache, me, ev);
    }
}
