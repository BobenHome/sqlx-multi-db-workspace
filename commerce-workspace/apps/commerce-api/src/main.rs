use anyhow::Context;
use db_config::env_flag;
use order_store::{NewOrder, OrderSort};
use user_store::{NewUser, UserSort};

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let users = user_store::connect_from_env()
        .await
        .context("connect to Postgres user store")?;
    let orders = order_store::connect_from_env()
        .await
        .context("connect to MySQL order store")?;

    if env_flag("RUN_MIGRATIONS") {
        user_store::migrate(&users)
            .await
            .context("run user-store migrations")?;
        order_store::migrate(&orders)
            .await
            .context("run order-store migrations")?;
    }

    if env_flag("SEED_EXAMPLE") {
        let user_id = user_store::create_user(
            &users,
            NewUser {
                email: "alice@example.com",
                display_name: "Alice",
            },
        )
        .await
        .context("insert demo user")?;

        let order_id = order_store::create_order(
            &orders,
            NewOrder {
                external_id: "ORD-2026-0001",
                user_id,
                amount_cents: 19_900,
            },
        )
        .await
        .context("insert demo order")?;

        println!("seeded user_id={user_id}, order_id={order_id}");
    }

    let latest_users = user_store::list_users(&users, UserSort::CreatedDesc, 10).await?;
    let latest_orders = order_store::list_orders(&orders, OrderSort::CreatedDesc, 10).await?;

    println!(
        "commerce-api ready: users={}, orders={}",
        latest_users.len(),
        latest_orders.len()
    );

    Ok(())
}
