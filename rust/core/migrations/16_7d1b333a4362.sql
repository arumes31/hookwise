-- Alembic 7d1b333a4362_add_summary_remove_strings.py: upgrade() as SQL.

ALTER TABLE webhook_config ADD COLUMN summary_remove_strings VARCHAR(500);
