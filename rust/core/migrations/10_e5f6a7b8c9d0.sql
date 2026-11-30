-- Alembic e5f6a7b8c9d0_add_bearer_auth_enabled.py: upgrade() as SQL.

ALTER TABLE webhook_config ADD COLUMN bearer_auth_enabled BOOLEAN DEFAULT 'true' NOT NULL;
