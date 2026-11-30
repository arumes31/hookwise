-- Alembic a6c1d9e2f4b7_delivery_security_outbox.py: upgrade() as SQL.

ALTER TABLE webhook_config ADD COLUMN allow_unauthenticated BOOLEAN DEFAULT false NOT NULL;

-- _encrypt_existing_secrets() runs before this file as the Rust step migrate::encrypt_endpoint_secrets.

-- _deduplicate_request_ids(): f"{request_id[:75]}_dedup_{id[:8]}_{n}"[:100] for every duplicate after the first.
UPDATE webhook_log SET request_id = left(left(ranked.request_id, 75) || '_dedup_' || left(ranked.id, 8) || '_' || ranked.duplicate_number::text, 100)
FROM (SELECT id, request_id, duplicate_number FROM (SELECT id, request_id, ROW_NUMBER() OVER (PARTITION BY config_id, request_id ORDER BY created_at, id) AS duplicate_number FROM webhook_log) ranked WHERE duplicate_number > 1) ranked
WHERE webhook_log.id = ranked.id;

ALTER TABLE webhook_log ADD CONSTRAINT uq_webhook_log_config_request UNIQUE (config_id, request_id);

CREATE TABLE delivery_outbox (
	id VARCHAR(36) NOT NULL, 
	log_id VARCHAR(36) NOT NULL, 
	task_name VARCHAR(100) NOT NULL, 
	arguments TEXT NOT NULL, 
	status VARCHAR(30) NOT NULL, 
	attempts INTEGER NOT NULL, 
	last_error TEXT, 
	created_at TIMESTAMP WITHOUT TIME ZONE NOT NULL, 
	dispatched_at TIMESTAMP WITHOUT TIME ZONE, 
	PRIMARY KEY (id), 
	FOREIGN KEY(log_id) REFERENCES webhook_log (id) ON DELETE CASCADE
);

CREATE UNIQUE INDEX ix_delivery_outbox_log_id ON delivery_outbox (log_id);

CREATE INDEX ix_delivery_outbox_status ON delivery_outbox (status);

CREATE INDEX ix_delivery_outbox_created_at ON delivery_outbox (created_at);

CREATE TABLE ticket_operation (
	id VARCHAR(36) NOT NULL, 
	log_id VARCHAR(36) NOT NULL, 
	operation VARCHAR(30) NOT NULL, 
	status VARCHAR(30) NOT NULL, 
	ticket_id INTEGER, 
	created_at TIMESTAMP WITHOUT TIME ZONE NOT NULL, 
	completed_at TIMESTAMP WITHOUT TIME ZONE, 
	PRIMARY KEY (id), 
	FOREIGN KEY(log_id) REFERENCES webhook_log (id) ON DELETE CASCADE, 
	CONSTRAINT uq_ticket_operation_log_operation UNIQUE (log_id, operation)
);

CREATE INDEX ix_ticket_operation_log_id ON ticket_operation (log_id);
