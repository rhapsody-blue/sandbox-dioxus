//! Renders the pages to HTML (dioxus-ssr) against the real API (`test-server`),
//! after their data has loaded, as the browser would show them.

use std::{rc::Rc, time::Duration};

use client::ApiClient;
use dioxus::dioxus_core::NoOpMutations;
use dioxus::history::{History, MemoryHistory};
use dioxus::prelude::*;
use shared::{CreateTask, Task, TaskStatus, UpdateTask};
use test_server::TestServer;

#[derive(Props, Clone, PartialEq)]
struct HarnessProps {
    base_url: String,
    path: String,
}

/// What `web` does (the API client context) plus an in-memory history that
/// starts at `path`.
#[allow(non_snake_case)]
fn Harness(props: HarnessProps) -> Element {
    use_hook(|| {
        provide_context(
            Rc::new(MemoryHistory::with_initial_path(props.path.clone())) as Rc<dyn History>,
        )
    });
    use_context_provider(|| ApiClient::new(props.base_url.clone()));
    rsx! {
        ui::App {}
    }
}

/// Renders `path` until `done` accepts the HTML (data loads asynchronously).
async fn render_until(server: &TestServer, path: &str, done: impl Fn(&str) -> bool) -> String {
    let mut dom = VirtualDom::new_with_props(
        Harness,
        HarnessProps {
            base_url: server.base_url.clone(),
            path: path.to_owned(),
        },
    );
    dom.rebuild_in_place();
    let deadline = tokio::time::Instant::now() + Duration::from_secs(10);
    loop {
        let html = dioxus_ssr::render(&dom);
        if done(&html) {
            return html;
        }
        if tokio::time::timeout_at(deadline, dom.wait_for_work())
            .await
            .is_err()
        {
            panic!("timed out rendering {path}; last HTML:\n{html}");
        }
        dom.render_immediate(&mut NoOpMutations);
    }
}

async fn create(server: &TestServer, title: &str, description: Option<&str>) -> Task {
    ApiClient::new(&server.base_url)
        .create_task(&CreateTask {
            title: title.to_owned(),
            description: description.map(str::to_owned),
        })
        .await
        .unwrap()
}

const MISSING_ID: &str = "01a25099-0000-7000-8000-000000000000";

#[tokio::test]
async fn the_list_shows_an_empty_state() {
    let server = TestServer::start().await;
    let html = render_until(&server, "/", |html| !html.contains("Loading tasks…")).await;
    assert!(html.contains("No tasks yet"), "{html}");
    assert!(html.contains(r#"href="/tasks/new""#));
    assert!(html.contains("Create task"));
}

#[tokio::test]
async fn the_list_shows_rows_newest_first() {
    let server = TestServer::start().await;
    let first = create(&server, "Write docs", Some("First draft")).await;
    let second = create(&server, "Review <PRs>", None).await;
    ApiClient::new(&server.base_url)
        .update_task(
            &second.id,
            &UpdateTask {
                status: Some(TaskStatus::InProgress),
                ..UpdateTask::default()
            },
        )
        .await
        .unwrap();

    let html = render_until(&server, "/", |html| html.contains("id=\"tasks\"")).await;
    let first_row = html.find(&format!("task_{}", first.id)).unwrap();
    let second_row = html.find(&format!("task_{}", second.id)).unwrap();
    assert!(second_row < first_row, "newest first");
    assert!(html.contains("First draft"));
    assert!(html.contains("In progress"));
    assert!(html.contains("To do"));
    // Text is escaped, and the delete buttons are labeled with the title.
    assert!(html.contains("Review &#60;PRs&#62;"));
    assert!(!html.contains("<PRs>"));
    assert!(html.contains(r#"aria-label="Delete Write docs""#));
    assert!(html.contains(&format!(r#"href="/tasks/{}""#, first.id)));
}

#[tokio::test]
async fn the_detail_page_shows_the_task() {
    let server = TestServer::start().await;
    let task = create(&server, "Write docs", None).await;
    let path = format!("/tasks/{}", task.id);
    let html = render_until(&server, &path, |html| !html.contains("Loading task…")).await;
    assert!(html.contains("<h1"));
    assert!(html.contains("Write docs"));
    assert!(html.contains("No description has been added."));
    assert!(html.contains("To do"));
    assert!(html.contains(&format!(r#"href="/tasks/{}/edit""#, task.id)));
    assert!(html.contains(r#"aria-label="Delete Write docs""#));
    // The confirmation dialog is part of the layout, closed.
    assert!(html.contains(r#"id="confirm-dialog""#));
    assert!(!html.contains("<dialog open"));
}

#[tokio::test]
async fn missing_tasks_show_task_not_found_inside_the_layout() {
    let server = TestServer::start().await;
    for path in [
        format!("/tasks/{MISSING_ID}"),
        format!("/tasks/{MISSING_ID}/edit"),
        "/tasks/not-a-uuid".to_owned(),
    ] {
        let html = render_until(&server, &path, |html| !html.contains("Loading task…")).await;
        assert!(html.contains("Task not found."), "{path}: {html}");
        assert!(html.contains("<aside"), "{path}: sidebar");
        assert!(html.contains("Back to tasks"));
    }
}

#[tokio::test]
async fn the_new_task_form_has_no_status_and_no_errors() {
    let server = TestServer::start().await;
    let html = render_until(&server, "/tasks/new", |html| html.contains("<form")).await;
    assert!(html.contains("Create a task"));
    assert!(html.contains(r#"id="task_title""#));
    assert!(html.contains(r#"maxlength="200""#));
    assert!(html.contains(r#"id="task_description""#));
    assert!(!html.contains(r#"id="task_status""#));
    // The attribute, not the `aria-invalid:` Tailwind variants in the classes.
    assert!(!html.contains("aria-invalid=\""));
    assert!(!html.contains("aria-describedby=\"task_"));
    assert!(html.contains("Create task"));
}

#[tokio::test]
async fn the_edit_form_starts_with_the_task_values() {
    let server = TestServer::start().await;
    let task = create(&server, "Write docs", Some("First draft")).await;
    ApiClient::new(&server.base_url)
        .update_task(
            &task.id,
            &UpdateTask {
                status: Some(TaskStatus::Done),
                ..UpdateTask::default()
            },
        )
        .await
        .unwrap();

    let path = format!("/tasks/{}/edit", task.id);
    let html = render_until(&server, &path, |html| html.contains("<form")).await;
    assert!(html.contains(r#"value="Write docs""#), "{html}");
    assert!(html.contains("First draft"));
    assert!(html.contains(r#"id="task_status""#));
    let options: Vec<_> = TaskStatus::ALL
        .iter()
        .map(|status| status.label())
        .collect();
    for label in options {
        assert!(html.contains(label));
    }
    assert!(html.contains("Save changes"));
    assert!(html.contains(&format!(r#"href="/tasks/{}""#, task.id)));
}

#[tokio::test]
async fn unknown_paths_render_without_the_layout() {
    let server = TestServer::start().await;
    let html = render_until(&server, "/no/such/page", |html| html.contains("<section")).await;
    assert!(html.contains("Page not found"));
    assert!(!html.contains("<aside"));
}
