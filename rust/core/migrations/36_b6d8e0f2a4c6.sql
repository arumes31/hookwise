-- Alembic b6d8e0f2a4c6_add_forwarding_severity_filter.py: upgrade() as SQL.

ALTER TABLE customer_webhook ADD COLUMN severity_path VARCHAR(200) DEFAULT '' NOT NULL;

ALTER TABLE customer_webhook ADD COLUMN minimum_severity VARCHAR(20) DEFAULT 'high' NOT NULL;
