-- Alembic f3d1f91804f7_add_ai_summary_enabled_field.py: upgrade() as SQL.

ALTER TABLE webhook_config ADD COLUMN ai_summary_enabled BOOLEAN DEFAULT 'false' NOT NULL;
