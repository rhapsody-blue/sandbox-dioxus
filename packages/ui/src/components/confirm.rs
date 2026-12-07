//! A styled replacement for `window.confirm`, ported from sandbox-go-nuxtjs
//! (`utils/confirm.ts`, `components/ui/ConfirmDialog.vue`). [`AppLayout`]
//! provides one [`Confirm`] and renders the one [`ConfirmDialog`]; components
//! `await` [`Confirm::request`].
//!
//! [`AppLayout`]: crate::components::layout::AppLayout

use dioxus::prelude::*;
use futures_channel::oneshot;

use crate::classes::{ButtonSize, ButtonVariant, button};

/// Handle to the dialog (a context value).
#[derive(Clone, Copy)]
pub struct Confirm {
    pending: Signal<Option<PendingConfirm>>,
}

/// The request the dialog is showing.
struct PendingConfirm {
    message: String,
    reply: Option<oneshot::Sender<bool>>,
}

impl Confirm {
    /// Shows the dialog with `message` and resolves to `true` when the user
    /// clicks "Delete task", `false` on Cancel or Escape. A newer request
    /// replaces an open one, which resolves to `false`.
    pub async fn request(self, message: impl Into<String>) -> bool {
        let (reply, answer) = oneshot::channel();
        let mut pending = self.pending;
        // Dropping the replaced request's sender resolves it to false.
        pending.set(Some(PendingConfirm {
            message: message.into(),
            reply: Some(reply),
        }));
        answer.await.unwrap_or(false)
    }

    fn resolve(self, confirmed: bool) {
        let mut pending = self.pending;
        if let Some(mut request) = pending.take()
            && let Some(reply) = request.reply.take()
        {
            let _ = reply.send(confirmed);
        }
    }
}

pub fn use_confirm_provider() -> Confirm {
    use_context_provider(|| Confirm {
        pending: Signal::new(None),
    })
}

pub fn use_confirm() -> Confirm {
    use_context()
}

/// The `<dialog>`. `showModal()` / `close()` follow the pending request through
/// `document::eval` (Dioxus has no element method bindings). Escape fires
/// `cancel`, which answers `false` before the browser closes the dialog.
#[component]
pub fn ConfirmDialog() -> Element {
    let confirm = use_confirm();
    use_effect(move || {
        let script = if confirm.pending.read().is_some() {
            "const d = document.getElementById('confirm-dialog'); if (d && !d.open) d.showModal();"
        } else {
            "const d = document.getElementById('confirm-dialog'); if (d && d.open) d.close();"
        };
        document::eval(script);
    });
    let message = confirm
        .pending
        .read()
        .as_ref()
        .map(|request| request.message.clone())
        .unwrap_or_default();

    rsx! {
        dialog {
            id: "confirm-dialog",
            role: "alertdialog",
            "aria-labelledby": "confirm-dialog-title",
            "aria-describedby": "confirm-dialog-message",
            class: "m-auto w-[calc(100%-2rem)] max-w-sm rounded-xl bg-popover p-4 text-popover-foreground shadow-lg ring-1 ring-foreground/10 backdrop:bg-black/10 backdrop:backdrop-blur-xs",
            oncancel: move |_| confirm.resolve(false),
            div { class: "grid gap-4",
                div { class: "grid gap-1.5 text-left",
                    h2 {
                        id: "confirm-dialog-title",
                        class: "text-base font-medium",
                        "Delete task?"
                    }
                    p {
                        id: "confirm-dialog-message",
                        class: "text-sm text-muted-foreground",
                        "{message}"
                    }
                }
                div { class: "-mx-4 -mb-4 flex flex-col-reverse gap-2 rounded-b-xl border-t bg-muted/50 p-4 sm:flex-row sm:justify-end",
                    button {
                        r#type: "button",
                        class: button(ButtonVariant::Outline, ButtonSize::Default),
                        autofocus: true,
                        onclick: move |_| confirm.resolve(false),
                        "Cancel"
                    }
                    button {
                        r#type: "button",
                        class: button(ButtonVariant::Destructive, ButtonSize::Default),
                        onclick: move |_| confirm.resolve(true),
                        "Delete task"
                    }
                }
            }
        }
    }
}
