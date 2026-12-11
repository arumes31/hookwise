-- RBAC tables (no Alembic counterpart). The Python app created them at startup (schema bridge);
-- the Rust port never did, so fresh installs fell back to legacy roles. Same shape as the bridge's
-- tables, so databases that already have them are left untouched.

CREATE TABLE IF NOT EXISTS rbac_role (
    id VARCHAR(36) NOT NULL PRIMARY KEY,
    key VARCHAR(50) NOT NULL UNIQUE,
    name VARCHAR(100) NOT NULL,
    description VARCHAR(255),
    is_builtin BOOLEAN NOT NULL DEFAULT false,
    created_at TIMESTAMP WITHOUT TIME ZONE
);

CREATE TABLE IF NOT EXISTS rbac_role_permission (
    role_id VARCHAR(36) NOT NULL,
    permission VARCHAR(64) NOT NULL,
    PRIMARY KEY (role_id, permission)
);

CREATE TABLE IF NOT EXISTS rbac_user_role (
    user_id VARCHAR(36) NOT NULL,
    role_id VARCHAR(36) NOT NULL,
    granted_at TIMESTAMP WITHOUT TIME ZONE,
    granted_by VARCHAR(100),
    PRIMARY KEY (user_id, role_id)
);

CREATE TABLE IF NOT EXISTS rbac_meta (
    id INTEGER NOT NULL PRIMARY KEY,
    permissions_epoch INTEGER NOT NULL DEFAULT 1
);
