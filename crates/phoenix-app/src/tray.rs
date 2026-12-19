pub use phoenix_desktop::tray::*;

pub fn spawn(cx: &mut gpui::App) {
    phoenix_desktop::tray::spawn::<crate::app::PhoenixApp>(cx);
}

pub fn activate(cx: &mut gpui::App) {
    phoenix_desktop::tray::activate::<crate::app::PhoenixApp>(cx);
}

// Wayland cannot hide a toplevel, so the window is closed and the view kept alive to remount later.
#[cfg(target_os = "linux")]
struct Parked {
    view: gpui::Entity<crate::app::PhoenixApp>,
    bounds: gpui::WindowBounds,
}

#[cfg(target_os = "linux")]
impl gpui::Global for Parked {}

#[cfg(target_os = "linux")]
pub fn hide(w: &mut gpui::Window, cx: &mut gpui::App) {
    let Some(view) = crate::shortcuts::main_app() else {
        w.minimize_window();
        return;
    };
    let unfocus = view.clone();
    // Deferred: the title bar X calls this while the view is already being updated.
    cx.defer(move |cx| unfocus.update(cx, |a, cx| a.set_window_focused(false, cx)));
    cx.set_global(Parked { view, bounds: w.window_bounds() });
    cx.set_quit_mode(gpui::QuitMode::Explicit);
    w.remove_window();
}

#[cfg(target_os = "linux")]
pub fn show(cx: &mut gpui::App) {
    if !cx.has_global::<Parked>() {
        return;
    }
    let Parked { view, bounds } = cx.remove_global::<Parked>();
    cx.set_quit_mode(gpui::QuitMode::Default);
    let opts = gpui::WindowOptions { window_bounds: Some(bounds), ..crate::window_options(cx) };
    match cx.open_window(opts, |window, cx| {
        window.set_window_title("Discord Phoenix");
        crate::mount(view, window, cx)
    }) {
        Ok(h) => crate::automation::start(Some(h.into()), cx),
        Err(e) => tracing::error!("could not reopen the main window: {e}"),
    }
}
