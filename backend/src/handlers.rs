use axum::{
    extract::{Path, State},
    http::StatusCode,
    Json,
};
use std::sync::Arc;

use crate::models::*;
use crate::ws::AppState;

type Result<T> = std::result::Result<T, (StatusCode, String)>;

fn internal_error<E: std::fmt::Display>(err: E) -> (StatusCode, String) {
    (StatusCode::INTERNAL_SERVER_ERROR, err.to_string())
}

// Items

pub async fn list_items(State(state): State<Arc<AppState>>) -> Result<Json<Vec<Item>>> {
    let items = sqlx::query_as::<_, Item>(
        r#"
        SELECT id, name, category_id, quantity, checked != 0 as checked, created_at
        FROM items
        ORDER BY checked,
                 COALESCE((SELECT sort_order FROM categories WHERE id = category_id), 999),
                 created_at
        "#,
    )
    .fetch_all(&state.pool)
    .await
    .map_err(internal_error)?;

    Ok(Json(items))
}

pub async fn create_item(
    State(state): State<Arc<AppState>>,
    Json(input): Json<CreateItem>,
) -> Result<Json<Item>> {
    let result = sqlx::query(
        "INSERT INTO items (name, category_id, quantity) VALUES (?, ?, ?)",
    )
    .bind(&input.name)
    .bind(input.category_id)
    .bind(&input.quantity)
    .execute(&state.pool)
    .await
    .map_err(internal_error)?;

    let item = sqlx::query_as::<_, Item>(
        "SELECT id, name, category_id, quantity, checked != 0 as checked, created_at FROM items WHERE id = ?",
    )
    .bind(result.last_insert_rowid())
    .fetch_one(&state.pool)
    .await
    .map_err(internal_error)?;

    // Broadcast to all connected clients
    state.broadcast(WsMessage::ItemAdded { item: item.clone() }).await;

    Ok(Json(item))
}

pub async fn update_item(
    State(state): State<Arc<AppState>>,
    Path(id): Path<i64>,
    Json(input): Json<UpdateItem>,
) -> Result<Json<Item>> {
    // Build dynamic update query
    let mut updates = Vec::new();
    let mut has_updates = false;

    if input.name.is_some() {
        updates.push("name = ?");
        has_updates = true;
    }
    if input.category_id.is_some() {
        updates.push("category_id = ?");
        has_updates = true;
    }
    if input.quantity.is_some() {
        updates.push("quantity = ?");
        has_updates = true;
    }
    if input.checked.is_some() {
        updates.push("checked = ?");
        has_updates = true;
    }

    if !has_updates {
        return Err((StatusCode::BAD_REQUEST, "No fields to update".to_string()));
    }

    let query = format!("UPDATE items SET {} WHERE id = ?", updates.join(", "));
    let mut q = sqlx::query(&query);

    if let Some(ref name) = input.name {
        q = q.bind(name);
    }
    if let Some(category_id) = input.category_id {
        q = q.bind(category_id);
    }
    if let Some(ref quantity) = input.quantity {
        q = q.bind(quantity);
    }
    if let Some(checked) = input.checked {
        q = q.bind(checked);
    }
    q = q.bind(id);

    q.execute(&state.pool).await.map_err(internal_error)?;

    let item = sqlx::query_as::<_, Item>(
        "SELECT id, name, category_id, quantity, checked != 0 as checked, created_at FROM items WHERE id = ?",
    )
    .bind(id)
    .fetch_one(&state.pool)
    .await
    .map_err(internal_error)?;

    state.broadcast(WsMessage::ItemUpdated { item: item.clone() }).await;

    Ok(Json(item))
}

pub async fn delete_item(
    State(state): State<Arc<AppState>>,
    Path(id): Path<i64>,
) -> Result<StatusCode> {
    sqlx::query("DELETE FROM items WHERE id = ?")
        .bind(id)
        .execute(&state.pool)
        .await
        .map_err(internal_error)?;

    state.broadcast(WsMessage::ItemDeleted { id }).await;

    Ok(StatusCode::NO_CONTENT)
}

pub async fn delete_checked_items(State(state): State<Arc<AppState>>) -> Result<StatusCode> {
    // Get IDs of checked items before deleting
    let checked: Vec<(i64,)> = sqlx::query_as("SELECT id FROM items WHERE checked = 1")
        .fetch_all(&state.pool)
        .await
        .map_err(internal_error)?;

    let ids: Vec<i64> = checked.into_iter().map(|(id,)| id).collect();

    sqlx::query("DELETE FROM items WHERE checked = 1")
        .execute(&state.pool)
        .await
        .map_err(internal_error)?;

    if !ids.is_empty() {
        state.broadcast(WsMessage::ItemsCleared { ids }).await;
    }

    Ok(StatusCode::NO_CONTENT)
}

