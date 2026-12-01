pub use phoenix_desktop::updater::*;
use std::sync::Arc;

pub fn spawn_check(include_beta: bool, cx: &mut gpui::Context<crate::app::PhoenixApp>) {
    use futures::StreamExt;
    let (tx, mut rx) = futures::channel::mpsc::unbounded::<()>();
    let on_change: Arc<dyn Fn() + Send + Sync> = Arc::new(move || {
        let _ = tx.unbounded_send(());
    });
    cx.spawn(async move |this, cx| {
        while rx.next().await.is_some() {
            if this.update(cx, |_, cx| cx.notify()).is_err() {
                break;
            }
        }
    })
    .detach();
    check_now(include_beta, on_change);
}

pub fn spawn_changelog(cx: &mut gpui::Context<crate::app::PhoenixApp>) {
    if matches!(*CHANGELOG.read(), Some(Changelog::Loaded(_))) {
        return;
    }
    *CHANGELOG.write() = Some(Changelog::Loading);
    let (tx, rx) = futures::channel::oneshot::channel::<Changelog>();
    std::thread::spawn(move || {
        let res = tokio::runtime::Builder::new_current_thread().enable_all().build().map_err(|e| e.to_string()).and_then(|rt| {
            rt.block_on(async {
                let resp = http_client()?.get(RELEASES_API_URL).header("Accept", "application/vnd.github+json").send().await.map_err(|e| e.to_string())?;
                if !resp.status().is_success() {
                    return Err(format!("HTTP {}", resp.status().as_u16()));
                }
                resp.text().await.map_err(|e| e.to_string())
            })
        });
        let _ = tx.send(match res {
            Ok(body) => Changelog::Loaded(parse_changelog(&body)),
            Err(_) => Changelog::Failed,
        });
    });
    cx.spawn(async move |this, cx| {
        let state = rx.await.unwrap_or(Changelog::Failed);
        *CHANGELOG.write() = Some(state);
        let _ = this.update(cx, |_, cx| cx.notify());
    })
    .detach();
}

pub fn spawn_install(release: ReleaseInfo, cx: &mut gpui::Context<crate::app::PhoenixApp>) {
    use futures::StreamExt;
    let (tx, mut rx) = futures::channel::mpsc::unbounded::<()>();
    let on_change: Arc<dyn Fn() + Send + Sync> = Arc::new(move || {
        let _ = tx.unbounded_send(());
    });
    cx.spawn(async move |this, cx| {
        while rx.next().await.is_some() {
            if this.update(cx, |_, cx| cx.notify()).is_err() {
                break;
            }
        }
    })
    .detach();
    download_and_install(release, on_change);
}
