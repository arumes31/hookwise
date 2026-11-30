-- Alembic c2d3e4f5g6h7_add_is_pinned_column.py: upgrade() as SQL.

ALTER TABLE webhook_config ADD COLUMN is_pinned BOOLEAN DEFAULT 'false' NOT NULL;
