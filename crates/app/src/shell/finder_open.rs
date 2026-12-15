//! Deliver macOS document-open events to the single document window.

use std::path::PathBuf;

use async_channel::Receiver;
use gpui_kit::{AnyWindowHandle, App, AppContext, Application, WeakEntity};
use url::Url;

use super::Shell;
use crate::document::Origin;

pub(super) fn register(application: &Application) -> Receiver<Origin> {
    let (send, receive) = async_channel::unbounded();
    // Launch Services can send the first document before GPUI creates the window.
    application.on_open_urls(move |urls| {
        if let Some(path) = first_local_file(&urls) {
            let _ = send.try_send(Origin::new(path));
        }
    });
    receive
}

pub(super) fn bind(
    requests: Receiver<Origin>,
    shell: WeakEntity<Shell>,
    owner: AnyWindowHandle,
    cx: &mut App,
) {
    cx.spawn(async move |cx| {
        while let Ok(origin) = requests.recv().await {
            let Some(shell) = shell.upgrade() else {
                break;
            };
            if cx
                .update_window(owner, |_, window, cx| {
                    shell.update(cx, |shell, cx| shell.open(origin, window, cx));
                })
                .is_err()
            {
                break;
            }
        }
    })
    .detach();
}

fn first_local_file(urls: &[String]) -> Option<PathBuf> {
    urls.iter().find_map(|input| {
        let url = Url::parse(input).ok()?;
        if url.scheme() != "file" || url.query().is_some() || url.fragment().is_some() {
            return None;
        }
        url.to_file_path().ok()
    })
}

#[cfg(test)]
#[path = "finder_open_test.rs"]
mod tests;
