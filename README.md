# sqlx 0.9 Multi Database / Multi Crate / Multi Workspace Lab

这个项目演示 SQLx 0.9.0 的 `sqlx.toml` 在真实工程里的组织方式：

- 多 workspace：`commerce-workspace` 和 `audit-workspace` 是两个独立 Cargo workspace。
- 多 crate：每个 workspace 内部拆分 app crate 和 database crate。
- 多数据库：Postgres 管用户，MySQL 管订单，SQLite 管审计日志。
- 多配置：每个数据库 crate 都有自己的 `sqlx.toml`，各自重命名 `DATABASE_URL`、迁移目录和 migration table。

## Layout

```text
sqlx-multi-db-workspace/
├── commerce-workspace/
│   ├── apps/commerce-api/
│   └── crates/
│       ├── user-store/      # Postgres
│       └── order-store/     # MySQL
├── audit-workspace/
│   ├── apps/audit-worker/
│   └── crates/audit-store/  # SQLite
├── shared/db-config/        # 两个 workspace 共用的轻量配置 crate
├── docker-compose.yml
└── .env.example
```

## Requirements

SQLx 0.9.0 的 changelog 标注本 release cycle 的 MSRV 是 Rust 1.94.0。实际编译前请确认：

```bash
rustc --version
```

## Start Databases

```bash
cd /Volumes/Samsung/Workspace/project/rust/sqlx-multi-db-workspace
docker compose up -d
cp .env.example .env
set -a && source .env && set +a
```

SQLite 使用本地文件，不需要容器。

## Check Workspaces

```bash
cd commerce-workspace
cargo check --workspace

cd ../audit-workspace
cargo check --workspace
```

## Run Migrations And Seed Data

```bash
cd /Volumes/Samsung/Workspace/project/rust/sqlx-multi-db-workspace
set -a && source .env && set +a

cd commerce-workspace
RUN_MIGRATIONS=true SEED_EXAMPLE=true cargo run -p commerce-api

cd ../audit-workspace
RUN_MIGRATIONS=true SEED_EXAMPLE=true cargo run -p audit-worker
```

## sqlx.toml Points

每个 store crate 都有自己的配置：

- `crates/user-store/sqlx.toml` 使用 `COMMERCE_USERS_DATABASE_URL`
- `crates/order-store/sqlx.toml` 使用 `COMMERCE_ORDERS_DATABASE_URL`
- `crates/audit-store/sqlx.toml` 使用 `AUDIT_DATABASE_URL`

这意味着同一个机器、同一个 CI job、同一个 workspace 里可以同时维护多个数据库连接，不再互相争抢默认的 `DATABASE_URL`。

每个 crate 也使用独立 migration table：

- `_sqlx_user_store_migrations`
- `_sqlx_order_store_migrations`
- `_sqlx_audit_store_migrations`

这适合多个 crate 共享同一个物理数据库，或者多个服务独立管理自己的 schema 演进。
