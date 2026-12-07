use client::ApiClient;
use dioxus::prelude::*;

/// Phase 0 placeholder: shows the API health so both platforms prove they can
/// reach the server. Replaced by the task list in Phase 2.
#[component]
pub fn Home() -> Element {
    let api = use_context::<ApiClient>();
    let health = use_resource(move || {
        let api = api.clone();
        async move { api.health().await }
    });

    rsx! {
        section { class: "mx-auto w-full max-w-[1120px] px-6 pt-10 pb-6 max-md:px-4 max-md:pt-7 md:px-[42px]",
            h1 { class: "mb-1.5 text-[28px] font-bold tracking-tight text-foreground max-md:text-2xl",
                "Tasks"
            }
            p { class: "m-0 text-xs text-muted-foreground", "Create and manage your tasks." }
            p { class: "mt-6 text-sm", id: "api-health",
                match &*health.read() {
                    None => rsx! { "Checking the API…" },
                    Some(Ok(health)) => rsx! { "API status: {health.status}" },
                    Some(Err(error)) => rsx! { "API error: {error}" },
                }
            }
        }
    }
}
