create table if not exists audit_events (
    id integer primary key autoincrement,
    actor text not null,
    action text not null,
    payload text not null,
    created_at text not null default (datetime('now'))
);

create index if not exists idx_audit_events_actor_created_at
    on audit_events (actor, created_at);
