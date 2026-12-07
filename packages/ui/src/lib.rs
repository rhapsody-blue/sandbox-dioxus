//! The web app's UI: routes, layout, pages, and components. `web` launches
//! [`App`] and provides the [`client::ApiClient`] context.

mod app;
pub mod classes;
pub mod components;
mod pages;
mod routes;

pub use app::App;
pub use routes::Route;
