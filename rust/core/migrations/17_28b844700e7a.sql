-- Alembic 28b844700e7a_add_timeout_alerts_to_webhook_config.py: upgrade() as SQL.

CREATE INDEX ix_audit_log_created_at ON audit_log (created_at);

ALTER TABLE webhook_config ADD COLUMN timeout_alerts_enabled BOOLEAN DEFAULT false NOT NULL;

ALTER TABLE webhook_config ADD COLUMN timeout_hours INTEGER DEFAULT 24 NOT NULL CHECK (timeout_hours >= 0);

ALTER TABLE webhook_config ADD COLUMN timeout_ticket_id INTEGER;

CREATE INDEX ix_webhook_log_config_id ON webhook_log (config_id);

CREATE INDEX ix_webhook_log_created_at ON webhook_log (created_at);

CREATE INDEX ix_webhook_log_request_id ON webhook_log (request_id);

CREATE INDEX ix_webhook_log_status ON webhook_log (status);
