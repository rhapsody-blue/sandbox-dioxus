//! The shared types against the JSON the API produces (`openapi/openapi.yaml`).

use shared::{ErrorBody, Task, TaskPriority, TaskStatus, UpdateTask, ValidationIssue};

#[test]
fn tasks_deserialize_from_the_api_shape() {
    let task: Task = serde_json::from_value(serde_json::json!({
        "id": "01a25099-4f45-70fe-b913-f641645a86a3",
        "title": "Prepare project proposal",
        "description": null,
        "status": "IN_PROGRESS",
        "priority": "MEDIUM",
        "dueDate": null,
        "createdAt": "2026-12-07T13:02:34.309Z",
        "updatedAt": "2026-12-07T13:02:34.309Z"
    }))
    .unwrap();
    assert_eq!(task.status, TaskStatus::InProgress);
    assert_eq!(task.priority, TaskPriority::Medium);
    assert_eq!(task.description, None);
    assert_eq!(task.created_at, "2026-12-07T13:02:34.309Z");
}

#[test]
fn statuses_round_trip_through_their_api_values() {
    for status in TaskStatus::ALL {
        let json = serde_json::to_value(status).unwrap();
        assert_eq!(json, status.as_str());
        assert_eq!(TaskStatus::parse(status.as_str()), Some(status));
    }
    assert_eq!(TaskStatus::parse("todo"), None);
    let labels: Vec<_> = TaskStatus::ALL
        .iter()
        .map(|status| status.label())
        .collect();
    assert_eq!(labels, ["To do", "In progress", "Done"]);
}

#[test]
fn empty_updates_send_an_empty_object() {
    let body = serde_json::to_value(UpdateTask::default()).unwrap();
    assert_eq!(body, serde_json::json!({}));
}

#[test]
fn error_bodies_with_and_without_issues() {
    let body: ErrorBody = serde_json::from_str(
        r#"{"error":"Request validation failed","issues":[{"path":"title","message":"Title is required"}]}"#,
    )
    .unwrap();
    assert_eq!(
        body.issues,
        [ValidationIssue::new("title", "Title is required")]
    );
    let body: ErrorBody = serde_json::from_str(r#"{"error":"Task not found"}"#).unwrap();
    assert!(body.issues.is_empty());
}
