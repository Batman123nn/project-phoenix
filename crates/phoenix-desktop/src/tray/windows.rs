use std::cell::RefCell;
use std::sync::Arc;
use std::sync::atomic::{AtomicIsize, Ordering};

use futures::{StreamExt, channel::mpsc};
use gpui::{App, Window};
use raw_window_handle::{HasWindowHandle, RawWindowHandle};
use tray_icon::menu::{CheckMenuItem, Menu, MenuEvent, MenuItem, PredefinedMenuItem};
use tray_icon::{Icon, MouseButton, MouseButtonState, TrayIcon, TrayIconBuilder, TrayIconEvent};
use ::windows::Win32::Foundation::HWND;
use ::windows::Win32::UI::WindowsAndMessaging::{SW_HIDE, SW_SHOW, ShowWindowAsync};

use super::*;

pub mod activation {
    pub fn provide(_: String) {}
}

const SIZE: u32 = 32;

thread_local! {
    static TRAY: RefCell<Option<TrayIcon>> = const { RefCell::new(None) };
}

static HIDDEN: AtomicIsize = AtomicIsize::new(0);

pub fn badge(img: &mut image::RgbaImage) {
    let (w, h) = img.dimensions();
    let r = w.min(h) as f32 * 0.22;
    let (cx, cy) = (w as f32 - r, h as f32 - r);
    for (x, y, p) in img.enumerate_pixels_mut() {
        let (dx, dy) = (x as f32 + 0.5 - cx, y as f32 + 0.5 - cy);
        if dx * dx + dy * dy <= r * r {
            *p = image::Rgba([0xF2, 0x3F, 0x43, 0xFF]);
        }
    }
}

fn icon(unread: bool) -> Option<Icon> {
    let img = image::load_from_memory_with_format(crate::WINDOW_ICON_PNG, image::ImageFormat::Png).ok()?.to_rgba8();
    let mut img = image::imageops::resize(&img, SIZE, SIZE, image::imageops::FilterType::Lanczos3);
    if unread {
        badge(&mut img);
    }
    Icon::from_rgba(img.into_raw(), SIZE, SIZE).ok()
}

fn menu(labels: &Labels, st: &TrayState) -> Menu {
    let menu = Menu::new();
    for id in menu_ids(st) {
        let added = match id {
            ID_SEP_VOICE | ID_SEP_META | ID_SEP_QUIT => menu.append(&PredefinedMenuItem::separator()),
            ID_MUTE => {
                let (label, enabled) = mute_item(st);
                menu.append(&CheckMenuItem::with_id(id, labels.voice(label), enabled, st.mute_checked(), None))
            }
            ID_DEAFEN => {
                let (label, enabled) = deafen_item(st);
                menu.append(&CheckMenuItem::with_id(id, labels.voice(label), enabled, st.deafen_checked(), None))
            }
            _ => menu.append(&MenuItem::with_id(id, labels.item(id), true, None)),
        };
        if let Err(e) = added {
            tracing::warn!(error = %e, "could not add a tray menu row");
        }
    }
    menu
}

fn menu_key(st: &TrayState) -> [bool; 6] {
    [st.connected, st.muted, st.deafened, st.server_mute, st.suppress, st.server_deaf]
}

pub(super) fn serve(tx: mpsc::UnboundedSender<Cmd>, mut states: mpsc::UnboundedReceiver<TrayState>, labels: Labels, cx: &mut App) -> bool {
    let idle = TrayState::default();
    let tray = TrayIconBuilder::new()
        .with_tooltip("Discord Phoenix")
        .with_menu(Box::new(menu(&labels, &idle)))
        .with_menu_on_left_click(false);
    let tray = match icon(false) {
        Some(i) => tray.with_icon(i),
        None => tray,
    };
    // Built on gpui's main thread: its GetMessageW loop pumps the tray's hidden window.
    let tray = match tray.build() {
        Ok(t) => t,
        Err(e) => {
            tracing::warn!("tray icon unavailable: {e}");
            return false;
        }
    };
    TRAY.with_borrow_mut(|t| *t = Some(tray));
    let clicks = tx.clone();
    TrayIconEvent::set_event_handler(Some(move |e| {
        let open = matches!(
            e,
            TrayIconEvent::Click { button: MouseButton::Left, button_state: MouseButtonState::Up, .. }
                | TrayIconEvent::DoubleClick { button: MouseButton::Left, .. }
        );
        if open {
            let _ = clicks.unbounded_send(Cmd::Open);
        }
    }));
    MenuEvent::set_event_handler(Some(Arc::new(move |e: MenuEvent| {
        if let Some(cmd) = e.id.0.parse().ok().and_then(cmd_for) {
            let _ = tx.unbounded_send(cmd);
        }
    })));
    RUNNING.store(true, Ordering::Relaxed);
    cx.on_app_quit(|_| {
        RUNNING.store(false, Ordering::Relaxed);
        TRAY.with_borrow_mut(|t| t.take());
        async {}
    })
    .detach();
    let icons = [icon(false), icon(true)];
    cx.spawn(async move |_| {
        let mut last = idle;
        while let Some(st) = states.next().await {
            TRAY.with_borrow(|t| {
                let Some(t) = t else { return };
                let unread = st.icon() == "tray-unread";
                if unread != (last.icon() == "tray-unread")
                    && let Err(e) = t.set_icon(icons[usize::from(unread)].clone())
                {
                    tracing::warn!(error = %e, "could not update the tray icon");
                }
                if menu_key(&st) != menu_key(&last) {
                    t.set_menu(Some(Box::new(menu(&labels, &st))));
                }
            });
            last = st;
        }
    })
    .detach();
    true
}

fn hwnd(window: &Window) -> Option<isize> {
    match HasWindowHandle::window_handle(window).ok()?.as_raw() {
        RawWindowHandle::Win32(h) => Some(h.hwnd.get()),
        _ => None,
    }
}

pub fn hide(window: &mut Window, _: &mut App) {
    let Some(h) = hwnd(window) else {
        window.minimize_window();
        return;
    };
    HIDDEN.store(h, Ordering::Relaxed);
    // Async so the window proc does not re-enter gpui while the app is borrowed.
    // SAFETY: `h` is the live HWND of this gpui window.
    let _ = unsafe { ShowWindowAsync(HWND(h as *mut _), SW_HIDE) };
}

pub(super) fn activate(cx: &mut App) {
    let h = HIDDEN.swap(0, Ordering::Relaxed);
    for w in cx.windows() {
        let _ = w.update(cx, |_, window, _| {
            if h != 0 && hwnd(window) == Some(h) {
                // SAFETY: the handle matched a window gpui still owns, so it is live.
                let _ = unsafe { ShowWindowAsync(HWND(h as *mut _), SW_SHOW) };
            }
            window.activate_window();
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn badge_paints_the_bottom_right_corner_only() {
        let mut img = image::RgbaImage::new(SIZE, SIZE);
        badge(&mut img);
        assert_eq!(img.get_pixel(SIZE - 4, SIZE - 4).0, [0xF2, 0x3F, 0x43, 0xFF]);
        assert_eq!(img.get_pixel(2, 2).0, [0, 0, 0, 0]);
        assert_eq!(img.get_pixel(SIZE - 2, 2).0, [0, 0, 0, 0]);
    }

    #[test]
    fn app_icon_decodes_at_tray_size() {
        assert!(icon(false).is_some() && icon(true).is_some());
    }
}
