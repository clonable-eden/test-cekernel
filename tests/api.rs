use laravel::testing::TestResponse;
use laravel::testing::prelude::*;
use serde::Deserialize;
use serde::de::DeserializeOwned;

#[derive(Debug, Deserialize)]
struct Todo {
    id: i64,
    title: String,
    content: String,
    completed: bool,
    created_at: String,
    updated_at: String,
}

fn body_json<T: DeserializeOwned>(response: &TestResponse) -> T {
    serde_json::from_str(&response.text()).unwrap()
}

fn body_error(response: &TestResponse) -> String {
    response.json()["error"].as_str().unwrap().to_string()
}

async fn post_json(app: &Application, uri: &str, body: &str) -> TestResponse {
    app.post(uri)
        .header("content-type", "application/json")
        .body(body.to_string())
        .await
}

async fn patch_json(app: &Application, uri: &str, body: &str) -> TestResponse {
    app.patch(uri)
        .header("content-type", "application/json")
        .body(body.to_string())
        .await
}

async fn create_todo(app: &Application, body: &str) -> Todo {
    let res = post_json(app, "/todos", body).await;
    res.assert_status(201);
    body_json(&res)
}

async fn list_todos(app: &Application) -> Vec<Todo> {
    let res = app.get("/todos").await;
    res.assert_ok();
    body_json(&res)
}

#[laravel::test]
async fn test_list_empty(app: Application) {
    assert!(list_todos(&app).await.is_empty());
}

