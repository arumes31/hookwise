-- Alembic 9a2d4f6e8b1c_add_delivery_lifecycle_foundation.py: upgrade() as SQL.
-- Every inspector check becomes IF NOT EXISTS; a table's indexes are only created together with the table,
-- and the replay foreign key is looked up by its column, as in Python.

ALTER TABLE webhook_config ADD COLUMN IF NOT EXISTS bearer_token_last4 VARCHAR(4);

ALTER TABLE webhook_config ADD COLUMN IF NOT EXISTS rate_limit_per_minute INTEGER DEFAULT '60' NOT NULL;

ALTER TABLE webhook_config ADD COLUMN IF NOT EXISTS retry_enabled BOOLEAN DEFAULT true NOT NULL;

ALTER TABLE webhook_config ADD COLUMN IF NOT EXISTS retry_max_attempts INTEGER DEFAULT '5' NOT NULL;

ALTER TABLE webhook_config ADD COLUMN IF NOT EXISTS retry_base_delay_seconds INTEGER DEFAULT '1' NOT NULL;

ALTER TABLE webhook_config ADD COLUMN IF NOT EXISTS retry_max_delay_seconds INTEGER DEFAULT '300' NOT NULL;

CREATE INDEX IF NOT EXISTS ix_webhook_config_bearer_token_last4 ON webhook_config (bearer_token_last4);

ALTER TABLE webhook_log ADD COLUMN IF NOT EXISTS correlation_id VARCHAR(100);

ALTER TABLE webhook_log ADD COLUMN IF NOT EXISTS received_at TIMESTAMP WITHOUT TIME ZONE;

ALTER TABLE webhook_log ADD COLUMN IF NOT EXISTS queued_at TIMESTAMP WITHOUT TIME ZONE;

ALTER TABLE webhook_log ADD COLUMN IF NOT EXISTS processing_started_at TIMESTAMP WITHOUT TIME ZONE;

ALTER TABLE webhook_log ADD COLUMN IF NOT EXISTS connectwise_started_at TIMESTAMP WITHOUT TIME ZONE;

ALTER TABLE webhook_log ADD COLUMN IF NOT EXISTS connectwise_responded_at TIMESTAMP WITHOUT TIME ZONE;

ALTER TABLE webhook_log ADD COLUMN IF NOT EXISTS completed_at TIMESTAMP WITHOUT TIME ZONE;

ALTER TABLE webhook_log ADD COLUMN IF NOT EXISTS connectwise_duration_ms INTEGER;

ALTER TABLE webhook_log ADD COLUMN IF NOT EXISTS error_type VARCHAR(100);

ALTER TABLE webhook_log ADD COLUMN IF NOT EXISTS error_chain TEXT;

ALTER TABLE webhook_log ADD COLUMN IF NOT EXISTS replay_of_log_id VARCHAR(36);

ALTER TABLE webhook_log ADD COLUMN IF NOT EXISTS retry_exhausted_at TIMESTAMP WITHOUT TIME ZONE;

DO $$
BEGIN
	IF NOT EXISTS (
		SELECT 1 FROM pg_constraint
		WHERE conrelid = 'webhook_log'::regclass AND contype = 'f'
			AND conkey = ARRAY[(SELECT attnum FROM pg_attribute
				WHERE attrelid = 'webhook_log'::regclass AND attname = 'replay_of_log_id')]
	) THEN
		ALTER TABLE webhook_log ADD CONSTRAINT fk_webhook_log_replay_of_log_id FOREIGN KEY(replay_of_log_id) REFERENCES webhook_log (id) ON DELETE SET NULL;
	END IF;
END $$;

CREATE INDEX IF NOT EXISTS ix_webhook_log_correlation_id ON webhook_log (correlation_id);

CREATE INDEX IF NOT EXISTS ix_webhook_log_error_type ON webhook_log (error_type);

CREATE INDEX IF NOT EXISTS ix_webhook_log_replay_of_log_id ON webhook_log (replay_of_log_id);

CREATE INDEX IF NOT EXISTS ix_webhook_log_config_request ON webhook_log (config_id, request_id);

CREATE INDEX IF NOT EXISTS ix_webhook_log_status_created ON webhook_log (status, created_at);

CREATE INDEX IF NOT EXISTS ix_webhook_log_ticket_id ON webhook_log (ticket_id);

CREATE INDEX IF NOT EXISTS ix_webhook_log_processing_time ON webhook_log (processing_time);

CREATE INDEX IF NOT EXISTS ix_webhook_log_received_at ON webhook_log (received_at);


