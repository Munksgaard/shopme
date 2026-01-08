use axum::{
    routing::{delete, get, patch, post},
    Router,
};
use serde_json::json;
use std::sync::Arc;

// Import from the main crate
use shopme_backend::{db, handlers, models::*, ws::AppState};

async fn setup_test_app() -> (axum_test::TestServer, tempfile::TempDir) {
    let temp_dir = tempfile::tempdir().unwrap();
    let db_path = temp_dir.path().join("test.db");
    std::env::set_var("DATABASE_URL", format!("sqlite:{}", db_path.display()));

    let pool = db::init_db().await.unwrap();
    let state = Arc::new(AppState::new(pool));

    let app = Router::new()
        .route("/items", get(handlers::list_items))
        .route("/items", post(handlers::create_item))
        .route("/items/:id", patch(handlers::update_item))
        .route("/items/:id", delete(handlers::delete_item))
        .route("/items/checked", delete(handlers::delete_checked_items))
        .route("/categories", get(handlers::list_categories))
        .route("/categories", post(handlers::create_category))
        .route("/recurring", get(handlers::list_recurring))
        .route("/recurring", post(handlers::create_recurring))
        .route("/recurring/:id/add", post(handlers::add_recurring_to_list))
        .route("/recurring/:id", delete(handlers::delete_recurring))
        .with_state(state);

    let server = axum_test::TestServer::new(app).unwrap();
    (server, temp_dir)
}

// Category Tests

#[tokio::test]
async fn test_list_categories_returns_defaults() {
    let (server, _temp) = setup_test_app().await;

    let response = server.get("/categories").await;
    response.assert_status_ok();

    let categories: Vec<Category> = response.json();
    assert_eq!(categories.len(), 10);
    assert_eq!(categories[0].name, "Produce");
    assert_eq!(categories[1].name, "Dairy");
}

#[tokio::test]
async fn test_create_category() {
    let (server, _temp) = setup_test_app().await;

    let response = server
        .post("/categories")
        .json(&json!({ "name": "Test Category", "sort_order": 50 }))
        .await;

    response.assert_status_ok();
    let category: Category = response.json();
    assert_eq!(category.name, "Test Category");
    assert_eq!(category.sort_order, 50);
}

// Item Tests

#[tokio::test]
async fn test_list_items_empty() {
    let (server, _temp) = setup_test_app().await;

    let response = server.get("/items").await;
    response.assert_status_ok();

    let items: Vec<Item> = response.json();
    assert!(items.is_empty());
}

#[tokio::test]
async fn test_create_item() {
    let (server, _temp) = setup_test_app().await;

    let response = server
        .post("/items")
        .json(&json!({
            "name": "Milk",
            "category_id": 2,
            "quantity": "1 gallon"
        }))
        .await;

    response.assert_status_ok();
    let item: Item = response.json();
    assert_eq!(item.name, "Milk");
    assert_eq!(item.category_id, Some(2));
    assert_eq!(item.quantity, Some("1 gallon".to_string()));
    assert!(!item.checked);
}

#[tokio::test]
async fn test_create_item_without_category() {
    let (server, _temp) = setup_test_app().await;

    let response = server
        .post("/items")
        .json(&json!({ "name": "Random Item" }))
        .await;

    response.assert_status_ok();
    let item: Item = response.json();
    assert_eq!(item.name, "Random Item");
    assert_eq!(item.category_id, None);
}

#[tokio::test]
async fn test_update_item_check() {
    let (server, _temp) = setup_test_app().await;

    // Create item
    let create_response = server
        .post("/items")
        .json(&json!({ "name": "Eggs" }))
        .await;
    let item: Item = create_response.json();

    // Update to checked
    let response = server
        .patch(&format!("/items/{}", item.id))
        .json(&json!({ "checked": true }))
        .await;

    response.assert_status_ok();
    let updated: Item = response.json();
    assert!(updated.checked);
}

#[tokio::test]
async fn test_update_item_name() {
    let (server, _temp) = setup_test_app().await;

    // Create item
    let create_response = server
        .post("/items")
        .json(&json!({ "name": "Eggs" }))
        .await;
    let item: Item = create_response.json();

    // Update name
    let response = server
        .patch(&format!("/items/{}", item.id))
        .json(&json!({ "name": "Large Eggs" }))
        .await;

    response.assert_status_ok();
    let updated: Item = response.json();
    assert_eq!(updated.name, "Large Eggs");
}

