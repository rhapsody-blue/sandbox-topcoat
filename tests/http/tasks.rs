use sandbox_topcoat::models::{Role, TaskStatus};

use crate::support::{TestApp, create_task, create_user, find_task, set_status};

async fn signed_in_app() -> (TestApp, sandbox_topcoat::models::User) {
    let mut app = TestApp::new().await;
    let user = create_user(&app.db, Role::User).await;
    app.sign_in(&user).await;
    (app, user)
}

#[tokio::test]
async fn lists_tasks_newest_first() {
    let (mut app, user) = signed_in_app().await;
    create_task(&app.db, &user, "Older task").await;
    create_task(&app.db, &user, "Newer task").await;

    let response = app.get("/").await;
    assert_eq!(response.status, 200);
    let newer = response.body.find("Newer task").unwrap();
    let older = response.body.find("Older task").unwrap();
    assert!(newer < older, "newest first");
    assert!(
        response
            .body
            .contains("Delete “Newer task”? This action cannot be undone.")
    );
}

#[tokio::test]
async fn shows_the_empty_state() {
    let (mut app, _user) = signed_in_app().await;

    let response = app.get("/").await;
    assert!(response.body.contains("No tasks yet"));
    assert!(response.body.contains("Create task"));
}

#[tokio::test]
async fn shows_a_task() {
    let (mut app, user) = signed_in_app().await;
    let mut task = create_task(&app.db, &user, "Write the report").await;
    set_status(&app.db, &mut task, TaskStatus::InProgress).await;

    let response = app.get(&format!("/tasks/{}", task.id)).await;
    assert_eq!(response.status, 200);
    assert!(response.body.contains("Write the report"));
    assert!(response.body.contains("In progress"));
    assert!(response.body.contains("No description has been added."));
    assert!(
        response
            .body
            .contains("<title>Task details | Task Manager</title>")
    );
}

#[tokio::test]
async fn renders_task_not_found_for_missing_and_malformed_ids() {
    let (mut app, _user) = signed_in_app().await;

    for path in [
        "/tasks/00000000-0000-0000-0000-000000000000",
        "/tasks/not-a-uuid",
        "/tasks/not-a-uuid/edit",
    ] {
        let response = app.get(path).await;
        assert_eq!(response.status, 404, "{path}");
        assert!(response.body.contains("Task not found."), "{path}");
    }
}

#[tokio::test]
async fn creates_a_to_do_task_and_redirects_to_it() {
    let (mut app, user) = signed_in_app().await;

    let response = app
        .post(
            "/tasks/new",
            &[
                ("title", "  Plan the sprint  "),
                ("description", "   "),
                // New tasks always start as "To do".
                ("status", "DONE"),
                // Not a form field: the owner is always the signed-in user.
                ("owner_id", "00000000-0000-0000-0000-000000000000"),
            ],
        )
        .await;
    assert_eq!(response.status, 303, "{response:?}");
    let location = response.location.unwrap();
    let id = location.strip_prefix("/tasks/").unwrap().parse().unwrap();

    let task = find_task(&app.db, id).await.unwrap();
    assert_eq!(task.title, "Plan the sprint");
    assert_eq!(task.description, None);
    assert_eq!(task.status, TaskStatus::Todo);
    assert_eq!(task.owner_id, user.id);
}

#[tokio::test]
async fn rerenders_the_new_form_with_422_when_invalid() {
    let (mut app, _user) = signed_in_app().await;
    let long_description = "a".repeat(2001);

    let response = app
        .post(
            "/tasks/new",
            &[("title", "   "), ("description", &long_description)],
        )
        .await;
    assert_eq!(response.status, 422);
    assert!(response.body.contains("Title is required"));
    assert!(
        response
            .body
            .contains("Description must be 2000 characters or less")
    );
    assert!(
        response
            .body
            .contains(r#"aria-describedby="task_title_error""#)
    );

    let long_title = "a".repeat(201);
    let response = app.post("/tasks/new", &[("title", &long_title)]).await;
    assert_eq!(response.status, 422);
    assert!(
        response
            .body
            .contains("Title must be 200 characters or less")
    );
}

#[tokio::test]
async fn shows_the_edit_form_with_the_current_values() {
    let (mut app, user) = signed_in_app().await;
    let task = create_task(&app.db, &user, "Edit me").await;

    let response = app.get(&format!("/tasks/{}/edit", task.id)).await;
    assert_eq!(response.status, 200);
    assert!(response.body.contains(r#"value="Edit me""#));
    assert!(response.body.contains(r#"<option value="TODO" selected"#));
}

#[tokio::test]
async fn updates_the_title_description_and_status() {
    let (mut app, user) = signed_in_app().await;
    let task = create_task(&app.db, &user, "Before").await;

    let response = app
        .post(
            &format!("/tasks/{}/edit", task.id),
            &[
                ("title", " After "),
                ("description", "Line 1\nLine 2"),
                ("status", "DONE"),
            ],
        )
        .await;
    response.assert_redirect(303, &format!("/tasks/{}", task.id));

    let task = find_task(&app.db, task.id).await.unwrap();
    assert_eq!(task.title, "After");
    assert_eq!(task.description.as_deref(), Some("Line 1\nLine 2"));
    assert_eq!(task.status, TaskStatus::Done);
}

#[tokio::test]
async fn rerenders_the_edit_form_with_422_for_an_invalid_status() {
    let (mut app, user) = signed_in_app().await;
    let task = create_task(&app.db, &user, "Keep me").await;

    let response = app
        .post(
            &format!("/tasks/{}/edit", task.id),
            &[("title", "Changed"), ("status", "ARCHIVED")],
        )
        .await;
    assert_eq!(response.status, 422);
    assert!(response.body.contains("Status is not a valid status"));
    assert_eq!(find_task(&app.db, task.id).await.unwrap().title, "Keep me");
}

#[tokio::test]
async fn deletes_the_task_and_redirects_to_the_list() {
    let (mut app, user) = signed_in_app().await;
    let task = create_task(&app.db, &user, "Delete me").await;
    let path = format!("/tasks/{}/delete", task.id);

    app.post(&path, &[]).await.assert_redirect(303, "/");
    assert!(find_task(&app.db, task.id).await.is_none());

    // Already deleted: deleting or editing again is a 404.
    let response = app.post(&path, &[]).await;
    assert_eq!(response.status, 404);
    assert!(response.body.contains("Task not found."));
    let response = app
        .post(&format!("/tasks/{}/edit", task.id), &[("title", "x")])
        .await;
    assert_eq!(response.status, 404);
}
