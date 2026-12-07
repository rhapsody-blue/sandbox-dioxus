//! Page building blocks, ported from sandbox-go-nuxtjs (`components/layout/`,
//! `app.vue`).

use dioxus::prelude::*;

use crate::components::icons::ArrowLeft;
use crate::routes::Route;

/// Sets the document title: "<title> | Task Manager", or "Task Manager" alone
/// without a title (the task list, and pages that are still loading).
#[component]
pub fn PageTitle(#[props(into)] title: Option<String>) -> Element {
    let text = match title {
        Some(title) if !title.is_empty() => format!("{title} | Task Manager"),
        _ => "Task Manager".to_owned(),
    };
    rsx! {
        document::Title { "{text}" }
    }
}

/// Page container: the wide variant for the list, the narrow one for forms
/// and details.
#[component]
pub fn PageContent(#[props(default)] narrow: bool, children: Element) -> Element {
    let width = if narrow {
        "max-w-[870px] px-6"
    } else {
        "max-w-[1120px] px-6 md:px-[42px]"
    };
    rsx! {
        section { class: "mx-auto w-full pt-10 pb-6 max-md:px-4 max-md:pt-7 {width}", {children} }
    }
}

#[component]
pub fn PageHeader(title: String, subtitle: String) -> Element {
    rsx! {
        div { class: "mb-5",
            div { class: "mb-2 text-[10px] font-bold tracking-[1.25px] text-muted-foreground",
                "TASK DETAILS"
            }
            h1 { class: "mb-1.5 text-[28px] font-bold tracking-tight text-foreground max-md:text-2xl",
                "{title}"
            }
            p { class: "m-0 text-xs text-muted-foreground", "{subtitle}" }
        }
    }
}

#[component]
pub fn BackLink(to: Route, label: String) -> Element {
    rsx! {
        Link {
            to,
            class: "mb-6 inline-flex items-center gap-2 text-xs text-muted-foreground hover:text-primary",
            ArrowLeft { size: 16 }
            " {label}"
        }
    }
}
