-- Alembic 4f9e6d8c9a3b_add_close_status_to_webhookconfig.py: upgrade() as SQL.

ALTER TABLE webhook_config ADD COLUMN close_status VARCHAR(100);
