-- Alembic d3e4f5g6h7i8_final_ux_improvements.py: upgrade() as SQL.
-- The inspector check ("user" not in tables, for databases made by db.create_all()) becomes IF NOT EXISTS.

CREATE TABLE IF NOT EXISTS "user" (
	id VARCHAR(36) NOT NULL,
	username VARCHAR(100) NOT NULL,
	password_hash VARCHAR(256) NOT NULL,
	otp_secret VARCHAR(32),
	is_2fa_enabled BOOLEAN DEFAULT 'false' NOT NULL,
	role VARCHAR(20),
	created_at TIMESTAMP WITHOUT TIME ZONE,
	PRIMARY KEY (id),
	UNIQUE (username)
);

ALTER TABLE webhook_config ADD COLUMN description_template TEXT;

ALTER TABLE webhook_config ADD COLUMN hmac_secret VARCHAR(256);

ALTER TABLE webhook_config ADD COLUMN is_draft BOOLEAN DEFAULT 'false' NOT NULL;

ALTER TABLE webhook_config ADD COLUMN display_order INTEGER DEFAULT '0';

ALTER TABLE webhook_log ADD COLUMN headers TEXT;

ALTER TABLE webhook_log ADD COLUMN matched_rule TEXT;

ALTER TABLE webhook_log ADD COLUMN processing_time FLOAT;

ALTER TABLE webhook_log ADD COLUMN source_ip VARCHAR(50);

ALTER TABLE webhook_log ADD COLUMN retry_count INTEGER DEFAULT '0';
