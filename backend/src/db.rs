use sqlx::{sqlite::SqlitePoolOptions, SqlitePool};

pub async fn init_db() -> Result<SqlitePool, sqlx::Error> {
    let database_url = std::env::var("DATABASE_URL").unwrap_or_else(|_| "sqlite:shopme.db".into());

    // Create database file if it doesn't exist
    if database_url.starts_with("sqlite:") {
        let path = database_url.trim_start_matches("sqlite:");
        if !std::path::Path::new(path).exists() {
            std::fs::File::create(path)?;
        }
    }

    let pool = SqlitePoolOptions::new()
        .max_connections(5)
        .connect(&database_url)
        .await?;

    // Run migrations
    run_migrations(&pool).await?;

    Ok(pool)
}

async fn run_migrations(pool: &SqlitePool) -> Result<(), sqlx::Error> {
    tracing::info!("Running database migrations...");

    // Create categories table
    sqlx::query(
        r#"
        CREATE TABLE IF NOT EXISTS categories (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            name TEXT NOT NULL UNIQUE,
            sort_order INTEGER DEFAULT 0
        )
        "#,
    )
    .execute(pool)
    .await?;

    // Create items table
    sqlx::query(
        r#"
        CREATE TABLE IF NOT EXISTS items (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            name TEXT NOT NULL,
            category_id INTEGER REFERENCES categories(id),
            quantity TEXT,
            checked INTEGER DEFAULT 0,
            created_at TEXT DEFAULT CURRENT_TIMESTAMP
        )
        "#,
    )
    .execute(pool)
    .await?;

    // Create recurring items table
    sqlx::query(
        r#"
        CREATE TABLE IF NOT EXISTS recurring_items (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            name TEXT NOT NULL,
            category_id INTEGER REFERENCES categories(id),
            default_quantity TEXT,
            use_count INTEGER DEFAULT 0
        )
        "#,
    )
    .execute(pool)
    .await?;

    // Insert default categories if none exist
    let count: (i64,) = sqlx::query_as("SELECT COUNT(*) FROM categories")
        .fetch_one(pool)
        .await?;

    if count.0 == 0 {
        tracing::info!("Inserting default categories...");
        let default_categories = [
            ("Produce", 1),
            ("Dairy", 2),
            ("Meat & Seafood", 3),
            ("Bakery", 4),
            ("Frozen", 5),
            ("Pantry", 6),
            ("Beverages", 7),
            ("Snacks", 8),
            ("Household", 9),
            ("Other", 10),
        ];

        for (name, order) in default_categories {
            sqlx::query("INSERT INTO categories (name, sort_order) VALUES (?, ?)")
                .bind(name)
                .bind(order)
                .execute(pool)
                .await?;
        }
    }

    tracing::info!("Migrations complete");
    Ok(())
}
