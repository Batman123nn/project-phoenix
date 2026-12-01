use gpui::SharedString;
use serde_json::Value;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct RecentGame {
    pub app_id: u64,
    pub name: SharedString,
    pub icon: Option<SharedString>,
    pub ended_at: i64,
    pub created: i64,
    pub first_time: bool,
    pub streak_days: Option<u64>,
}

pub fn apply_icons(games: &mut [RecentGame], apps: &Value) {
    for a in apps.as_array().into_iter().flatten() {
        let (Some(id), Some(icon)) = (a.get("id").and_then(Value::as_str).and_then(|s| s.parse::<u64>().ok()), a.get("icon").and_then(Value::as_str)) else {
            continue;
        };
        for g in games.iter_mut().filter(|g| g.app_id == id) {
            g.icon = Some(format!("https://cdn.discordapp.com/app-icons/{id}/{icon}.png?size=128").into());
        }
    }
}
