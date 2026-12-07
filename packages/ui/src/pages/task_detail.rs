use client::{ApiClient, ApiError};
use dioxus::prelude::*;

use crate::classes::{ButtonSize, ButtonVariant, button, card};
use crate::components::feedback::{ErrorMessage, LoadingState};
use crate::components::page::{BackLink, PageContent, PageTitle};
use crate::components::tasks::{DeleteTaskButton, StatusBadge, TaskNotFound};
use crate::routes::Route;

/// `/tasks/:id` (sandbox-go-nuxtjs `pages/tasks/[id]/index.vue`).
#[component]
pub fn TaskDetail(id: String) -> Element {
    let api = use_context::<ApiClient>();
    let navigator = use_navigator();
    let get_api = api.clone();
    let mut task = use_resource(use_reactive!(|id| {
        let api = get_api.clone();
        async move { api.get_task(&id).await }
    }));
    let mut deleting = use_signal(|| false);
    let mut delete_failed = use_signal(|| false);

    let remove = {
        let id = id.clone();
        move |_| {
            let api = api.clone();
            let id = id.clone();
            spawn(async move {
                deleting.set(true);
                delete_failed.set(false);
                match api.delete_task(&id).await {
                    Ok(()) | Err(ApiError::NotFound) => {
                        navigator.push(Route::TaskList {});
                    }
                    Err(_) => delete_failed.set(true),
                }
                deleting.set(false);
            });
        }
    };

    let content = match &*task.read() {
        Some(Err(ApiError::NotFound)) => {
            return rsx! {
                TaskNotFound {}
            };
        }
        Some(Err(_)) => rsx! {
            PageTitle { title: "Error" }
            ErrorMessage { retrying: task.pending(), onretry: move |_| task.restart() }
        },
        None => rsx! {
            PageTitle {}
            LoadingState { "Loading task…" }
        },
        Some(Ok(task)) => rsx! {
            PageTitle { title: task.title.clone() }
            div { class: card("rounded-xl p-7 max-md:p-5"),
                if delete_failed() {
                    ErrorMessage {
                        class: "mb-5",
                        message: "The task could not be deleted. Please try again.",
                    }
                }
                div { class: "mb-5 flex items-center gap-3",
                    StatusBadge { status: task.status }
                }
                h1 { class: "mb-3 text-[28px] font-bold tracking-tight break-words text-foreground max-md:text-2xl",
                    "{task.title}"
                }
                p { class: "mb-6 min-h-10 text-sm leading-relaxed whitespace-pre-wrap text-muted-foreground",
                    {
                        task.description
                            .clone()
                            .unwrap_or_else(|| "No description has been added.".to_owned())
                    }
                }
                div { class: "flex justify-end gap-2 border-t pt-5",
                    DeleteTaskButton {
                        title: task.title.clone(),
                        disabled: deleting(),
                        onconfirm: remove,
                    }
                    Link {
                        to: Route::EditTask {
                            id: task.id.clone(),
                        },
                        class: button(ButtonVariant::Default, ButtonSize::Default),
                        "Edit task"
                    }
                }
            }
        },
    };

    rsx! {
        PageContent { narrow: true,
            BackLink { to: Route::TaskList {}, label: "Back to tasks" }
            {content}
        }
    }
}
