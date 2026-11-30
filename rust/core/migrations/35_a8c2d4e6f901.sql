-- Alembic a8c2d4e6f901_add_pagerduty_forwarding.py: upgrade() as SQL.

ALTER TABLE customer_webhook ADD COLUMN payload_format VARCHAR(20) DEFAULT 'hookwise' NOT NULL;

ALTER TABLE customer_webhook ADD COLUMN pagerduty_routing_key TEXT;
