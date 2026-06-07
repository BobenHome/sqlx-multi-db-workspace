create table if not exists orders (
    id bigint primary key auto_increment,
    external_id varchar(64) not null unique,
    user_id bigint not null,
    amount_cents bigint not null,
    status varchar(32) not null default 'created',
    created_at timestamp not null default current_timestamp
);

create index idx_orders_user_id_created_at
    on orders (user_id, created_at);
