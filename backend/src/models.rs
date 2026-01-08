use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize, sqlx::FromRow)]
pub struct Category {
    pub id: i64,
    pub name: String,
    pub sort_order: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize, sqlx::FromRow)]
pub struct Item {
    pub id: i64,
    pub name: String,
    pub category_id: Option<i64>,
    pub quantity: Option<String>,
    pub checked: bool,
    pub created_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, sqlx::FromRow)]
pub struct RecurringItem {
    pub id: i64,
    pub name: String,
    pub category_id: Option<i64>,
    pub default_quantity: Option<String>,
    pub use_count: i64,
}

// Request/Response DTOs

#[derive(Debug, Deserialize)]
pub struct CreateItem {
    pub name: String,
    pub category_id: Option<i64>,
    pub quantity: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct UpdateItem {
    pub name: Option<String>,
    pub category_id: Option<i64>,
    pub quantity: Option<String>,
    pub checked: Option<bool>,
}

#[derive(Debug, Deserialize)]
pub struct CreateCategory {
    pub name: String,
    pub sort_order: Option<i64>,
}

#[derive(Debug, Deserialize)]
pub struct CreateRecurring {
    pub name: String,
    pub category_id: Option<i64>,
    pub default_quantity: Option<String>,
}

// WebSocket message types

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum WsMessage {
    ItemAdded { item: Item },
    ItemUpdated { item: Item },
    ItemDeleted { id: i64 },
    ItemsCleared { ids: Vec<i64> },
    FullSync { items: Vec<Item>, categories: Vec<Category> },
}
