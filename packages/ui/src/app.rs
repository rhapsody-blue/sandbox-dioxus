use dioxus::prelude::*;

use crate::routes::Route;

/// Root component. Expects an [`client::ApiClient`] in the context. Each page
/// sets the document title with [`crate::components::page::PageTitle`].
#[component]
pub fn App() -> Element {
    rsx! {
        Router::<Route> {}
    }
}