// Categories

pub async fn list_categories(State(state): State<Arc<AppState>>) -> Result<Json<Vec<Category>>> {
    let categories = sqlx::query_as::<_, Category>(
        "SELECT id, name, sort_order FROM categories ORDER BY sort_order",
    )
    .fetch_all(&state.pool)
    .await
    .map_err(internal_error)?;

    Ok(Json(categories))
}

pub async fn create_category(
    State(state): State<Arc<AppState>>,
    Json(input): Json<CreateCategory>,
) -> Result<Json<Category>> {
    let sort_order = input.sort_order.unwrap_or(100);

    let result = sqlx::query("INSERT INTO categories (name, sort_order) VALUES (?, ?)")
        .bind(&input.name)
        .bind(sort_order)
        .execute(&state.pool)
        .await
        .map_err(internal_error)?;

    let category = sqlx::query_as::<_, Category>(
        "SELECT id, name, sort_order FROM categories WHERE id = ?",
    )
    .bind(result.last_insert_rowid())
    .fetch_one(&state.pool)
    .await
    .map_err(internal_error)?;

    Ok(Json(category))
}

// Recurring Items

pub async fn list_recurring(
    State(state): State<Arc<AppState>>,
) -> Result<Json<Vec<RecurringItem>>> {
    let items = sqlx::query_as::<_, RecurringItem>(
        "SELECT id, name, category_id, default_quantity, use_count FROM recurring_items ORDER BY use_count DESC, name",
    )
    .fetch_all(&state.pool)
    .await
    .map_err(internal_error)?;

    Ok(Json(items))
}

pub async fn create_recurring(
    State(state): State<Arc<AppState>>,
    Json(input): Json<CreateRecurring>,
) -> Result<Json<RecurringItem>> {
    let result = sqlx::query(
        "INSERT INTO recurring_items (name, category_id, default_quantity) VALUES (?, ?, ?)",
    )
    .bind(&input.name)
    .bind(input.category_id)
    .bind(&input.default_quantity)
    .execute(&state.pool)
    .await
    .map_err(internal_error)?;

    let item = sqlx::query_as::<_, RecurringItem>(
        "SELECT id, name, category_id, default_quantity, use_count FROM recurring_items WHERE id = ?",
    )
    .bind(result.last_insert_rowid())
    .fetch_one(&state.pool)
    .await
    .map_err(internal_error)?;

    Ok(Json(item))
}

pub async fn add_recurring_to_list(
    State(state): State<Arc<AppState>>,
    Path(id): Path<i64>,
) -> Result<Json<Item>> {
    // Get the recurring item
    let recurring = sqlx::query_as::<_, RecurringItem>(
        "SELECT id, name, category_id, default_quantity, use_count FROM recurring_items WHERE id = ?",
    )
    .bind(id)
    .fetch_one(&state.pool)
    .await
    .map_err(internal_error)?;

    // Increment use count
    sqlx::query("UPDATE recurring_items SET use_count = use_count + 1 WHERE id = ?")
        .bind(id)
        .execute(&state.pool)
        .await
        .map_err(internal_error)?;

    // Create new item from recurring
    let result = sqlx::query(
        "INSERT INTO items (name, category_id, quantity) VALUES (?, ?, ?)",
    )
    .bind(&recurring.name)
    .bind(recurring.category_id)
    .bind(&recurring.default_quantity)
    .execute(&state.pool)
    .await
    .map_err(internal_error)?;

    let item = sqlx::query_as::<_, Item>(
        "SELECT id, name, category_id, quantity, checked != 0 as checked, created_at FROM items WHERE id = ?",
    )
    .bind(result.last_insert_rowid())
    .fetch_one(&state.pool)
    .await
    .map_err(internal_error)?;

    state.broadcast(WsMessage::ItemAdded { item: item.clone() }).await;

    Ok(Json(item))
}

pub async fn delete_recurring(
    State(state): State<Arc<AppState>>,
    Path(id): Path<i64>,
) -> Result<StatusCode> {
    sqlx::query("DELETE FROM recurring_items WHERE id = ?")
        .bind(id)
        .execute(&state.pool)
        .await
        .map_err(internal_error)?;

    Ok(StatusCode::NO_CONTENT)
}
