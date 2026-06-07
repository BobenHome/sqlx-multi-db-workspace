# Commerce Workspace

这个 workspace 负责交易域：

- `user-store`：Postgres 用户库
- `order-store`：MySQL 订单库
- `commerce-api`：组合两个 store 的应用入口

## Commands

```bash
cd /Volumes/Samsung/Workspace/project/rust/sqlx-multi-db-workspace
docker compose up -d
set -a && source .env && set +a

cd commerce-workspace
RUN_MIGRATIONS=true SEED_EXAMPLE=true cargo run -p commerce-api
```

## sqlx.toml

两个 store crate 各有自己的 `sqlx.toml`：

- `crates/user-store/sqlx.toml`
- `crates/order-store/sqlx.toml`

这就是 SQLx 0.9.0 多数据库 workspace 的重点：同一个 Cargo workspace 中，宏和 CLI 不再只能围绕一个 `DATABASE_URL` 转。
