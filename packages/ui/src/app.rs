use dioxus::prelude::*;

use crate::routes::Route;

/// Root component. Expects an [`client::ApiClient`] in the context.
#[component]
pub fn App() -> Element {
    rsx! {
        document::Title { "Task Manager" }
        Router::<Route> {}
    }
}
