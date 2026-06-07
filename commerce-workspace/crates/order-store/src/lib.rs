use anyhow::Context;
use db_config::required_database_url;
use sqlx::migrate::Migrator;
use sqlx::mysql::MySqlPoolOptions;
use sqlx::{MySqlPool, Row};
use std::path::PathBuf;

pub const DATABASE_URL_ENV: &str = "COMMERCE_ORDERS_DATABASE_URL";
pub const MIGRATIONS_TABLE: &str = "_sqlx_order_store_migrations";

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Order {
    pub id: i64,
    pub external_id: String,
    pub user_id: i64,
    pub amount_cents: i64,
    pub status: String,
}

#[derive(Debug, Clone, Copy)]
pub struct NewOrder<'a> {
    pub external_id: &'a str,
    pub user_id: i64,
    pub amount_cents: i64,
}

#[derive(Debug, Clone, Copy)]
pub enum OrderSort {
    CreatedDesc,
    AmountDesc,
}

pub async fn connect_from_env() -> anyhow::Result<MySqlPool> {
    let endpoint = required_database_url(DATABASE_URL_ENV)
        .with_context(|| format!("missing environment variable {DATABASE_URL_ENV}"))?;

    MySqlPoolOptions::new()
        .max_connections(5)
        .connect(&endpoint.url)
        .await
        .with_context(|| format!("connect using {}", endpoint.env_var))
}

pub async fn migrate(pool: &MySqlPool) -> anyhow::Result<()> {
    let mut migrator = Migrator::new(migrations_dir()).await?;
    migrator.dangerous_set_table_name(MIGRATIONS_TABLE);
    migrator.run(pool).await?;
    Ok(())
}

fn migrations_dir() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("migrations")
}

pub async fn create_order(pool: &MySqlPool, new_order: NewOrder<'_>) -> anyhow::Result<i64> {
    let result = sqlx::query(
        r#"
        insert into orders (external_id, user_id, amount_cents)
        values (?, ?, ?)
        on duplicate key update
            amount_cents = values(amount_cents)
        "#,
    )
    .bind(new_order.external_id)
    .bind(new_order.user_id)
    .bind(new_order.amount_cents)
    .execute(pool)
    .await?;

    Ok(result.last_insert_id() as i64)
}

pub async fn list_orders(
    pool: &MySqlPool,
    sort: OrderSort,
    limit: i64,
) -> anyhow::Result<Vec<Order>> {
    let order_by = match sort {
        OrderSort::CreatedDesc => "created_at desc, id desc",
        OrderSort::AmountDesc => "amount_cents desc, id desc",
    };

    let sql = format!(
        r#"
        select id, external_id, user_id, amount_cents, status
        from orders
        order by {order_by}
        limit ?
        "#
    );

    let rows = sqlx::query(sqlx::AssertSqlSafe(sql))
        .bind(limit)
        .fetch_all(pool)
        .await?;

    rows.into_iter().map(order_from_row).collect()
}

fn order_from_row(row: sqlx::mysql::MySqlRow) -> anyhow::Result<Order> {
    Ok(Order {
        id: row.try_get("id")?,
        external_id: row.try_get("external_id")?,
        user_id: row.try_get("user_id")?,
        amount_cents: row.try_get("amount_cents")?,
        status: row.try_get("status")?,
    })
}
