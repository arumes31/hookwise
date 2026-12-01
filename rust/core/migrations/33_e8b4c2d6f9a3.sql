-- Alembic e8b4c2d6f9a3_add_delivery_destinations.py: upgrade() as SQL.

ALTER TABLE webhook_config ADD COLUMN connectwise_delivery_enabled BOOLEAN DEFAULT true NOT NULL;

ALTER TABLE webhook_config ADD COLUMN forwarding_enabled BOOLEAN DEFAULT true NOT NULL;
