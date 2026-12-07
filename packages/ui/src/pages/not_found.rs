use dioxus::prelude::*;

use crate::classes::{ButtonSize, ButtonVariant, button};
use crate::components::icons::ListTodo;
use crate::components::page::PageTitle;
use crate::routes::Route;

/// Unknown routes, rendered without the sidebar (sandbox-go-nuxtjs `error.vue`).
/// During server rendering the response status becomes 404.
#[component]
pub fn NotFound(segments: Vec<String>) -> Element {
    let _ = segments;
    #[cfg(feature = "server")]
    use_hook(|| {
        dioxus::fullstack::FullstackContext::commit_http_status(
            dioxus::fullstack::http::StatusCode::NOT_FOUND,
            None,
        );
    });
    let navigator = use_navigator();
    rsx! {
        PageTitle { title: "Page not found" }
        section { class: "flex min-h-[50vh] flex-col items-center justify-center px-6 text-center",
            div { class: "mb-3 grid size-[46px] place-items-center rounded-2xl bg-violet-50 text-violet-600",
                ListTodo { size: 22 }
            }
            h1 { class: "mb-2 text-2xl font-bold", "Page not found" }
            p { class: "mb-4 text-xs text-muted-foreground",
                "We couldn’t find the page you were looking for."
            }
            button {
                r#type: "button",
                class: button(ButtonVariant::Default, ButtonSize::Form),
                onclick: move |_| {
                    navigator.replace(Route::TaskList {});
                },
                "Return to tasks"
            }
        }
    }
}
