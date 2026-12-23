-- Which AI clients use the MCP address, and which tools they call: the
-- numbers that say whether a smaller tool list by default (toolsets) is worth
-- it, and which tools belong in it.
--
-- Counts only, by day: no account, no arguments, nothing a person wrote.
-- `client` is the name the OAuth client registered with; `event` is
-- `initialize`, `tools/list`, `call:<tool>`, or `client:<name> <version>`,
-- what the client says it is in its handshake. Both are cleaned and cut
-- short before they are stored.
--
-- The last 30 days by client:
--   select client, event, sum(calls) from mcp_usage
--   where day > current_date - 30 group by 1, 2 order by 1, 3 desc;
--
-- 0007 to 0010 are the production platform's: this is 0011, and the
-- platform's next is 0012.
create table mcp_usage (
    day     date not null,
    client  text not null,
    event   text not null,
    calls   integer not null default 0,
    primary key (day, client, event)
);
