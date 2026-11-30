-- Alembic 13be59e49f08_remove_ai_routing_enabled_field.py: upgrade() as SQL.

ALTER TABLE webhook_config DROP COLUMN ai_routing_enabled;
