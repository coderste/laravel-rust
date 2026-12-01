use laravel::auth::Authenticated;
use laravel::inertia::{self, Page, props};
use laravel::model::{create, update};
use laravel::prelude::*;

use crate::models::{Task, TaskPolicy, TaskStatus, User};

#[laravel::input(fills = Task)]
#[validate(authenticated)]
pub struct NewTask {
    #[validate(required, max_length(120))]
    title: String,
    #[validate(max_length(2000))]
    notes: Option<String>,
}

#[laravel::input(fills = Task)]
#[validate(authorize(TaskPolicy::manage, route("task")))]
pub struct UpdateTask {
    status: TaskStatus,
}

pub async fn index(Authenticated(user): Authenticated<User>) -> laravel::Result<Page> {
    let tasks = Task::query()
        .filter(Task::user_id.eq(user.id))
        .order_by(Task::id.desc())
        .get()
        .await?;

    Ok(inertia::render("Tasks/Index", props! { tasks }))
}

pub async fn store(Authenticated(user): Authenticated<User>, Valid(form): Valid<NewTask>) -> laravel::Result<Redirect> {
    create!(Task {
        user_id: user.id,
        status: TaskStatus::Todo,
        ..form
    })
    .await?;

    inertia::flash("notice", "Task added.")?;
    Ok(redirect!(index))
}

pub async fn update(mut task: Task, Valid(form): Valid<UpdateTask>) -> laravel::Result<Redirect> {
    update!(task { ..form }).await?;

    inertia::flash("notice", "Task moved.")?;
    Ok(redirect!(index))
}

pub async fn destroy(user: Authenticated<User>, task: Task) -> laravel::Result<Redirect> {
    user.authorize(TaskPolicy::manage, &task).await?;
    task.delete().await?;

    inertia::flash("notice", "Task deleted.")?;
    Ok(redirect!(index))
}
