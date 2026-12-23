-- "Let me know": who asked to hear when the assistant can run on the
-- project's own credits. Nothing is sold yet; this is the demand test of the
-- built-in assistant's first stage. One row per account, removed with it.
create table hosted_interest (
    account_id  text primary key references accounts (id) on delete cascade,
    created_at  timestamptz not null default now()
);
