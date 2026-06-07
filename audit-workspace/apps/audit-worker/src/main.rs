use audit_store::{AuditEventInput, AuditSort};
use db_config::env_flag;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let pool = audit_store::connect_from_env().await?;

    if env_flag("RUN_MIGRATIONS") {
        audit_store::migrate(&pool).await?;
    }

    if env_flag("SEED_EXAMPLE") {
        let id = audit_store::record_event(
            &pool,
            AuditEventInput {
                actor: "commerce-api",
                action: "seed_example",
                payload: r#"{"ok":true}"#,
            },
        )
        .await?;

        println!("seeded audit_event_id={id}");
    }

    let events = audit_store::list_events(&pool, AuditSort::CreatedDesc, 20).await?;
    println!("audit-worker ready: events={}", events.len());

    Ok(())
}
