-- Alembic d9f1a7c4e2b6_add_entra_app_roles_and_overrides.py: upgrade() as SQL.
-- The RBAC schema bridge may have added these columns and indexes already: the inspector checks become
-- IF NOT EXISTS, and the rbac_meta epoch bump only runs when that runtime table exists.

ALTER TABLE "user" ADD COLUMN IF NOT EXISTS auth_source VARCHAR(16);

ALTER TABLE "user" ADD COLUMN IF NOT EXISTS entra_tid VARCHAR(64);

ALTER TABLE "user" ADD COLUMN IF NOT EXISTS entra_oid VARCHAR(64);

ALTER TABLE "user" ADD COLUMN IF NOT EXISTS upn VARCHAR(255);

ALTER TABLE "user" ADD COLUMN IF NOT EXISTS is_active BOOLEAN;

ALTER TABLE "user" ADD COLUMN IF NOT EXISTS last_login_at TIMESTAMP WITHOUT TIME ZONE;

ALTER TABLE "user" ADD COLUMN IF NOT EXISTS entra_role VARCHAR(50);

ALTER TABLE "user" ADD COLUMN IF NOT EXISTS entra_role_synced_at TIMESTAMP WITHOUT TIME ZONE;

ALTER TABLE "user" ADD COLUMN IF NOT EXISTS is_override_active BOOLEAN DEFAULT false NOT NULL;

ALTER TABLE "user" ADD COLUMN IF NOT EXISTS override_role VARCHAR(50);

CREATE INDEX IF NOT EXISTS ix_user_entra_oid ON "user" (entra_oid);

CREATE INDEX IF NOT EXISTS ix_user_upn ON "user" (upn);

CREATE INDEX IF NOT EXISTS ix_user_entra_role ON "user" (entra_role);

CREATE INDEX IF NOT EXISTS ix_user_override_role ON "user" (override_role);

UPDATE "user" SET entra_role = 'none' WHERE LOWER(auth_source) = 'entra' AND entra_role IS NULL;

DO $$
BEGIN
	IF EXISTS (SELECT 1 FROM pg_tables WHERE schemaname = current_schema() AND tablename = 'rbac_meta') THEN
		UPDATE rbac_meta SET permissions_epoch = permissions_epoch + 1 WHERE id = 1;
		IF NOT FOUND THEN
			INSERT INTO rbac_meta (id, permissions_epoch) VALUES (1, 2);
		END IF;
	END IF;
END $$;
