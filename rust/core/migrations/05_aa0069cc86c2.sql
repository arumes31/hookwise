-- Alembic aa0069cc86c2_add_ai_routing_fields.py: upgrade() as SQL.

ALTER TABLE webhook_config ADD COLUMN ai_routing_enabled BOOLEAN DEFAULT 'false' NOT NULL;

ALTER TABLE webhook_config ADD COLUMN ai_prompt_template TEXT;
