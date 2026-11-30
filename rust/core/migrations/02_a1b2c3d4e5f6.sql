-- Alembic a1b2c3d4e5f6_add_action_column.py: upgrade() as SQL.

ALTER TABLE webhook_log ADD COLUMN action VARCHAR(50);

ALTER TABLE webhook_config ADD COLUMN is_enabled BOOLEAN DEFAULT 'true' NOT NULL;
