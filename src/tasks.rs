//! Task authorization and form validation, shared by the task pages.

use serde::Deserialize;
use toasty::stmt::Uuid;
use topcoat::{Result, context::Cx};

use crate::{
    db::db,
    models::{Task, TaskStatus, User},
};

/// The most characters a title may have, after trimming. The
/// `tasks_title_length_check` constraint enforces the same limit.
pub const TITLE_MAX_LENGTH: usize = 200;
/// The most characters a description may have.
pub const DESCRIPTION_MAX_LENGTH: usize = 2000;

/// The tasks `user` may see and change, newest first. This and [`find_visible`]
/// are the single authorization rule: admins get every task, everyone else
/// only their own.
pub async fn visible_to(cx: &Cx, user: &User) -> Result<Vec<Task>> {
    let mut db = db(cx);
    let newest_first = Task::fields().created_at().desc();
    let tasks = if user.is_admin() {
        Task::all().order_by(newest_first).exec(&mut db).await?
    } else {
        Task::filter(Task::fields().owner_id().eq(user.id))
            .order_by(newest_first)
            .exec(&mut db)
            .await?
    };
    Ok(tasks)
}

/// The task with `id` if `user` may see it. Other users' tasks, unknown IDs,
/// and malformed IDs all give `None`, so pages answer "Task not found." alike
/// and never reveal that someone else's task exists.
pub async fn find_visible(cx: &Cx, user: &User, id: &str) -> Result<Option<Task>> {
    let Ok(id) = id.parse::<Uuid>() else {
        return Ok(None);
    };
    let task = Task::filter_by_id(id).first().exec(&mut db(cx)).await?;
    Ok(task.filter(|task| user.is_admin() || task.owner_id == user.id))
}

/// The fields a task form posts. Missing fields count as empty.
#[derive(Debug, Default, Deserialize)]
#[serde(default)]
pub struct TaskForm {
    pub title: String,
    pub description: String,
    /// Only the edit form has a status field.
    pub status: Option<String>,
}

impl TaskForm {
    /// The form filled in with `task`'s current values, for the edit page.
    pub fn from_task(task: &Task) -> Self {
        Self {
            title: task.title.clone(),
            description: task.description.clone().unwrap_or_default(),
            status: Some(task.status.as_str().to_owned()),
        }
    }

    /// Normalizes and validates the form: trims the title, turns a blank
    /// description into `None`, and checks the lengths and the status.
    pub fn validate(&self) -> Result<ValidTask, FieldErrors> {
        let mut errors = FieldErrors::default();

        let title = self.title.trim();
        if title.is_empty() {
            errors.title = Some("Title is required");
        } else if title.chars().count() > TITLE_MAX_LENGTH {
            errors.title = Some("Title must be 200 characters or less");
        }

        let description = Some(self.description.as_str()).filter(|d| !d.trim().is_empty());
        if description.is_some_and(|d| d.chars().count() > DESCRIPTION_MAX_LENGTH) {
            errors.description = Some("Description must be 2000 characters or less");
        }

        let status = match self.status.as_deref() {
            None => None,
            Some(value) => {
                let status = TaskStatus::parse(value);
                if status.is_none() {
                    errors.status = Some("Status is not a valid status");
                }
                status
            }
        };

        if errors.is_empty() {
            Ok(ValidTask {
                title: title.to_owned(),
                description: description.map(str::to_owned),
                status,
            })
        } else {
            Err(errors)
        }
    }
}

/// A validated, normalized task form.
#[derive(Debug, PartialEq, Eq)]
pub struct ValidTask {
    pub title: String,
    pub description: Option<String>,
    /// `None` when the form had no status field (the new task form).
    pub status: Option<TaskStatus>,
}

/// One message per invalid field.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct FieldErrors {
    pub title: Option<&'static str>,
    pub description: Option<&'static str>,
    pub status: Option<&'static str>,
}

impl FieldErrors {
    pub fn is_empty(&self) -> bool {
        self.title.is_none() && self.description.is_none() && self.status.is_none()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn form(title: &str, description: &str, status: Option<&str>) -> TaskForm {
        TaskForm {
            title: title.to_owned(),
            description: description.to_owned(),
            status: status.map(str::to_owned),
        }
    }

    #[test]
    fn normalizes_a_valid_form() {
        assert_eq!(
            form("  Write tests  ", "   ", Some("DONE")).validate(),
            Ok(ValidTask {
                title: "Write tests".to_owned(),
                description: None,
                status: Some(TaskStatus::Done),
            })
        );
        assert_eq!(
            form("Write tests", " Details ", None)
                .validate()
                .unwrap()
                .description
                .as_deref(),
            Some(" Details ")
        );
    }

    #[test]
    fn requires_a_title() {
        let errors = form("   ", "", None).validate().unwrap_err();
        assert_eq!(errors.title, Some("Title is required"));
    }

    #[test]
    fn limits_lengths_in_characters() {
        assert!(
            form(&"あ".repeat(200), &"é".repeat(2000), None)
                .validate()
                .is_ok()
        );

        let errors = form(&"a".repeat(201), &"a".repeat(2001), None)
            .validate()
            .unwrap_err();
        assert_eq!(errors.title, Some("Title must be 200 characters or less"));
        assert_eq!(
            errors.description,
            Some("Description must be 2000 characters or less")
        );
    }

    #[test]
    fn rejects_an_unknown_status() {
        let errors = form("Title", "", Some("ARCHIVED")).validate().unwrap_err();
        assert_eq!(errors.status, Some("Status is not a valid status"));
    }
}
