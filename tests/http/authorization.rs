use sandbox_topcoat::models::Role;

use crate::support::{TestApp, create_task, create_user, find_task};

#[tokio::test]
async fn lists_only_the_users_own_tasks() {
    let mut app = TestApp::new().await;
    let user = create_user(&app.db, Role::User).await;
    let other = create_user(&app.db, Role::User).await;
    create_task(&app.db, &user, "Mine").await;
    create_task(&app.db, &other, "Someone else's").await;
    app.sign_in(&user).await;

    let response = app.get("/").await;
    assert!(response.body.contains("Mine"));
    assert!(!response.body.contains("Someone else"));
}

#[tokio::test]
async fn treats_another_users_task_like_a_missing_one() {
    let mut app = TestApp::new().await;
    let user = create_user(&app.db, Role::User).await;
    let other = create_user(&app.db, Role::User).await;
    let task = create_task(&app.db, &other, "Private").await;
    app.sign_in(&user).await;

    for response in [
        app.get(&format!("/tasks/{}", task.id)).await,
        app.get(&format!("/tasks/{}/edit", task.id)).await,
        app.post(&format!("/tasks/{}/edit", task.id), &[("title", "Hacked")])
            .await,
        app.post(&format!("/tasks/{}/delete", task.id), &[]).await,
    ] {
        assert_eq!(response.status, 404);
        assert!(response.body.contains("Task not found."));
        assert!(!response.body.contains("Private"));
    }
    assert_eq!(find_task(&app.db, task.id).await.unwrap().title, "Private");
}

#[tokio::test]
async fn admins_see_update_and_delete_every_task() {
    let mut app = TestApp::new().await;
    let admin = create_user(&app.db, Role::Admin).await;
    let other = create_user(&app.db, Role::User).await;
    let task = create_task(&app.db, &other, "Other user's task").await;
    app.sign_in(&admin).await;

    let response = app.get("/").await;
    assert!(
        response.body.contains("Other user&#39;s task")
            || response.body.contains("Other user's task")
    );
    assert!(response.body.contains("(admin)"));

    app.post(
        &format!("/tasks/{}/edit", task.id),
        &[("title", "Edited by admin")],
    )
    .await
    .assert_redirect(303, &format!("/tasks/{}", task.id));
    let edited = find_task(&app.db, task.id).await.unwrap();
    assert_eq!(edited.title, "Edited by admin");
    assert_eq!(edited.owner_id, other.id);

    app.post(&format!("/tasks/{}/delete", task.id), &[])
        .await
        .assert_redirect(303, "/");
    assert!(find_task(&app.db, task.id).await.is_none());
}

#[tokio::test]
async fn applies_a_role_change_on_the_next_request() {
    let mut app = TestApp::new().await;
    let mut user = create_user(&app.db, Role::User).await;
    let other = create_user(&app.db, Role::User).await;
    let task = create_task(&app.db, &other, "Visible to admins").await;
    app.sign_in(&user).await;
    assert_eq!(app.get(&format!("/tasks/{}", task.id)).await.status, 404);

    user.update()
        .role(Role::Admin)
        .exec(&mut app.db.clone())
        .await
        .unwrap();
    assert_eq!(app.get(&format!("/tasks/{}", task.id)).await.status, 200);
}
