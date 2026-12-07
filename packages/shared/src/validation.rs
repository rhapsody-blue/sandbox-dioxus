//! Client-side form validation. The rules and messages match the API
//! (`packages/api/src/tasks/validation.rs`), which validates again; this only
//! saves a round trip and shows the messages next to the fields.

use crate::{CreateTask, Task, TaskStatus, UpdateTask, ValidationIssue};

pub const TITLE_MAX_LENGTH: usize = 200;
pub const DESCRIPTION_MAX_LENGTH: usize = 2000;

/// What the task form edits. `status` is `None` on the create form, which
/// has no status field (new tasks start as "To do").
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct TaskFormValues {
    pub title: String,
    pub description: String,
    pub status: Option<TaskStatus>,
}

impl TaskFormValues {
    /// The edit form's starting values.
    pub fn from_task(task: &Task) -> Self {
        Self {
            title: task.title.clone(),
            description: task.description.clone().unwrap_or_default(),
            status: Some(task.status),
        }
    }

    /// Issues in the API's shape: the title is trimmed and required, lengths
    /// count characters (Unicode scalar values, like the API's `chars().count()`
    /// and PostgreSQL's `char_length`), the description is not trimmed.
    pub fn validate(&self) -> Vec<ValidationIssue> {
        let mut issues = Vec::new();
        let title = self.title.trim();
        if title.is_empty() {
            issues.push(ValidationIssue::new("title", "Title is required"));
        } else if title.chars().count() > TITLE_MAX_LENGTH {
            issues.push(ValidationIssue::new(
                "title",
                format!("Title must be {TITLE_MAX_LENGTH} characters or fewer"),
            ));
        }
        if self.description.chars().count() > DESCRIPTION_MAX_LENGTH {
            issues.push(ValidationIssue::new(
                "description",
                format!("Description must be {DESCRIPTION_MAX_LENGTH} characters or fewer"),
            ));
        }
        issues
    }

    /// The create request: a blank description is left out (stored as null).
    pub fn to_create(&self) -> CreateTask {
        CreateTask {
            title: self.title.clone(),
            description: description_or_none(&self.description),
        }
    }

    /// The update request: every field is sent, a blank description as null
    /// so the task shows "No description has been added.".
    pub fn to_update(&self) -> UpdateTask {
        UpdateTask {
            title: Some(self.title.clone()),
            description: Some(description_or_none(&self.description)),
            status: self.status,
        }
    }
}

/// `None` for a blank description, else the text as typed.
pub fn description_or_none(description: &str) -> Option<String> {
    if description.trim().is_empty() {
        None
    } else {
        Some(description.to_owned())
    }
}

/// The messages for one field, joined with ", " (e.g. "Title is required").
pub fn messages_for(issues: &[ValidationIssue], field: &str) -> Option<String> {
    let messages: Vec<&str> = issues
        .iter()
        .filter(|issue| issue.path == field)
        .map(|issue| issue.message.as_str())
        .collect();
    (!messages.is_empty()).then(|| messages.join(", "))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn values(title: &str, description: &str) -> TaskFormValues {
        TaskFormValues {
            title: title.to_owned(),
            description: description.to_owned(),
            status: None,
        }
    }

    #[test]
    fn a_title_is_required() {
        for title in ["", "   ", "\n\t"] {
            assert_eq!(
                values(title, "").validate(),
                [ValidationIssue::new("title", "Title is required")]
            );
        }
        assert!(values(" Write docs ", "").validate().is_empty());
    }

    #[test]
    fn lengths_count_characters_not_bytes() {
        // 200 three-byte characters (600 bytes) plus spaces that trimming removes.
        assert!(
            values(&format!(" {} ", "あ".repeat(200)), &"界".repeat(2000))
                .validate()
                .is_empty()
        );
        assert_eq!(
            values(&"あ".repeat(201), &"界".repeat(2001)).validate(),
            [
                ValidationIssue::new("title", "Title must be 200 characters or fewer"),
                ValidationIssue::new(
                    "description",
                    "Description must be 2000 characters or fewer"
                ),
            ]
        );
    }

    #[test]
    fn the_description_is_not_trimmed_for_its_length() {
        let description = format!("{} ", "a".repeat(2000));
        assert_eq!(values("A", &description).validate().len(), 1);
    }

    #[test]
    fn blank_descriptions_become_none() {
        assert_eq!(description_or_none(""), None);
        assert_eq!(description_or_none("  \n "), None);
        assert_eq!(description_or_none(" as is "), Some(" as is ".to_owned()));
    }

    #[test]
    fn create_requests_leave_out_a_blank_description() {
        let body = serde_json::to_value(values("A", " ").to_create()).unwrap();
        assert_eq!(body, serde_json::json!({ "title": "A" }));
        let body = serde_json::to_value(values("A", "Notes").to_create()).unwrap();
        assert_eq!(
            body,
            serde_json::json!({ "title": "A", "description": "Notes" })
        );
    }

    #[test]
    fn update_requests_send_null_for_a_blank_description() {
        let mut form = values("A", "");
        form.status = Some(TaskStatus::InProgress);
        let body = serde_json::to_value(form.to_update()).unwrap();
        assert_eq!(
            body,
            serde_json::json!({ "title": "A", "description": null, "status": "IN_PROGRESS" })
        );
    }

    #[test]
    fn messages_are_grouped_by_field() {
        let issues = [
            ValidationIssue::new("title", "Title is required"),
            ValidationIssue::new("description", "Too long"),
            ValidationIssue::new("title", "Another"),
        ];
        assert_eq!(
            messages_for(&issues, "title").as_deref(),
            Some("Title is required, Another")
        );
        assert_eq!(messages_for(&issues, "status"), None);
    }
}
