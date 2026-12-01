use std::sync::OnceLock;

use parking_lot::Mutex;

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

pub fn scanned_avatar(user_id: &str, avatar: Option<&str>) -> String {
    match avatar.filter(|a| !a.is_empty() && *a != "0") {
        Some(hash) => format!("https://cdn.discordapp.com/avatars/{user_id}/{hash}.png?size=128"),
        None => {
            let ix = user_id.parse::<u64>().map_or(0, |id| (id >> 22) % 6);
            format!("https://cdn.discordapp.com/embed/avatars/{ix}.png")
        }
    }
}