#[laravel::test]
async fn test_create(app: Application) {
    let res = post_json(&app, "/todos", r#"{"title":"Buy milk"}"#).await;
    res.assert_status(201);
    let todo: Todo = body_json(&res);
    assert_eq!(todo.title, "Buy milk");
    assert!(!todo.completed);
    assert!(todo.id > 0);
}

#[laravel::test]
async fn test_create_and_list(app: Application) {
    create_todo(&app, r#"{"title":"Task 1"}"#).await;
    create_todo(&app, r#"{"title":"Task 2"}"#).await;

    let todos = list_todos(&app).await;
    assert_eq!(todos.len(), 2);
    assert_eq!(todos[0].title, "Task 1");
    assert_eq!(todos[1].title, "Task 2");
}

#[laravel::test]
async fn test_update_title(app: Application) {
    let created = create_todo(&app, r#"{"title":"Original"}"#).await;

    let res = patch_json(
        &app,
        &format!("/todos/{}", created.id),
        r#"{"title":"Updated"}"#,
    )
    .await;
    res.assert_ok();
    let updated: Todo = body_json(&res);
    assert_eq!(updated.title, "Updated");
    assert!(!updated.completed);
}

#[laravel::test]
async fn test_complete_todo(app: Application) {
    let created = create_todo(&app, r#"{"title":"Do stuff"}"#).await;

    let res = patch_json(
        &app,
        &format!("/todos/{}", created.id),
        r#"{"completed":true}"#,
    )
    .await;
    res.assert_ok();
    let updated: Todo = body_json(&res);
    assert!(updated.completed);
    assert_eq!(updated.title, "Do stuff");
}

#[laravel::test]
async fn test_delete(app: Application) {
    let created = create_todo(&app, r#"{"title":"Delete me"}"#).await;

    let res = app.delete(format!("/todos/{}", created.id)).await;
    res.assert_status(204);
    assert!(res.text().is_empty());

    assert!(list_todos(&app).await.is_empty());
}

#[laravel::test]
async fn test_update_nonexistent(app: Application) {
    patch_json(&app, "/todos/999", r#"{"title":"Nope"}"#)
        .await
        .assert_not_found();
}

#[laravel::test]
async fn test_delete_nonexistent(app: Application) {
    app.delete("/todos/999").await.assert_not_found();
}

#[laravel::test]
async fn test_timestamps_present_on_create(app: Application) {
    let todo = create_todo(&app, r#"{"title":"Timestamp test"}"#).await;
    assert!(
        !todo.created_at.is_empty(),
        "created_at should not be empty"
    );
    assert!(
        !todo.updated_at.is_empty(),
        "updated_at should not be empty"
    );
}

#[laravel::test]
async fn test_timestamps_keep_sqlite_datetime_format(app: Application) {
    let todo = create_todo(&app, r#"{"title":"Timestamp format"}"#).await;

    for timestamp in [&todo.created_at, &todo.updated_at] {
        let shape: String = timestamp
            .chars()
            .map(|c| if c.is_ascii_digit() { '9' } else { c })
            .collect();
        assert_eq!(
            shape, "9999-99-99 99:99:99",
            "timestamp should look like `YYYY-MM-DD HH:MM:SS`, got {timestamp}"
        );
    }
}

#[laravel::test]
async fn test_updated_at_changes_on_update(app: Application) {
    use tokio::time::{Duration, sleep};

    let created = create_todo(&app, r#"{"title":"Watch timestamps"}"#).await;

    sleep(Duration::from_secs(1)).await;

    let res = patch_json(
        &app,
        &format!("/todos/{}", created.id),
        r#"{"title":"Updated title"}"#,
    )
    .await;
    res.assert_ok();
    let updated: Todo = body_json(&res);

    assert_eq!(
        updated.created_at, created.created_at,
        "created_at should not change"
    );
    assert!(
        updated.updated_at > created.updated_at,
        "updated_at should be later than the original"
    );
}

#[laravel::test]
async fn test_create_with_content(app: Application) {
    let todo = create_todo(
        &app,
        r#"{"title":"With content","content":"Detailed description"}"#,
    )
    .await;
    assert_eq!(todo.title, "With content");
    assert_eq!(todo.content, "Detailed description");
}

#[laravel::test]
async fn test_create_without_content_defaults_to_empty(app: Application) {
    let todo = create_todo(&app, r#"{"title":"No content"}"#).await;
    assert_eq!(todo.title, "No content");
    assert_eq!(todo.content, "");
}

#[laravel::test]
async fn test_update_content(app: Application) {
    let created = create_todo(
        &app,
        r#"{"title":"Update me","content":"Original content"}"#,
    )
    .await;
    assert_eq!(created.content, "Original content");

    let res = patch_json(
        &app,
        &format!("/todos/{}", created.id),
        r#"{"content":"Updated content"}"#,
    )
    .await;
    res.assert_ok();
    let updated: Todo = body_json(&res);
    assert_eq!(updated.content, "Updated content");
    assert_eq!(updated.title, "Update me");
}

// ---- Health Check Tests ----

#[laravel::test]
async fn test_health_returns_ok(app: Application) {
    let res = app.get("/health").await;
    res.assert_ok();
    assert_eq!(res.json(), json!({ "status": "ok" }));
}

#[laravel::test(app = app::testing::with_unreachable_database)]
async fn test_health_returns_503_when_db_is_down(app: Application) {
    let res = app.get("/health").await;
    res.assert_status(503);
    let body = res.json();
    assert_eq!(body["status"], "unhealthy");
    assert!(
        !body["error"].as_str().unwrap().is_empty(),
        "Error detail should not be empty"
    );
}

// ---- HTML Frontend Tests ----

#[laravel::test]
async fn test_index_returns_html(app: Application) {
    let res = app.get("/").await;
    res.assert_ok();
    let content_type = res.header("content-type").unwrap().to_string();
    let body = res.text();
    assert!(
        content_type.contains("text/html"),
        "Expected text/html, got {content_type}"
    );
    assert!(body.contains("<html"), "Body should contain <html");
    assert!(
        body.contains("unpkg.com/htmx.org"),
        "Body should reference htmx via CDN"
    );
    assert!(
        body.contains("unpkg.com/mvp.css"),
        "Body should reference mvp.css via CDN"
    );
}

#[laravel::test]
async fn test_index_shows_existing_todos(app: Application) {
    create_todo(&app, r#"{"title":"Visible todo"}"#).await;

    let res = app.get("/").await;
    res.assert_ok();
    assert!(
        res.text().contains("Visible todo"),
        "Index page should show existing todos"
    );
}

#[laravel::test]
async fn test_index_escapes_todo_titles(app: Application) {
    create_todo(&app, r#"{"title":"<script>alert(1)</script>"}"#).await;

    let body = app.get("/").await.text();
    assert!(
        body.contains("&lt;script&gt;"),
        "Todo titles should be HTML-escaped"
    );
    assert!(
        !body.contains("<script>alert(1)</script>"),
        "Todo titles should not be rendered as markup"
    );
}

#[laravel::test]
async fn test_create_todo_html(app: Application) {
    let res = app
        .post("/")
        .header("content-type", "application/x-www-form-urlencoded")
        .body("title=New+html+todo")
        .await;
    res.assert_ok();
    let body = res.text();
    assert!(
        body.contains("New html todo"),
        "Response should contain the created todo"
    );
    assert!(
        !body.contains("<html"),
        "Response should be the list fragment, not the whole page"
    );
}

#[laravel::test]
async fn test_toggle_todo_html(app: Application) {
    let todo = create_todo(&app, r#"{"title":"Toggle me"}"#).await;
    assert!(!todo.completed);

    let res = app.post(format!("/todos/{}/toggle", todo.id)).await;
    res.assert_ok();
    let body = res.text();
    assert!(
        body.contains("Toggle me"),
        "Response should contain the todo title"
    );
    assert!(
        body.contains("checked"),
        "Toggled todo should be marked as checked"
    );
}

#[laravel::test]
async fn test_concurrent_toggles_are_not_lost(app: Application) {
    let todo = create_todo(&app, r#"{"title":"Toggle me twice"}"#).await;
    let uri = format!("/todos/{}/toggle", todo.id);

    let (first, second) = tokio::join!(app.post(uri.clone()), app.post(uri));
    first.assert_ok();
    second.assert_ok();

    let todos = list_todos(&app).await;
    assert!(
        !todos[0].completed,
        "Two toggles should bring the todo back to not completed"
    );
}

#[laravel::test]
async fn test_toggle_nonexistent_todo_html(app: Application) {
    let res = app.post("/todos/999/toggle").await;
    res.assert_not_found();
    assert_eq!(body_error(&res), "not found");
}

#[laravel::test]
async fn test_delete_todo_html(app: Application) {
    let todo = create_todo(&app, r#"{"title":"Delete me html"}"#).await;

    let res = app.post(format!("/todos/{}/delete", todo.id)).await;
    res.assert_ok();
    assert!(res.text().is_empty(), "Response body should be empty");

    assert!(
        list_todos(&app).await.is_empty(),
        "Todo should be deleted after HTML delete endpoint"
    );
}

#[laravel::test]
async fn test_delete_nonexistent_todo_html(app: Application) {
    let res = app.post("/todos/999/delete").await;
    res.assert_not_found();
    assert_eq!(body_error(&res), "not found");
}

// ---- Structured Error Response Tests ----

#[laravel::test]
async fn test_create_invalid_json_returns_400_json(app: Application) {
    let res = post_json(&app, "/todos", r#"{"not_a_field": 123}"#).await;
    res.assert_bad_request();
    assert!(
        !body_error(&res).is_empty(),
        "Error message should not be empty"
    );
}

#[laravel::test]
async fn test_create_malformed_json_returns_400_json(app: Application) {
    let res = post_json(&app, "/todos", r#"{invalid"#).await;
    res.assert_bad_request();
    assert!(
        !body_error(&res).is_empty(),
        "Error message should not be empty"
    );
}

#[laravel::test]
async fn test_update_nonexistent_returns_404_json(app: Application) {
    let res = patch_json(&app, "/todos/999", r#"{"title":"Nope"}"#).await;
    res.assert_not_found();
    assert_eq!(body_error(&res), "not found");
}

#[laravel::test]
async fn test_delete_nonexistent_returns_404_json(app: Application) {
    let res = app.delete("/todos/999").await;
    res.assert_not_found();
    assert_eq!(body_error(&res), "not found");
}

#[laravel::test(app = app::testing::with_unreachable_database)]
async fn test_db_error_returns_500_json(app: Application) {
    let res = app.get("/todos").await;
    res.assert_status(500);
    assert_eq!(body_error(&res), "internal server error");
}

#[laravel::test]
async fn test_update_invalid_json_returns_400_json(app: Application) {
    let todo = create_todo(&app, r#"{"title":"Test"}"#).await;

    let res = patch_json(&app, &format!("/todos/{}", todo.id), r#"{bad json"#).await;
    res.assert_bad_request();
    assert!(
        !body_error(&res).is_empty(),
        "Error message should not be empty"
    );
}

// ---- Content-Type Tests ----

#[laravel::test]
async fn test_create_without_content_type_returns_400_json(app: Application) {
    let res = app
        .post("/todos")
        .body(r#"{"title":"No header"}"#.to_string())
        .await;
    res.assert_bad_request();
    assert!(
        !body_error(&res).is_empty(),
        "Error message should not be empty"
    );
    assert!(list_todos(&app).await.is_empty());
}

#[laravel::test]
async fn test_create_with_non_json_content_type_returns_400_json(app: Application) {
    let res = app
        .post("/todos")
        .header("content-type", "text/plain")
        .body(r#"{"title":"Plain text"}"#.to_string())
        .await;
    res.assert_bad_request();
    assert!(
        !body_error(&res).is_empty(),
        "Error message should not be empty"
    );
    assert!(list_todos(&app).await.is_empty());
}

#[laravel::test]
async fn test_create_with_content_type_parameter_is_accepted(app: Application) {
    let res = app
        .post("/todos")
        .header("content-type", "application/json; charset=utf-8")
        .body(r#"{"title":"With charset"}"#.to_string())
        .await;
    res.assert_status(201);
    let todo: Todo = body_json(&res);
    assert_eq!(todo.title, "With charset");
}

#[laravel::test]
async fn test_update_without_content_type_returns_400_json(app: Application) {
    let todo = create_todo(&app, r#"{"title":"Original"}"#).await;

    let res = app
        .patch(&format!("/todos/{}", todo.id))
        .body(r#"{"title":"Changed"}"#.to_string())
        .await;
    res.assert_bad_request();
    assert!(
        !body_error(&res).is_empty(),
        "Error message should not be empty"
    );
    assert_eq!(list_todos(&app).await[0].title, "Original");
}

#[laravel::test]
async fn test_update_with_non_json_content_type_returns_400_json(app: Application) {
    let todo = create_todo(&app, r#"{"title":"Original"}"#).await;

    let res = app
        .patch(&format!("/todos/{}", todo.id))
        .header("content-type", "text/plain")
        .body(r#"{"title":"Changed"}"#.to_string())
        .await;
    res.assert_bad_request();
    assert!(
        !body_error(&res).is_empty(),
        "Error message should not be empty"
    );
    assert_eq!(list_todos(&app).await[0].title, "Original");
}

#[laravel::test]
async fn test_update_with_content_type_parameter_is_accepted(app: Application) {
    let todo = create_todo(&app, r#"{"title":"Original"}"#).await;

    let res = app
        .patch(&format!("/todos/{}", todo.id))
        .header("content-type", "application/json; charset=utf-8")
        .body(r#"{"title":"Changed"}"#.to_string())
        .await;
    res.assert_ok();
    let updated: Todo = body_json(&res);
    assert_eq!(updated.title, "Changed");
}
