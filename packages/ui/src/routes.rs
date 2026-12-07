// The catch-all route makes parsing infallible, so the code `Routable` derives
// for the parse error is unreachable. Scoped to this module.
#![allow(unreachable_code)]

use dioxus::prelude::*;

use crate::components::layout::AppLayout;
use crate::pages::{Home, NotFound};

/// Routes shared by the web and iOS apps.
#[derive(Debug, Clone, PartialEq, Routable)]
#[rustfmt::skip]
pub enum Route {
    #[layout(AppLayout)]
        #[route("/")]
        Home {},
    #[end_layout]
    // Unknown paths render without the sidebar, like the other sandboxes.
    #[route("/:..segments")]
    NotFound { segments: Vec<String> },
}