DO $$
BEGIN
	IF NOT EXISTS (SELECT 1 FROM pg_tables WHERE schemaname = current_schema() AND tablename = 'webhook_retry_attempt') THEN
		CREATE TABLE webhook_retry_attempt (
			id VARCHAR(36) NOT NULL,
			log_id VARCHAR(36) NOT NULL,
			attempt_number INTEGER NOT NULL,
			scheduled_at TIMESTAMP WITHOUT TIME ZONE NOT NULL,
			started_at TIMESTAMP WITHOUT TIME ZONE,
			completed_at TIMESTAMP WITHOUT TIME ZONE,
			retry_interval_seconds FLOAT,
			status VARCHAR(30) NOT NULL,
			error_message TEXT,
			PRIMARY KEY (id),
			FOREIGN KEY(log_id) REFERENCES webhook_log (id) ON DELETE CASCADE,
			CONSTRAINT uq_retry_attempt_log_number UNIQUE (log_id, attempt_number)
		);
		CREATE INDEX ix_webhook_retry_attempt_log_id ON webhook_retry_attempt (log_id);
		CREATE INDEX ix_webhook_retry_attempt_status ON webhook_retry_attempt (status);
	END IF;

	IF NOT EXISTS (SELECT 1 FROM pg_tables WHERE schemaname = current_schema() AND tablename = 'endpoint_tag') THEN
		CREATE TABLE endpoint_tag (
			id VARCHAR(36) NOT NULL,
			name VARCHAR(64) NOT NULL,
			created_at TIMESTAMP WITHOUT TIME ZONE NOT NULL,
			PRIMARY KEY (id),
			UNIQUE (name)
		);
		CREATE INDEX ix_endpoint_tag_name ON endpoint_tag (name);
	END IF;

	IF NOT EXISTS (SELECT 1 FROM pg_tables WHERE schemaname = current_schema() AND tablename = 'endpoint_tag_association') THEN
		CREATE TABLE endpoint_tag_association (
			config_id VARCHAR(64) NOT NULL,
			tag_id VARCHAR(36) NOT NULL,
			PRIMARY KEY (config_id, tag_id),
			FOREIGN KEY(config_id) REFERENCES webhook_config (id) ON DELETE CASCADE,
			FOREIGN KEY(tag_id) REFERENCES endpoint_tag (id) ON DELETE CASCADE
		);
	END IF;

	IF NOT EXISTS (SELECT 1 FROM pg_tables WHERE schemaname = current_schema() AND tablename = 'user_preference') THEN
		CREATE TABLE user_preference (
			id VARCHAR(36) NOT NULL,
			user_id VARCHAR(36) NOT NULL,
			dashboard_layout TEXT,
			hidden_kpis TEXT,
			dashboard_compact_mode BOOLEAN DEFAULT false NOT NULL,
			dashboard_refresh_interval INTEGER DEFAULT '30' NOT NULL,
			timezone VARCHAR(64),
			activity_buffer_size INTEGER DEFAULT '200' NOT NULL,
			browser_notifications_enabled BOOLEAN DEFAULT false NOT NULL,
			sound_notifications_enabled BOOLEAN DEFAULT false NOT NULL,
			created_at TIMESTAMP WITHOUT TIME ZONE NOT NULL,
			updated_at TIMESTAMP WITHOUT TIME ZONE NOT NULL,
			PRIMARY KEY (id),
			FOREIGN KEY(user_id) REFERENCES "user" (id) ON DELETE CASCADE,
			UNIQUE (user_id)
		);
		CREATE INDEX ix_user_preference_user_id ON user_preference (user_id);
	END IF;

	IF NOT EXISTS (SELECT 1 FROM pg_tables WHERE schemaname = current_schema() AND tablename = 'saved_history_search') THEN
		CREATE TABLE saved_history_search (
			id VARCHAR(36) NOT NULL,
			user_id VARCHAR(36) NOT NULL,
			name VARCHAR(100) NOT NULL,
			filters TEXT DEFAULT '{}' NOT NULL,
			created_at TIMESTAMP WITHOUT TIME ZONE NOT NULL,
			updated_at TIMESTAMP WITHOUT TIME ZONE NOT NULL,
			PRIMARY KEY (id),
			FOREIGN KEY(user_id) REFERENCES "user" (id) ON DELETE CASCADE
		);
		CREATE INDEX ix_saved_history_search_user_id ON saved_history_search (user_id);
	END IF;

	IF NOT EXISTS (SELECT 1 FROM pg_tables WHERE schemaname = current_schema() AND tablename = 'event_annotation') THEN
		CREATE TABLE event_annotation (
			id VARCHAR(36) NOT NULL,
			user_id VARCHAR(36) NOT NULL,
			log_id VARCHAR(36) NOT NULL,
			text TEXT NOT NULL,
			is_pinned BOOLEAN DEFAULT false NOT NULL,
			created_at TIMESTAMP WITHOUT TIME ZONE NOT NULL,
			updated_at TIMESTAMP WITHOUT TIME ZONE NOT NULL,
			PRIMARY KEY (id),
			FOREIGN KEY(user_id) REFERENCES "user" (id) ON DELETE CASCADE,
			FOREIGN KEY(log_id) REFERENCES webhook_log (id) ON DELETE CASCADE
		);
		CREATE INDEX ix_event_annotation_user_id ON event_annotation (user_id);
		CREATE INDEX ix_event_annotation_log_id ON event_annotation (log_id);
	END IF;
END $$;

