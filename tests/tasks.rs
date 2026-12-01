use app::models::{Task, TaskStatus, User};
use laravel::model::create;
use laravel::testing::prelude::*;

#[laravel::test]
async fn guests_cannot_open_the_task_board(app: Application) {
    app.get("/tasks").await.assert_redirect_to("/login");
}

#[laravel::test]
async fn a_user_can_add_move_and_delete_a_task(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.post("/tasks")
        .acting_as(&user)
        .form([("title", "Read the docs"), ("notes", "Start with models")])
        .follow_redirects()
        .await
        .assert_ok()
        .assert_inertia()
        .component("Tasks/Index")
        .flash("notice", "Task added.")
        .equals("tasks.0.status", "todo");

    let task = Task::query().filter(Task::user_id.eq(user.id)).first().await?.unwrap();
    assert_eq!(task.notes.as_deref(), Some("Start with models"));
    let path = format!("/tasks/{}", task.id);

    app.patch(&path)
        .acting_as(&user)
        .form([("status", "in_progress")])
        .await
        .assert_redirect_to("/tasks");
    assert_eq!(Task::find_or_fail(task.id).await?.status, TaskStatus::InProgress);

    app.delete(&path).acting_as(&user).await.assert_redirect_to("/tasks");
    app.assert_database_missing("tasks", json!({ "id": task.id })).await;

    Ok(())
}

#[laravel::test]
async fn task_forms_reject_invalid_input(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.post("/tasks")
        .acting_as(&user)
        .from("/tasks")
        .form([("title", " ")])
        .await
        .assert_redirect_back_with_errors(&["title"]);
    app.assert_database_count("tasks", 0).await;

    let task = create!(Task {
        user_id: user.id,
        title: "Read the docs",
        status: TaskStatus::Todo,
    })
    .await?;

    app.patch(format!("/tasks/{}", task.id))
        .acting_as(&user)
        .from("/tasks")
        .form([("status", "archived")])
        .await
        .assert_redirect_back_with_errors(&["status"]);
    assert_eq!(Task::find_or_fail(task.id).await?.status, TaskStatus::Todo);

    Ok(())
}

#[laravel::test]
async fn tasks_belong_to_one_account(app: Application) -> laravel::Result<()> {
    let owner = User::factory().create().await?;
    let other = User::factory().create().await?;
    let task = create!(Task {
        user_id: owner.id,
        title: "Private task",
        status: TaskStatus::Todo,
    })
    .await?;
    let path = format!("/tasks/{}", task.id);

    app.get("/tasks")
        .acting_as(&other)
        .await
        .assert_ok()
        .assert_inertia()
        .has_count("tasks", 0);

    app.patch(&path)
        .acting_as(&other)
        .form([("status", "done")])
        .await
        .assert_not_found();
    app.delete(&path).acting_as(&other).await.assert_not_found();
    assert_eq!(Task::find_or_fail(task.id).await?.status, TaskStatus::Todo);

    Ok(())
}
