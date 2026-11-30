-- Alembic 3f8d9c123abc_add_last_stale_alert_at_to_webhookconfig.py: upgrade() as SQL.
-- The inspector check (column not yet there) becomes IF NOT EXISTS.

ALTER TABLE webhook_config ADD COLUMN IF NOT EXISTS last_stale_alert_at TIMESTAMP WITHOUT TIME ZONE;
