//! The client against the real API over HTTP (`test-server`).

use client::{ApiClient, ApiError};
use shared::{CreateTask, TaskStatus, UpdateTask, ValidationIssue};
use test_server::TestServer;

async fn client() -> (TestServer, ApiClient) {
    let server = TestServer::start().await;
    let client = ApiClient::new(&server.base_url);
    (server, client)
}

#[tokio::test]
async fn health() {
    let (_server, client) = client().await;
    assert_eq!(client.health().await.unwrap().status, "ok");
}

#[tokio::test]
async fn crud_round_trip() {
    let (_server, client) = client().await;
    assert_eq!(client.list_tasks().await.unwrap(), []);

    let created = client
        .create_task(&CreateTask {
            title: "  Write docs ".to_owned(),
            description: Some("First draft".to_owned()),
        })
        .await
        .unwrap();
    assert_eq!(created.title, "Write docs");
    assert_eq!(created.description.as_deref(), Some("First draft"));
    assert_eq!(created.status, TaskStatus::Todo);

    let second = client
        .create_task(&CreateTask {
            title: "Second".to_owned(),
            description: None,
        })
        .await
        .unwrap();
    assert_eq!(second.description, None);

    // Newest first.
    let ids: Vec<_> = client
        .list_tasks()
        .await
        .unwrap()
        .into_iter()
        .map(|task| task.id)
        .collect();
    assert_eq!(ids, [second.id.clone(), created.id.clone()]);

    assert_eq!(client.get_task(&created.id).await.unwrap(), created);

    let updated = client
        .update_task(
            &created.id,
            &UpdateTask {
                description: Some(None),
                status: Some(TaskStatus::Done),
                ..UpdateTask::default()
            },
        )
        .await
        .unwrap();
    assert_eq!(updated.title, "Write docs");
    assert_eq!(updated.description, None);
    assert_eq!(updated.status, TaskStatus::Done);

    client.delete_task(&created.id).await.unwrap();
    assert_eq!(client.get_task(&created.id).await, Err(ApiError::NotFound));
    assert_eq!(
        client.delete_task(&created.id).await,
        Err(ApiError::NotFound)
    );
}

#[tokio::test]
async fn validation_errors_carry_the_issues() {
    let (_server, client) = client().await;
    let error = client
        .create_task(&CreateTask {
            title: " ".to_owned(),
            description: Some("a".repeat(2001)),
        })
        .await
        .unwrap_err();
    assert_eq!(
        error,
        ApiError::Validation(vec![
            ValidationIssue::new("title", "Title is required"),
            ValidationIssue::new(
                "description",
                "Description must be 2000 characters or fewer"
            ),
        ])
    );
}

#[tokio::test]
async fn updates_validate_before_looking_up_the_task() {
    let (_server, client) = client().await;
    let missing = "01a25099-0000-7000-8000-000000000000";
    let empty_title = UpdateTask {
        title: Some(String::new()),
        ..UpdateTask::default()
    };
    assert!(matches!(
        client.update_task(missing, &empty_title).await,
        Err(ApiError::Validation(_))
    ));
    assert_eq!(
        client
            .update_task(missing, &UpdateTask::default())
            .await
            .unwrap_err(),
        ApiError::NotFound
    );
}

#[tokio::test]
async fn ids_that_are_not_uuids_are_not_found() {
    let (_server, client) = client().await;
    for id in ["not-a-uuid", "a/b", "../health", "あ"] {
        assert_eq!(client.get_task(id).await, Err(ApiError::NotFound), "{id}");
    }
}

#[tokio::test]
async fn unreachable_servers_are_transport_errors() {
    // Bind and drop a listener to get a port nobody listens on.
    let port = std::net::TcpListener::bind("127.0.0.1:0")
        .unwrap()
        .local_addr()
        .unwrap()
        .port();
    let client = ApiClient::new(format!("http://127.0.0.1:{port}"));
    assert!(matches!(
        client.list_tasks().await,
        Err(ApiError::Transport(_))
    ));
}
