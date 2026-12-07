use dioxus::prelude::*;

use crate::classes::card;
use crate::components::page::{BackLink, PageContent, PageHeader, PageTitle};
use crate::components::tasks::TaskForm;
use crate::routes::Route;

/// `/tasks/new` (sandbox-go-nuxtjs `pages/tasks/new.vue`).
#[component]
pub fn NewTask() -> Element {
    rsx! {
        PageTitle { title: "New task" }
        PageContent { narrow: true,
            BackLink { to: Route::TaskList {}, label: "Back to tasks" }
            PageHeader {
                title: "Create a task",
                subtitle: "Write it down, then make it happen.",
            }
            div { class: card("rounded-xl p-6 max-md:p-4"),
                TaskForm {
                    submit_label: "Create task",
                    cancel_to: Route::TaskList {},
                }
            }
        }
    }
}
