# Audit Workspace

这个 workspace 模拟独立审计服务。它和 `commerce-workspace` 是两个 Cargo workspace，但共用根目录下的 `shared/db-config`。

`audit-store` 使用 SQLite，并通过自己的 `sqlx.toml` 绑定 `AUDIT_DATABASE_URL`，不会和交易域的 Postgres/MySQL 环境变量混在一起。

## Commands

```bash
cd /Volumes/Samsung/Workspace/project/rust/sqlx-multi-db-workspace
set -a && source .env && set +a

cd audit-workspace
RUN_MIGRATIONS=true SEED_EXAMPLE=true cargo run -p audit-worker
```
