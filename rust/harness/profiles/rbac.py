"""RBAC_ENFORCE=log and RBAC_ENFORCE=off: the viewer on admin routes (rust/harness/profiles.sh)."""

CASES = [
    {"name": "r01-users-api-viewer", "method": "GET", "path": "/api/users", "as": "viewer"},
    {"name": "r02-settings-viewer", "method": "GET", "path": "/settings", "as": "viewer"},
    {"name": "r03-audit-viewer", "method": "GET", "path": "/audit", "as": "viewer"},
    {"name": "r04-backup-viewer", "method": "GET", "path": "/admin/backup", "as": "viewer"},
    {"name": "r05-maintenance-viewer", "method": "GET", "path": "/admin/maintenance", "as": "viewer"},
    {"name": "r06-index-viewer", "method": "GET", "path": "/", "as": "viewer"},
    {"name": "r07-account-viewer", "method": "GET", "path": "/settings/account", "as": "viewer"},
    {"name": "r08-users-api-operator", "method": "GET", "path": "/api/users", "as": "operator"},
    {"name": "r09-users-api-anon", "method": "GET", "path": "/api/users"},
    {"name": "r10-prefs-delete-viewer", "method": "DELETE", "path": "/api/dashboard/preferences", "as": "viewer"},
]
