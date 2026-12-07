//! Types shared by the server-free crates (`client`, `ui`): the JSON bodies of
//! the API (`openapi/openapi.yaml`) and the form validation that runs before a
//! request is sent. No server-only dependencies: this crate is compiled for
//! wasm32 too.

mod task;
pub mod validation;

pub use task::{
    CreateTask, ErrorBody, Health, Task, TaskPriority, TaskStatus, UpdateTask, ValidationIssue,
};
