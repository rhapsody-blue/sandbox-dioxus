//! Web app: a Dioxus fullstack build. The `web` feature builds the wasm client;
//! the `server` feature builds the native server, which renders the pages and
//! also serves the JSON API under `/api` from the same origin.

use client::ApiClient;
use dioxus::prelude::*;

#[cfg(feature = "server")]
mod server;

const TAILWIND_CSS: Asset = asset!("/assets/tailwind.css");

fn main() {
    #[cfg(feature = "server")]
    dioxus::serve(
        || async move { Ok(dioxus::server::router(App).merge(server::api_router().await?)) },
    );

    #[cfg(not(feature = "server"))]
    dioxus::launch(App);
}

#[component]
fn App() -> Element {
    use_context_provider(|| ApiClient::new(api_base_url()));
    rsx! {
        document::Link { rel: "stylesheet", href: TAILWIND_CSS }
        ui::App {}
    }
}

/// The browser calls the API on the page's own origin.
#[cfg(target_arch = "wasm32")]
fn api_base_url() -> String {
    web_sys::window()
        .and_then(|window| window.location().origin().ok())
        .unwrap_or_default()
}

/// During server rendering, requests (if any) go to this server itself.
#[cfg(not(target_arch = "wasm32"))]
fn api_base_url() -> String {
    let port = std::env::var("PORT").unwrap_or_else(|_| "8080".to_owned());
    format!("http://127.0.0.1:{port}")
}
