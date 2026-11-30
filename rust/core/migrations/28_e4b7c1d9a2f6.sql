-- Alembic e4b7c1d9a2f6_add_cipp_defender_incident_state.py: upgrade() as SQL.

CREATE TABLE cipp_defender_incident_state (
	id VARCHAR(36) NOT NULL, 
	config_id VARCHAR(64) NOT NULL, 
	tenant_key VARCHAR(255) NOT NULL, 
	incident_key VARCHAR(255) NOT NULL, 
	payload_hash VARCHAR(64) NOT NULL, 
	seen_alert_ids TEXT NOT NULL, 
	ticket_id INTEGER, 
	bundle_key VARCHAR(32), 
	first_seen_at TIMESTAMP WITHOUT TIME ZONE NOT NULL, 
	last_seen_at TIMESTAMP WITHOUT TIME ZONE NOT NULL, 
	last_changed_at TIMESTAMP WITHOUT TIME ZONE NOT NULL, 
	PRIMARY KEY (id), 
	FOREIGN KEY(config_id) REFERENCES webhook_config (id) ON DELETE CASCADE, 
	CONSTRAINT uq_cipp_defender_incident_config_tenant_key UNIQUE (config_id, tenant_key, incident_key)
);

CREATE INDEX ix_cipp_defender_incident_state_config_id ON cipp_defender_incident_state (config_id);

CREATE INDEX ix_cipp_defender_incident_state_ticket_id ON cipp_defender_incident_state (ticket_id);

CREATE INDEX ix_cipp_defender_incident_config_tenant_bundle ON cipp_defender_incident_state (config_id, tenant_key, bundle_key);
