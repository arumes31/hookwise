-- Alembic c4e5f6a7b8c9_add_history_filter_indexes.py: upgrade() as SQL.

CREATE INDEX ix_webhook_log_source_ip ON webhook_log (source_ip);

CREATE INDEX ix_webhook_log_config_status_created ON webhook_log (config_id, status, created_at);
