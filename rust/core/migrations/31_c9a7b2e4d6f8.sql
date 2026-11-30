-- Alembic c9a7b2e4d6f8_add_customer_webhooks.py: upgrade() as SQL.

CREATE TABLE customer_webhook (
	id VARCHAR(36) NOT NULL, 
	name VARCHAR(100) NOT NULL, 
	comment TEXT, 
	config_id VARCHAR(64) NOT NULL, 
	company_id VARCHAR(50) NOT NULL, 
	target_url TEXT NOT NULL, 
	score_path VARCHAR(200) NOT NULL, 
	minimum_score FLOAT NOT NULL, 
	bearer_token TEXT, 
	signing_secret TEXT, 
	is_enabled BOOLEAN NOT NULL, 
	created_at TIMESTAMP WITHOUT TIME ZONE NOT NULL, 
	PRIMARY KEY (id), 
	FOREIGN KEY(config_id) REFERENCES webhook_config (id) ON DELETE CASCADE
);

CREATE INDEX ix_customer_webhook_company_id ON customer_webhook (company_id);

CREATE TABLE customer_webhook_delivery (
	id VARCHAR(36) NOT NULL, 
	webhook_id VARCHAR(36) NOT NULL, 
	log_id VARCHAR(36), 
	event_key VARCHAR(64) NOT NULL, 
	payload TEXT NOT NULL, 
	status VARCHAR(20) NOT NULL, 
	attempts INTEGER NOT NULL, 
	response_status INTEGER, 
	error_message VARCHAR(255), 
	next_attempt_at TIMESTAMP WITHOUT TIME ZONE NOT NULL, 
	created_at TIMESTAMP WITHOUT TIME ZONE NOT NULL, 
	completed_at TIMESTAMP WITHOUT TIME ZONE, 
	PRIMARY KEY (id), 
	CONSTRAINT uq_customer_webhook_event UNIQUE (webhook_id, event_key), 
	FOREIGN KEY(webhook_id) REFERENCES customer_webhook (id) ON DELETE CASCADE, 
	FOREIGN KEY(log_id) REFERENCES webhook_log (id) ON DELETE SET NULL
);

CREATE INDEX ix_customer_delivery_due ON customer_webhook_delivery (status, next_attempt_at);
