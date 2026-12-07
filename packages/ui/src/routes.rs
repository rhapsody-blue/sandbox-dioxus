// The catch-all route makes parsing infallible, so the code `Routable` derives
// for the parse error is unreachable. Scoped to this module.
#![allow(unreachable_code)]

use dioxus::prelude::*;

use crate::components::layout::AppLayout;
use crate::pages::{EditTask, NewTask, NotFound, TaskDetail, TaskList};

/// The app's pages, the same paths as the other sandboxes.
#[derive(Debug, Clone, PartialEq, Routable)]
#[rustfmt::skip]
pub enum Route {
    #[layout(AppLayout)]
        #[route("/")]
        TaskList {},
        // Before `/tasks/:id`, so "new" is not taken for an id.
        #[route("/tasks/new")]
        NewTask {},
        #[route("/tasks/:id")]
        TaskDetail { id: String },
        #[route("/tasks/:id/edit")]
        EditTask { id: String },
    #[end_layout]
    // Unknown paths render without the sidebar, like the other sandboxes.
    #[route("/:..segments")]
    NotFound { segments: Vec<String> },
}
