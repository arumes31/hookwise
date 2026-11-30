-- Alembic 5c8d2e9f1a4b_add_notify_threshold_fields.py: upgrade() as SQL.

ALTER TABLE webhook_config ADD COLUMN notify_failure_threshold INTEGER;

ALTER TABLE webhook_config ADD COLUMN notify_window_minutes INTEGER DEFAULT '60' NOT NULL;

ALTER TABLE webhook_config ADD COLUMN last_threshold_alert_at TIMESTAMP WITH TIME ZONE;
