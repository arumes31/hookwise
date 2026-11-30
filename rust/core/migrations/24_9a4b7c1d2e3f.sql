-- Alembic 9a4b7c1d2e3f_add_webhook_config_archived_at.py: upgrade() as SQL.

ALTER TABLE webhook_config ADD COLUMN archived_at TIMESTAMP WITH TIME ZONE;
