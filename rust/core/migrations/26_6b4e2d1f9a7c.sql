-- Alembic 6b4e2d1f9a7c_add_configuration_auto_link_fields.py: upgrade() as SQL.

ALTER TABLE webhook_config ADD COLUMN auto_link_configuration_enabled BOOLEAN DEFAULT false NOT NULL;

ALTER TABLE webhook_log ADD COLUMN configuration_link_status VARCHAR(32);

ALTER TABLE webhook_log ADD COLUMN configuration_id INTEGER;
