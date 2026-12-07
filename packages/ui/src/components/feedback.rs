//! Alerts and the loading state, ported from sandbox-go-nuxtjs
//! (`components/ui/`).

use dioxus::prelude::*;

use crate::classes::{ButtonSize, ButtonVariant, button};
use crate::components::icons::CircleAlert;

#[component]
pub fn AlertMessage(children: Element) -> Element {
    rsx! {
        div {
            role: "alert",
            class: "grid w-full grid-cols-[auto_1fr] items-start gap-x-2 rounded-lg border bg-card px-2.5 py-2 text-left text-sm text-destructive",
            CircleAlert { size: 16, class: "translate-y-0.5" }
            div { class: "text-destructive/90", {children} }
        }
    }
}

const UNEXPECTED_ERROR: &str = "An unexpected error occurred. Please try again.";

/// An error alert ("An unexpected error occurred" unless `message` is given)
/// with a Retry button when `onretry` is set.
#[component]
pub fn ErrorMessage(
    message: Option<String>,
    #[props(default)] retrying: bool,
    onretry: Option<EventHandler>,
    #[props(default)] class: String,
) -> Element {
    let message = message.unwrap_or_else(|| UNEXPECTED_ERROR.to_owned());
    rsx! {
        div { class,
            AlertMessage {
                div { class: "flex flex-wrap items-center justify-between gap-3",
                    span { "{message}" }
                    if let Some(onretry) = onretry {
                        button {
                            r#type: "button",
                            class: button(ButtonVariant::Outline, ButtonSize::Form),
                            disabled: retrying,
                            onclick: move |_| onretry.call(()),
                            if retrying {
                                "Retrying…"
                            } else {
                                "Retry"
                            }
                        }
                    }
                }
            }
        }
    }
}

#[component]
pub fn LoadingState(children: Element) -> Element {
    rsx! {
        div {
            role: "status",
            class: "flex min-h-60 flex-col items-center justify-center p-8 text-center text-sm text-muted-foreground",
            {children}
        }
    }
}
