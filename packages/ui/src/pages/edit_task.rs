use client::{ApiClient, ApiError};
use dioxus::prelude::*;

use crate::classes::card;
use crate::components::feedback::{ErrorMessage, LoadingState};
use crate::components::page::{BackLink, PageContent, PageHeader, PageTitle};
use crate::components::tasks::{TaskForm, TaskNotFound};
use crate::routes::Route;

/// `/tasks/:id/edit` (sandbox-go-nuxtjs `pages/tasks/[id]/edit.vue`).
#[component]
pub fn EditTask(id: String) -> Element {
    let api = use_context::<ApiClient>();
    let mut task = use_resource(use_reactive!(|id| {
        let api = api.clone();
        async move { api.get_task(&id).await }
    }));
    // Also set when the task disappears between loading and saving.
    let mut deleted_while_editing = use_signal(|| false);

    if deleted_while_editing() || matches!(&*task.read(), Some(Err(ApiError::NotFound))) {
        return rsx! {
            TaskNotFound {}
        };
    }

    let content = match &*task.read() {
        Some(Err(_)) => rsx! {
            PageTitle { title: "Error" }
            ErrorMessage { retrying: task.pending(), onretry: move |_| task.restart() }
        },
        None => rsx! {
            PageTitle { title: "Edit task" }
            div { class: card("rounded-xl p-6 max-md:p-4"),
                LoadingState { "Loading task…" }
            }
        },
        Some(Ok(loaded)) => rsx! {
            PageTitle { title: "Edit task" }
            div { class: card("rounded-xl p-6 max-md:p-4"),
                TaskForm {
                    task: loaded.clone(),
                    submit_label: "Save changes",
                    cancel_to: Route::TaskDetail {
                        id: id.clone(),
                    },
                    onmissing: move |_| deleted_while_editing.set(true),
                }
            }
        },
    };

    rsx! {
        PageContent { narrow: true,
            BackLink {
                to: Route::TaskDetail {
                    id: id.clone(),
                },
                label: "Back to task",
            }
            PageHeader {
                title: "Edit task",
                subtitle: "Make changes to keep things up to date.",
            }
            {content}
        }
    }
}
