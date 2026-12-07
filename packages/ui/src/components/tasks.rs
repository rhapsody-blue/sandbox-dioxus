//! Task components, ported from sandbox-go-nuxtjs (`components/tasks/`).

use client::{ApiClient, ApiError};
use dioxus::prelude::*;
use shared::validation::{TITLE_MAX_LENGTH, TaskFormValues, messages_for};
use shared::{Task, TaskStatus, ValidationIssue};

use crate::classes::{ButtonSize, ButtonVariant, button, field};
use crate::components::confirm::use_confirm;
use crate::components::feedback::{AlertMessage, ErrorMessage};
use crate::components::icons::{Check, ChevronDown, Trash};
use crate::components::page::{BackLink, PageContent, PageTitle};
use crate::routes::Route;

#[component]
pub fn StatusBadge(status: TaskStatus) -> Element {
    let colors = match status {
        TaskStatus::Todo => "bg-secondary text-secondary-foreground",
        TaskStatus::InProgress => "bg-orange-50 text-orange-700",
        TaskStatus::Done => "bg-emerald-50 text-emerald-700",
    };
    rsx! {
        span { class: "inline-flex h-5 w-fit shrink-0 items-center justify-center rounded-4xl px-2 py-1 text-[10px] font-medium whitespace-nowrap {colors}",
            "{status.label()}"
        }
    }
}

