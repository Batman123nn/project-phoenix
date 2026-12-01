use serde_json::Value;


pub fn resolve_path(code: &str) -> String {
    format!("/guilds/templates/{}", crate::rest::discovery::encode(code))
}

pub fn accept_body(name: &str, icon: Option<&str>) -> Value {
    serde_json::json!({ "name": name.trim(), "icon": icon })
}
