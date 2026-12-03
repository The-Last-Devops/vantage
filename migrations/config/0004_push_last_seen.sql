-- Push monitors: when the last push arrived and what it said, kept on the monitor row
-- (config DB) so the scheduler can judge staleness every tick from the monitor list it
-- already loads — no heartbeat query — and so a beat the scheduler writes itself
-- ("no push for …") can never be mistaken for a push. NULL = never pushed.
ALTER TABLE public.monitors
    ADD COLUMN IF NOT EXISTS last_push_at timestamp with time zone,
    ADD COLUMN IF NOT EXISTS last_push_msg text;
