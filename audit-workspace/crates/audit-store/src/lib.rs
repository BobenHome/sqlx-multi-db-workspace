use anyhow::Context;
use db_config::required_database_url;
use sqlx::migrate::Migrator;
use sqlx::sqlite::SqlitePoolOptions;
use sqlx::{Row, SqlitePool};
use std::path::PathBuf;

pub const DATABASE_URL_ENV: &str = "AUDIT_DATABASE_URL";
pub const MIGRATIONS_TABLE: &str = "_sqlx_audit_store_migrations";

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AuditEvent {
    pub id: i64,
    pub actor: String,
    pub action: String,
    pub payload: String,
    pub created_at: String,
}

#[derive(Debug, Clone, Copy)]
pub struct AuditEventInput<'a> {
    pub actor: &'a str,
    pub action: &'a str,
    pub payload: &'a str,
}

#[derive(Debug, Clone, Copy)]
pub enum AuditSort {
    CreatedDesc,
    ActorAsc,
}

pub async fn connect_from_env() -> anyhow::Result<SqlitePool> {
    let endpoint = required_database_url(DATABASE_URL_ENV)
        .with_context(|| format!("missing environment variable {DATABASE_URL_ENV}"))?;

    SqlitePoolOptions::new()
        .max_connections(5)
        .connect(&endpoint.url)
        .await
        .with_context(|| format!("connect using {}", endpoint.env_var))
}

pub async fn migrate(pool: &SqlitePool) -> anyhow::Result<()> {
    let mut migrator = Migrator::new(migrations_dir()).await?;
    migrator.dangerous_set_table_name(MIGRATIONS_TABLE);
    migrator.run(pool).await?;
    Ok(())
}

fn migrations_dir() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("migrations")
}

pub async fn record_event(pool: &SqlitePool, event: AuditEventInput<'_>) -> anyhow::Result<i64> {
    let result = sqlx::query(
        r#"
        insert into audit_events (actor, action, payload)
        values (?, ?, ?)
        "#,
    )
    .bind(event.actor)
    .bind(event.action)
    .bind(event.payload)
    .execute(pool)
    .await?;

    Ok(result.last_insert_rowid())
}

pub async fn list_events(
    pool: &SqlitePool,
    sort: AuditSort,
    limit: i64,
) -> anyhow::Result<Vec<AuditEvent>> {
    let order_by = match sort {
        AuditSort::CreatedDesc => "created_at desc, id desc",
        AuditSort::ActorAsc => "actor asc, created_at desc",
    };

    let sql = format!(
        r#"
        select id, actor, action, payload, created_at
        from audit_events
        order by {order_by}
        limit ?
        "#
    );

    let rows = sqlx::query(sqlx::AssertSqlSafe(sql))
        .bind(limit)
        .fetch_all(pool)
        .await?;

    rows.into_iter().map(audit_event_from_row).collect()
}

fn audit_event_from_row(row: sqlx::sqlite::SqliteRow) -> anyhow::Result<AuditEvent> {
    Ok(AuditEvent {
        id: row.try_get("id")?,
        actor: row.try_get("actor")?,
        action: row.try_get("action")?,
        payload: row.try_get("payload")?,
        created_at: row.try_get("created_at")?,
    })
}
