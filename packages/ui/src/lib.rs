//! UI shared by the web and iOS apps: routes, layout, pages, and components.
//! The platform crates (`web`, `mobile`) only launch [`App`] and provide the
//! [`client::ApiClient`] context.

mod app;
pub mod classes;
pub mod components;
mod pages;
mod routes;

pub use app::App;
pub use routes::Route;