#[tokio::test]
async fn test_update_item_no_fields_returns_error() {
    let (server, _temp) = setup_test_app().await;

    // Create item
    let create_response = server
        .post("/items")
        .json(&json!({ "name": "Eggs" }))
        .await;
    let item: Item = create_response.json();

    // Update with no fields
    let response = server
        .patch(&format!("/items/{}", item.id))
        .json(&json!({}))
        .await;

    response.assert_status_bad_request();
}

#[tokio::test]
async fn test_delete_item() {
    let (server, _temp) = setup_test_app().await;

    // Create item
    let create_response = server
        .post("/items")
        .json(&json!({ "name": "Butter" }))
        .await;
    let item: Item = create_response.json();

    // Delete
    let response = server.delete(&format!("/items/{}", item.id)).await;
    response.assert_status(axum::http::StatusCode::NO_CONTENT);

    // Verify deleted
    let list_response = server.get("/items").await;
    let items: Vec<Item> = list_response.json();
    assert!(items.is_empty());
}

#[tokio::test]
async fn test_delete_checked_items() {
    let (server, _temp) = setup_test_app().await;

    // Create items
    let r1 = server.post("/items").json(&json!({ "name": "Item 1" })).await;
    let item1: Item = r1.json();
    let _r2 = server.post("/items").json(&json!({ "name": "Item 2" })).await;

    // Check item 1
    server
        .patch(&format!("/items/{}", item1.id))
        .json(&json!({ "checked": true }))
        .await;

    // Delete checked
    let response = server.delete("/items/checked").await;
    response.assert_status(axum::http::StatusCode::NO_CONTENT);

    // Verify only unchecked items remain
    let list_response = server.get("/items").await;
    let items: Vec<Item> = list_response.json();
    assert_eq!(items.len(), 1);
    assert_eq!(items[0].name, "Item 2");
}

// Recurring Item Tests

#[tokio::test]
async fn test_list_recurring_empty() {
    let (server, _temp) = setup_test_app().await;

    let response = server.get("/recurring").await;
    response.assert_status_ok();

    let items: Vec<RecurringItem> = response.json();
    assert!(items.is_empty());
}

#[tokio::test]
async fn test_create_recurring() {
    let (server, _temp) = setup_test_app().await;

    let response = server
        .post("/recurring")
        .json(&json!({
            "name": "Weekly Milk",
            "category_id": 2,
            "default_quantity": "1 gallon"
        }))
        .await;

    response.assert_status_ok();
    let item: RecurringItem = response.json();
    assert_eq!(item.name, "Weekly Milk");
    assert_eq!(item.use_count, 0);
}

#[tokio::test]
async fn test_add_recurring_to_list() {
    let (server, _temp) = setup_test_app().await;

    // Create recurring item
    let create_response = server
        .post("/recurring")
        .json(&json!({
            "name": "Weekly Bread",
            "category_id": 4,
            "default_quantity": "1 loaf"
        }))
        .await;
    let recurring: RecurringItem = create_response.json();

    // Add to list
    let response = server
        .post(&format!("/recurring/{}/add", recurring.id))
        .await;

    response.assert_status_ok();
    let item: Item = response.json();
    assert_eq!(item.name, "Weekly Bread");
    assert_eq!(item.category_id, Some(4));
    assert_eq!(item.quantity, Some("1 loaf".to_string()));

    // Verify use count incremented
    let list_response = server.get("/recurring").await;
    let items: Vec<RecurringItem> = list_response.json();
    assert_eq!(items[0].use_count, 1);
}

#[tokio::test]
async fn test_delete_recurring() {
    let (server, _temp) = setup_test_app().await;

    // Create recurring item
    let create_response = server
        .post("/recurring")
        .json(&json!({ "name": "Test Recurring" }))
        .await;
    let item: RecurringItem = create_response.json();

    // Delete
    let response = server.delete(&format!("/recurring/{}", item.id)).await;
    response.assert_status(axum::http::StatusCode::NO_CONTENT);

    // Verify deleted
    let list_response = server.get("/recurring").await;
    let items: Vec<RecurringItem> = list_response.json();
    assert!(items.is_empty());
}
