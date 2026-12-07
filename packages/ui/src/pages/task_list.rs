use client::{ApiClient, ApiError};
use dioxus::prelude::*;

use crate::classes::{ButtonSize, ButtonVariant, button, card};
use crate::components::feedback::{ErrorMessage, LoadingState};
use crate::components::icons::{ListTodo, Plus};
use crate::components::page::{PageContent, PageTitle};
use crate::components::tasks::TaskRow;
use crate::routes::Route;

/// `/`: all tasks, newest first (sandbox-go-nuxtjs `pages/index.vue`).
#[component]
pub fn TaskList() -> Element {
    let api = use_context::<ApiClient>();
    let list_api = api.clone();
    let mut tasks = use_resource(move || {
        let api = list_api.clone();
        async move { api.list_tasks().await }
    });
    let mut deleting_id = use_signal(|| None::<String>);
    let mut delete_failed = use_signal(|| false);

    let remove = use_callback(move |id: String| {
        let api = api.clone();
        spawn(async move {
            deleting_id.set(Some(id.clone()));
            delete_failed.set(false);
            match api.delete_task(&id).await {
                // Already gone (e.g. deleted in another tab): just refresh the list.
                Ok(()) | Err(ApiError::NotFound) => {}
                Err(_) => delete_failed.set(true),
            }
            deleting_id.set(None);
            tasks.restart();
        });
    });

    let body = match &*tasks.read() {
        Some(Err(_)) => rsx! {
            ErrorMessage { retrying: tasks.pending(), onretry: move |_| tasks.restart() }
        },
        None => rsx! {
            div { class: card("rounded-lg"),
                LoadingState { "Loading tasks…" }
            }
        },
        Some(Ok(list)) if list.is_empty() => rsx! {
            div { class: card("rounded-lg"),
                div { class: "flex min-h-56 flex-col items-center justify-center p-8 text-center",
                    ListTodo { size: 32, class: "mb-3 text-muted-foreground" }
                    h2 { class: "mb-1 text-base font-semibold", "No tasks yet" }
                    p { class: "mb-4 text-sm text-muted-foreground", "Create a task to get started." }
                    Link {
                        to: Route::NewTask {},
                        class: button(ButtonVariant::Outline, ButtonSize::Default),
                        "Create task"
                    }
                }
            }
        },
        Some(Ok(list)) => rsx! {
            div { class: card("rounded-lg"),
                div { class: "relative w-full overflow-x-auto",
                    table { class: "w-full text-sm",
                        thead {
                            tr { class: "border-b bg-muted/30",
                                th { class: "h-10 py-0 pr-2 pl-5 text-left align-middle font-medium whitespace-nowrap text-foreground",
                                    "Task"
                                }
                                th { class: "h-10 px-2 text-left align-middle font-medium whitespace-nowrap text-foreground",
                                    "Status"
                                }
                                th { class: "h-10 py-0 pr-4 pl-2 text-right align-middle",
                                    span { class: "sr-only", "Actions" }
                                }
                            }
                        }
                        tbody { id: "tasks", class: "[&_tr:last-child]:border-0",
                            for task in list.iter().cloned() {
                                TaskRow {
                                    key: "{task.id}",
                                    deleting: deleting_id.read().as_deref() == Some(task.id.as_str()),
                                    ondelete: {
                                        let id = task.id.clone();
                                        move |_| remove.call(id.clone())
                                    },
                                    task,
                                }
                            }
                        }
                    }
                }
            }
        },
    };

    rsx! {
        PageTitle {}
        PageContent {
            div { class: "mb-6 flex items-center justify-between gap-4",
                div {
                    h1 { class: "mb-1 text-2xl font-bold text-foreground", "Tasks" }
                    p { class: "m-0 text-sm text-muted-foreground", "Create and manage your tasks." }
                }
                Link {
                    to: Route::NewTask {},
                    class: button(ButtonVariant::Default, ButtonSize::Default),
                    Plus { size: 17 }
                    "New task"
                }
            }
            if delete_failed() {
                ErrorMessage {
                    class: "mb-4",
                    message: "The task could not be deleted. Please try again.",
                }
            }
            {body}
        }
    }
}
