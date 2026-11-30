-- Alembic f3a1d2c6e5b4_increase_id_lengths.py: upgrade() as SQL.

ALTER TABLE webhook_config ALTER COLUMN id TYPE VARCHAR(64);

ALTER TABLE webhook_log ALTER COLUMN config_id TYPE VARCHAR(64);

ALTER TABLE audit_log ALTER COLUMN config_id TYPE VARCHAR(64);
