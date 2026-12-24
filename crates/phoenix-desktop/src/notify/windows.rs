fn toast_dir() -> std::path::PathBuf {
    std::env::temp_dir().join("discord-phoenix")
}

pub const APP_USER_MODEL_ID: &str = "RoxasYTB.DiscordPhoenix";
pub const DISPLAY_NAME: &str = "Discord Phoenix";

const ICON: &[u8] = include_bytes!("../../../../packaging/icons/discord-phoenix.ico");

pub fn registry_key() -> String {
    format!("HKCU\\Software\\Classes\\AppUserModelId\\{APP_USER_MODEL_ID}")
}

pub fn registry_values(icon: &str) -> [(&'static str, &'static str, String); 2] {
    [("DisplayName", "REG_EXPAND_SZ", DISPLAY_NAME.to_owned()), ("IconUri", "REG_EXPAND_SZ", icon.to_owned())]
}

pub fn register() {
    if phoenix_base::paths::is_sandboxed() {
        return;
    }
    set_process_app_id();
    std::thread::spawn(|| {
        if let Err(e) = write_registration() {
            tracing::warn!(error = %e, "could not register the notification app id");
        }
    });
}

fn set_process_app_id() {
    use windows::{Win32::UI::Shell::SetCurrentProcessExplicitAppUserModelID, core::HSTRING};
    // SAFETY: the id is a valid, NUL-terminated wide string that outlives the call.
    if let Err(e) = unsafe { SetCurrentProcessExplicitAppUserModelID(&HSTRING::from(APP_USER_MODEL_ID)) } {
        tracing::warn!(error = %e, "could not set the process app id");
    }
}

pub fn show(t: &super::Toast) {
    use tauri_winrt_notification::{IconCrop, Toast};
    let avatar = t.icon.as_deref().and_then(avatar_file);
    let mut toast = Toast::new(APP_USER_MODEL_ID).title(&t.title).text1(&t.body).sound(None);
    if let Some(path) = &avatar {
        toast = toast.icon(path, if t.round { IconCrop::Circular } else { IconCrop::Square }, "");
    }
    if let Err(e) = toast.show() {
        tracing::warn!(error = ?e, "could not show the toast");
    }
}

pub fn avatar_cache_name(url: &str) -> String {
    use std::hash::{Hash, Hasher};
    let mut h = std::collections::hash_map::DefaultHasher::new();
    url.hash(&mut h);
    format!("{:016x}.png", h.finish())
}

fn avatar_file(url: &str) -> Option<std::path::PathBuf> {
    let dir = toast_dir().join("toast-avatars");
    let path = dir.join(avatar_cache_name(url));
    if path.exists() {
        return Some(path);
    }
    let bytes = phoenix_base::net::get(url, Some(std::time::Duration::from_secs(3)))?;
    let img = image::load_from_memory(&bytes).ok()?;
    std::fs::create_dir_all(&dir).ok()?;
    img.save_with_format(&path, image::ImageFormat::Png).ok()?;
    Some(path)
}

fn write_registration() -> Result<(), String> {
    use std::os::windows::process::CommandExt;
    const CREATE_NO_WINDOW: u32 = 0x0800_0000;
    let dir = toast_dir();
    std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    let icon = dir.join("notification-icon.ico");
    if std::fs::read(&icon).ok().as_deref() != Some(ICON) {
        std::fs::write(&icon, ICON).map_err(|e| e.to_string())?;
    }
    let key = registry_key();
    for (name, kind, data) in registry_values(&icon.to_string_lossy()) {
        let ok = std::process::Command::new("reg")
            .args(["add", &key, "/v", name, "/t", kind, "/d", &data, "/f"])
            .creation_flags(CREATE_NO_WINDOW)
            .stdout(std::process::Stdio::null())
            .stderr(std::process::Stdio::null())
            .status()
            .map_err(|e| e.to_string())?
            .success();
        if !ok {
            return Err(format!("reg add {key} /v {name} failed"));
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn toasts_register_a_named_app_id_under_the_user_classes() {
        assert_eq!(registry_key(), "HKCU\\Software\\Classes\\AppUserModelId\\RoxasYTB.DiscordPhoenix");
        let v = registry_values("C:\\cache\\notification-icon.ico");
        assert_eq!(v[0], ("DisplayName", "REG_EXPAND_SZ", "Discord Phoenix".to_owned()));
        assert_eq!(v[1], ("IconUri", "REG_EXPAND_SZ", "C:\\cache\\notification-icon.ico".to_owned()));
        assert_eq!(&ICON[..4], &[0, 0, 1, 0]);
    }

    #[test]
    fn avatar_cache_name_is_stable_per_url() {
        let a = avatar_cache_name("https://cdn.discordapp.com/avatars/1/a.png?size=128");
        assert_eq!(a, avatar_cache_name("https://cdn.discordapp.com/avatars/1/a.png?size=128"));
        assert_ne!(a, avatar_cache_name("https://cdn.discordapp.com/avatars/2/b.png?size=128"));
        assert!(a.ends_with(".png") && a.len() == 20);
    }
}
