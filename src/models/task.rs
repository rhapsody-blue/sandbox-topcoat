use toasty::stmt::{Timestamp, Uuid};

use super::User;

#[derive(Debug, Clone, Copy, PartialEq, Eq, toasty::Embed)]
#[column(rename_all = "SCREAMING_SNAKE_CASE", type = varchar(20))]
pub enum TaskStatus {
    Todo,
    InProgress,
    Done,
}

impl TaskStatus {
    pub const ALL: [Self; 3] = [Self::Todo, Self::InProgress, Self::Done];

    /// The value stored in the database and sent by forms.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Todo => "TODO",
            Self::InProgress => "IN_PROGRESS",
            Self::Done => "DONE",
        }
    }

    /// The text shown to people.
    pub fn label(self) -> &'static str {
        match self {
            Self::Todo => "To do",
            Self::InProgress => "In progress",
            Self::Done => "Done",
        }
    }

    pub fn parse(value: &str) -> Option<Self> {
        Self::ALL
            .into_iter()
            .find(|status| status.as_str() == value)
    }
}

/// Stored for parity with the other sandboxes; the UI does not show it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, toasty::Embed)]
#[column(rename_all = "SCREAMING_SNAKE_CASE", type = varchar(20))]
pub enum TaskPriority {
    Low,
    Medium,
    High,
}

#[derive(Debug, toasty::Model)]
pub struct Task {
    #[key]
    #[auto(uuid(v4))]
    pub id: Uuid,

    #[column(type = varchar(200))]
    pub title: String,

    /// `None` when blank.
    #[column(type = text)]
    pub description: Option<String>,

    #[default(TaskStatus::Todo)]
    pub status: TaskStatus,

    #[default(TaskPriority::Medium)]
    pub priority: TaskPriority,

    pub due_date: Option<Timestamp>,

    #[index]
    pub owner_id: Uuid,

    #[belongs_to(key = owner_id, references = id)]
    pub owner: toasty::Deferred<User>,

    /// Indexed for the newest-first task list.
    #[index]
    #[auto]
    pub created_at: Timestamp,

    #[auto]
    pub updated_at: Timestamp,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_each_status_from_its_stored_value() {
        for status in TaskStatus::ALL {
            assert_eq!(TaskStatus::parse(status.as_str()), Some(status));
        }
        assert_eq!(TaskStatus::parse("todo"), None);
    }
}
