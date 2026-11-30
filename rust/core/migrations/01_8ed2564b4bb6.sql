-- Alembic 8ed2564b4bb6_initial_migration.py: upgrade() as SQL.

CREATE TABLE audit_log (
	id VARCHAR(36) NOT NULL, 
	config_id VARCHAR(36), 
	action VARCHAR(50) NOT NULL, 
	"user" VARCHAR(100), 
	details TEXT, 
	created_at TIMESTAMP WITHOUT TIME ZONE, 
	PRIMARY KEY (id)
);

CREATE TABLE webhook_config (
	id VARCHAR(36) NOT NULL, 
	name VARCHAR(100) NOT NULL, 
	bearer_token VARCHAR(512) NOT NULL, 
	customer_id_default VARCHAR(50), 
	board VARCHAR(100), 
	status VARCHAR(100), 
	ticket_type VARCHAR(100), 
	subtype VARCHAR(100), 
	item VARCHAR(100), 
	priority VARCHAR(100), 
	trigger_field VARCHAR(100), 
	open_value VARCHAR(50), 
	close_value VARCHAR(50), 
	ticket_prefix VARCHAR(100), 
	json_mapping TEXT, 
	routing_rules TEXT, 
	maintenance_windows TEXT, 
	trusted_ips TEXT, 
	last_rotated_at TIMESTAMP WITHOUT TIME ZONE, 
	created_at TIMESTAMP WITHOUT TIME ZONE, 
	last_seen_at TIMESTAMP WITHOUT TIME ZONE, 
	PRIMARY KEY (id)
);

CREATE TABLE webhook_log (
	id VARCHAR(36) NOT NULL, 
	config_id VARCHAR(36) NOT NULL, 
	request_id VARCHAR(100) NOT NULL, 
	payload TEXT NOT NULL, 
	status VARCHAR(50) NOT NULL, 
	error_message TEXT, 
	ticket_id INTEGER, 
	created_at TIMESTAMP WITHOUT TIME ZONE, 
	PRIMARY KEY (id), 
	FOREIGN KEY(config_id) REFERENCES webhook_config (id)
);
