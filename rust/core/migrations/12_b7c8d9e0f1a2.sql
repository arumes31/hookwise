-- Alembic b7c8d9e0f1a2_add_global_mapping.py: upgrade() as SQL.

CREATE TABLE global_mapping (
	id VARCHAR(36) NOT NULL, 
	tenant_value VARCHAR(255) NOT NULL, 
	company_id VARCHAR(50) NOT NULL, 
	description VARCHAR(255), 
	created_at TIMESTAMP WITHOUT TIME ZONE, 
	updated_at TIMESTAMP WITHOUT TIME ZONE, 
	PRIMARY KEY (id)
);

CREATE UNIQUE INDEX ix_global_mapping_tenant_value ON global_mapping (tenant_value);

ALTER TABLE webhook_config ADD COLUMN global_routing_enabled BOOLEAN DEFAULT 'true' NOT NULL;
