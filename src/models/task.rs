use laravel::auth::{Access, policy};
use laravel::model::model;
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};

use super::User;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize, Serialize, laravel::Enum)]
#[serde(rename_all = "snake_case")]
pub enum TaskStatus {
    Todo,
    InProgress,
    Done,
}

#[model]
pub struct Task {
    pub id: i64,
    pub user_id: i64,
    pub title: String,
    pub notes: Option<String>,
    pub status: TaskStatus,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

pub struct TaskPolicy;

#[policy]
impl TaskPolicy {
    pub fn manage(user: &User, task: &Task) -> Access {
        if user.id == task.user_id {
            Access::allow()
        } else {
            Access::deny_as_not_found()
        }
    }
}
