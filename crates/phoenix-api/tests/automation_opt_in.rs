use phoenix_api::rest::agent_scope::{GENERAL, SANDBOX, allows, scoped};
use phoenix_api::rest::guard::{agent_session, automation_session, set_automation_opt_in, set_writes_enabled, writes_enabled};
use reqwest::Method;

#[test]
fn the_settings_opt_in_applies_the_same_guards_as_the_variable() {
    set_automation_opt_in(true);
    assert!(automation_session());
    assert!(agent_session());
    assert!(scoped(agent_session(), "https://discord.com/api/v9"));
    assert!(!set_writes_enabled(true));
    assert!(!writes_enabled());
    assert!(allows(&Method::POST, &format!("/channels/{SANDBOX}/messages"), None));
    assert!(!allows(&Method::POST, &format!("/channels/{GENERAL}/messages"), None));
    assert!(!allows(&Method::POST, "/channels/1/messages", None));
    assert!(!allows(&Method::DELETE, "/guilds/1/members/2", None));
}
