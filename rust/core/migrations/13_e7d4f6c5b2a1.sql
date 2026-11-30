-- Alembic e7d4f6c5b2a1_add_health_and_security_fields.py: upgrade() as SQL.

ALTER TABLE webhook_config ADD COLUMN config_health_status VARCHAR(20) DEFAULT 'OK';

ALTER TABLE webhook_config ADD COLUMN config_health_message VARCHAR(255);

ALTER TABLE webhook_config ADD COLUMN last_ip VARCHAR(45);
