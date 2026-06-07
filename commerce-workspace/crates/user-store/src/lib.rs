use anyhow::Context;
use db_config::required_database_url;
use sqlx::migrate::Migrator;
use sqlx::postgres::PgPoolOptions;
use sqlx::{PgPool, Row};
use std::path::PathBuf;

pub const DATABASE_URL_ENV: &str = "COMMERCE_USERS_DATABASE_URL";
pub const MIGRATIONS_TABLE: &str = "_sqlx_user_store_migrations";

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct User {
    pub id: i64,
    pub email: String,
    pub display_name: String,
    pub enabled: bool,
}

#[derive(Debug, Clone, Copy)]
pub struct NewUser<'a> {
    pub email: &'a str,
    pub display_name: &'a str,
}

#[derive(Debug, Clone, Copy)]
pub enum UserSort {
    CreatedDesc,
    EmailAsc,
}

pub async fn connect_from_env() -> anyhow::Result<PgPool> {
    let endpoint = required_database_url(DATABASE_URL_ENV)
        .with_context(|| format!("missing environment variable {DATABASE_URL_ENV}"))?;

    PgPoolOptions::new()
        .max_connections(5)
        .connect(&endpoint.url)
        .await
        .with_context(|| format!("connect using {}", endpoint.env_var))
}

pub async fn migrate(pool: &PgPool) -> anyhow::Result<()> {
    let mut migrator = Migrator::new(migrations_dir()).await?;
    migrator.dangerous_set_table_name(MIGRATIONS_TABLE);
    migrator.run(pool).await?;
    Ok(())
}

fn migrations_dir() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("migrations")
}

pub async fn create_user(pool: &PgPool, new_user: NewUser<'_>) -> anyhow::Result<i64> {
    let row = sqlx::query(
        r#"
        insert into users (email, display_name)
        values ($1, $2)
        on conflict (email) do update
            set display_name = excluded.display_name
        returning id
        "#,
    )
    .bind(new_user.email)
    .bind(new_user.display_name)
    .fetch_one(pool)
    .await?;

    Ok(row.try_get("id")?)
}

pub async fn find_user_by_email(pool: &PgPool, email: &str) -> anyhow::Result<Option<User>> {
    let row = sqlx::query(
        r#"
        select id, email, display_name, enabled
        from users
        where email = $1
        "#,
    )
    .bind(email)
    .fetch_optional(pool)
    .await?;

    row.map(user_from_row).transpose()
}

pub async fn list_users(pool: &PgPool, sort: UserSort, limit: i64) -> anyhow::Result<Vec<User>> {
    let order_by = match sort {
        UserSort::CreatedDesc => "created_at desc, id desc",
        UserSort::EmailAsc => "email asc, id asc",
    };

    let sql = format!(
        r#"
        select id, email, display_name, enabled
        from users
        order by {order_by}
        limit $1
        "#
    );

    let rows = sqlx::query(sqlx::AssertSqlSafe(sql))
        .bind(limit)
        .fetch_all(pool)
        .await?;

    rows.into_iter().map(user_from_row).collect()
}

fn user_from_row(row: sqlx::postgres::PgRow) -> anyhow::Result<User> {
    Ok(User {
        id: row.try_get("id")?,
        email: row.try_get("email")?,
        display_name: row.try_get("display_name")?,
        enabled: row.try_get("enabled")?,
    })
}
