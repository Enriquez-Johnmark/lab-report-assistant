-- The public demo's daily limit on live model drafts (M12, L5): one count
-- per day (UTC), across every demo clinic, holding no clinic's data. A
-- draft made past the limit, from a recording or the template, says so.

create table demo_live_drafts (
    day     date primary key,
    drafts  integer not null check (drafts >= 0)
);

alter table drafts add column past_demo_limit boolean not null default false;
