-- Alembic a7d3e5f9b1c4_group_tenant_mapping_aliases.py: upgrade() as SQL.

ALTER TABLE global_mapping ADD COLUMN mapping_group_id VARCHAR(36);

UPDATE global_mapping SET mapping_group_id = id WHERE mapping_group_id IS NULL;

CREATE INDEX ix_global_mapping_mapping_group_id ON global_mapping (mapping_group_id);
