-- Alembic 2a87581868f5_remove_ai_summary_enabled_field.py: upgrade() as SQL.

ALTER TABLE webhook_config DROP COLUMN ai_summary_enabled;
