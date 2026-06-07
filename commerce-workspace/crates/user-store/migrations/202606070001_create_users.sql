create table if not exists users (
    id bigserial primary key,
    email text not null unique,
    display_name text not null,
    enabled boolean not null default true,
    created_at timestamptz not null default now()
);