/// One row of the task table.
#[component]
pub fn TaskRow(task: Task, #[props(default)] deleting: bool, ondelete: EventHandler) -> Element {
    rsx! {
        tr {
            id: "task_{task.id}",
            class: "border-b transition-colors hover:bg-muted/50",
            td { class: "max-w-0 py-2 pr-2 pl-5 align-middle",
                Link {
                    to: Route::TaskDetail {
                        id: task.id.clone(),
                    },
                    class: "grid gap-1",
                    strong { class: "truncate font-medium text-foreground hover:text-primary",
                        "{task.title}"
                    }
                    if let Some(description) = &task.description {
                        span { class: "truncate text-xs text-muted-foreground", "{description}" }
                    }
                }
            }
            td { class: "p-2 align-middle whitespace-nowrap",
                StatusBadge { status: task.status }
            }
            td { class: "py-2 pr-4 pl-2 text-right align-middle whitespace-nowrap",
                DeleteTaskButton {
                    title: task.title.clone(),
                    variant: DeleteVariant::Icon,
                    disabled: deleting,
                    onconfirm: ondelete,
                }
            }
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum DeleteVariant {
    /// The list row's trash button.
    Icon,
    /// "Delete" on the detail page.
    #[default]
    Button,
}

/// Asks for confirmation, then calls `onconfirm`; the page performs the delete.
#[component]
pub fn DeleteTaskButton(
    title: String,
    #[props(default)] variant: DeleteVariant,
    #[props(default)] disabled: bool,
    onconfirm: EventHandler,
) -> Element {
    let confirm = use_confirm();
    let label = format!("Delete {title}");
    let onclick = move |_| {
        let message = format!("Delete “{title}”? This action cannot be undone.");
        spawn(async move {
            if confirm.request(message).await {
                onconfirm.call(());
            }
        });
    };
    match variant {
        DeleteVariant::Icon => rsx! {
            button {
                r#type: "button",
                class: button(ButtonVariant::Ghost, ButtonSize::Icon),
                "aria-label": "{label}",
                disabled,
                onclick,
                Trash { size: 16 }
            }
        },
        DeleteVariant::Button => rsx! {
            button {
                r#type: "button",
                class: button(ButtonVariant::DestructiveOutline, ButtonSize::Default),
                "aria-label": "{label}",
                disabled,
                onclick,
                Trash { size: 16 }
                " Delete"
            }
        },
    }
}

/// The create form (no `task`) and the edit form (`task`). It validates on the
/// client, sends the request, and opens the task on success. Validation issues
/// from the API (400) appear on the fields, other errors as an alert above
/// the form. On edit, a 404 (the task was deleted meanwhile) calls `onmissing`.
#[component]
pub fn TaskForm(
    task: Option<Task>,
    submit_label: String,
    cancel_to: Route,
    onmissing: Option<EventHandler>,
) -> Element {
    let api = use_context::<ApiClient>();
    let navigator = use_navigator();
    let editing_id = task.as_ref().map(|task| task.id.clone());
    let editing = editing_id.is_some();
    let mut values = use_signal(|| {
        task.as_ref()
            .map(TaskFormValues::from_task)
            .unwrap_or_default()
    });
    let mut issues = use_signal(Vec::<ValidationIssue>::new);
    let mut failed = use_signal(|| false);
    let mut processing = use_signal(|| false);

    let onsubmit = move |event: FormEvent| {
        event.prevent_default();
        if processing() {
            return;
        }
        failed.set(false);
        let current = values();
        let found = current.validate();
        let valid = found.is_empty();
        issues.set(found);
        if !valid {
            return;
        }
        processing.set(true);
        let api = api.clone();
        let editing_id = editing_id.clone();
        spawn(async move {
            let saved = match &editing_id {
                None => api.create_task(&current.to_create()).await,
                Some(id) => api.update_task(id, &current.to_update()).await,
            };
            processing.set(false);
            match saved {
                Ok(task) => {
                    navigator.push(Route::TaskDetail { id: task.id });
                }
                Err(ApiError::Validation(found)) => issues.set(found),
                Err(ApiError::NotFound) if onmissing.is_some() => {
                    if let Some(onmissing) = onmissing {
                        onmissing.call(());
                    }
                }
                Err(_) => failed.set(true),
            }
        });
    };

    let title_error = messages_for(&issues.read(), "title");
    let description_error = messages_for(&issues.read(), "description");
    let status_error = messages_for(&issues.read(), "status");
    let status = values.read().status;

    rsx! {
        form { class: "grid gap-5", novalidate: true, onsubmit,
            if failed() {
                ErrorMessage {}
            }

            div { class: "grid gap-2 text-xs font-semibold text-foreground/80",
                label { r#for: "task_title",
                    "Task name "
                    span { class: "text-rose-600", "*" }
                }
                input {
                    id: "task_title",
                    r#type: "text",
                    name: "title",
                    required: true,
                    maxlength: "{TITLE_MAX_LENGTH}",
                    placeholder: "e.g. Prepare project proposal",
                    class: field("h-9 py-1"),
                    value: "{values.read().title}",
                    "aria-invalid": title_error.is_some().then_some("true"),
                    "aria-describedby": title_error.is_some().then_some("task_title_error"),
                    oninput: move |event| values.write().title = event.value(),
                }
                if let Some(message) = &title_error {
                    p {
                        id: "task_title_error",
                        class: "text-xs font-normal text-destructive",
                        "{message}"
                    }
                }
            }

            div { class: "grid gap-2 text-xs font-semibold text-foreground/80",
                label { r#for: "task_description",
                    "Description "
                    span { class: "ml-1 text-[11px] font-normal text-muted-foreground",
                        "Optional"
                    }
                }
                textarea {
                    id: "task_description",
                    name: "description",
                    rows: "5",
                    placeholder: "Add a few details to help you get started...",
                    class: field("min-h-28 resize-y py-2"),
                    value: "{values.read().description}",
                    "aria-invalid": description_error.is_some().then_some("true"),
                    "aria-describedby": description_error.is_some().then_some("task_description_error"),
                    oninput: move |event| values.write().description = event.value(),
                }
                if let Some(message) = &description_error {
                    p {
                        id: "task_description_error",
                        class: "text-xs font-normal text-destructive",
                        "{message}"
                    }
                }
            }

            if editing {
                div { class: "grid gap-2 text-xs font-semibold text-foreground/80",
                    label { r#for: "task_status", "Status" }
                    div { class: "relative",
                        select {
                            id: "task_status",
                            name: "status",
                            class: field("h-9 appearance-none pr-8"),
                            value: status.map(TaskStatus::as_str),
                            "aria-invalid": status_error.is_some().then_some("true"),
                            "aria-describedby": status_error.is_some().then_some("task_status_error"),
                            onchange: move |event| values.write().status = TaskStatus::parse(&event.value()),
                            for option in TaskStatus::ALL {
                                option {
                                    value: option.as_str(),
                                    selected: status == Some(option),
                                    "{option.label()}"
                                }
                            }
                        }
                        ChevronDown {
                            size: 16,
                            class: "pointer-events-none absolute top-1/2 right-2.5 -translate-y-1/2 text-muted-foreground",
                        }
                    }
                    if let Some(message) = &status_error {
                        p {
                            id: "task_status_error",
                            class: "text-xs font-normal text-destructive",
                            "{message}"
                        }
                    }
                }
            }

            div { class: "flex items-center justify-between gap-4 border-t pt-4 text-[10px] text-muted-foreground max-sm:flex-col max-sm:items-start",
                span {
                    span { class: "text-rose-600", "*" }
                    " Required field"
                }
                div { class: "flex items-center gap-2 self-end",
                    Link {
                        to: cancel_to,
                        class: button(ButtonVariant::Outline, ButtonSize::Form),
                        "Cancel"
                    }
                    button {
                        r#type: "submit",
                        class: button(ButtonVariant::Default, ButtonSize::Form),
                        disabled: processing(),
                        if processing() {
                            "Saving…"
                        } else {
                            Check { size: 17 }
                            " {submit_label}"
                        }
                    }
                }
            }
        }
    }
}

/// A task id that does not exist (404), inside the sidebar layout.
#[component]
pub fn TaskNotFound() -> Element {
    rsx! {
        PageTitle { title: "Task not found" }
        PageContent { narrow: true,
            BackLink { to: Route::TaskList {}, label: "Back to tasks" }
            AlertMessage { "Task not found." }
        }
    }
}
