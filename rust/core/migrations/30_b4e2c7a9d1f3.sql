-- Alembic b4e2c7a9d1f3_add_stale_check_state.py: upgrade() as SQL.

ALTER TABLE webhook_config ADD COLUMN stale_checked_at TIMESTAMP WITH TIME ZONE;

ALTER TABLE webhook_config ADD COLUMN stale_check_result VARCHAR(32);

ALTER TABLE webhook_config ADD COLUMN stale_check_error TEXT;
