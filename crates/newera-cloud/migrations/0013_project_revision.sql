-- Each write of a project counts: the editor in a browser tab keeps its
-- project here after every change, and a tab and the service tell which copy
-- is newer by this number. An AI working with the tab open was answered
-- "saved" while only a download was started, and a refresh brought back the
-- copy kept here, hours old: the tab now writes here, and says the revision
-- it reached.
--
-- 0012 stays the production platform's (see 0011).
alter table projects add column revision bigint not null default 0;
