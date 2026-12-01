-- Alembic d7f3a9b2c5e1_bind_forwarding_destinations.py: upgrade() as SQL.

ALTER TABLE customer_webhook ADD COLUMN destination_generation INTEGER DEFAULT '1' NOT NULL;

ALTER TABLE customer_webhook_delivery ADD COLUMN destination_generation INTEGER DEFAULT '1' NOT NULL;

UPDATE customer_webhook_delivery SET payload = '{}' WHERE status IN ('delivered', 'failed', 'cancelled');
