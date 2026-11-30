-- Alembic fb8dcb0fbd26_add_ai_rca_enabled_field.py: upgrade() as SQL.

ALTER TABLE webhook_config ADD COLUMN ai_rca_enabled BOOLEAN DEFAULT 'false' NOT NULL;
