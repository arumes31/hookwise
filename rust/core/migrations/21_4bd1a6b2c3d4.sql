-- Alembic 4bd1a6b2c3d4_reconcile_model_constraints.py: upgrade() as SQL.
-- Python looks up the existing constraint names with the inspector and fails when one is missing;
-- the DO blocks do the same through pg_constraint.

ALTER TABLE "user" ALTER COLUMN otp_secret TYPE VARCHAR(256);

DO $$
BEGIN
	IF NOT EXISTS (
		SELECT 1 FROM pg_constraint
		WHERE conrelid = 'webhook_config'::regclass AND contype = 'c' AND conname = 'webhook_config_timeout_hours_check'
	) THEN
		ALTER TABLE webhook_config ADD CONSTRAINT webhook_config_timeout_hours_check CHECK (timeout_hours >= 0);
	END IF;
END $$;

DO $$
DECLARE
	fk name;
BEGIN
	SELECT c.conname INTO fk FROM pg_constraint c
	WHERE c.conrelid = 'webhook_log'::regclass AND c.contype = 'f'
		AND c.conkey = ARRAY[(SELECT attnum FROM pg_attribute WHERE attrelid = 'webhook_log'::regclass AND attname = 'config_id')]
	ORDER BY c.conname LIMIT 1;
	IF fk IS NULL THEN
		RAISE EXCEPTION 'webhook_log.config_id foreign key was not found';
	END IF;
	EXECUTE format('ALTER TABLE webhook_log DROP CONSTRAINT %I', fk);
	ALTER TABLE webhook_log ADD CONSTRAINT fk_webhook_log_config_id_webhook_config FOREIGN KEY(config_id) REFERENCES webhook_config (id) ON DELETE CASCADE;
END $$;

DO $$
DECLARE
	uq name;
BEGIN
	SELECT c.conname INTO uq FROM pg_constraint c
	WHERE c.conrelid = 'endpoint_tag'::regclass AND c.contype = 'u'
		AND c.conkey = ARRAY[(SELECT attnum FROM pg_attribute WHERE attrelid = 'endpoint_tag'::regclass AND attname = 'name')]
	ORDER BY c.conname LIMIT 1;
	IF uq IS NULL THEN
		RAISE EXCEPTION 'endpoint_tag.name unique constraint was not found';
	END IF;
	EXECUTE format('ALTER TABLE endpoint_tag DROP CONSTRAINT %I', uq);
END $$;

DROP INDEX ix_endpoint_tag_name;

CREATE UNIQUE INDEX ix_endpoint_tag_name ON endpoint_tag (name);

DO $$
DECLARE
	uq name;
BEGIN
	SELECT c.conname INTO uq FROM pg_constraint c
	WHERE c.conrelid = 'user_preference'::regclass AND c.contype = 'u'
		AND c.conkey = ARRAY[(SELECT attnum FROM pg_attribute WHERE attrelid = 'user_preference'::regclass AND attname = 'user_id')]
	ORDER BY c.conname LIMIT 1;
	IF uq IS NULL THEN
		RAISE EXCEPTION 'user_preference.user_id unique constraint was not found';
	END IF;
	EXECUTE format('ALTER TABLE user_preference DROP CONSTRAINT %I', uq);
END $$;

DROP INDEX ix_user_preference_user_id;

CREATE UNIQUE INDEX ix_user_preference_user_id ON user_preference (user_id);
