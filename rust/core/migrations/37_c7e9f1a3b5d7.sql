-- Alembic c7e9f1a3b5d7_add_forwarding_status_filter.py: upgrade() as SQL.

ALTER TABLE customer_webhook ADD COLUMN status_path VARCHAR(200) DEFAULT '' NOT NULL;
