-- Alembic f2a8c4d6e9b1_add_forwarding_targets.py: upgrade() as SQL.

ALTER TABLE customer_webhook ADD COLUMN additional_urls TEXT;

ALTER TABLE customer_webhook_delivery ADD COLUMN target_index INTEGER DEFAULT '0' NOT NULL;
