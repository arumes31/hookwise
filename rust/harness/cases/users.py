"""User, role and identity management plus Entra sign-in (400-499).

Targets with fixed ids are seeded by seed.py (seed_user_targets); `{uid:..}` / `{rid:..}` stand for
fixture rows with random ids (gen_inputs.py). Destructive cases (delete, disable) run last and only
touch the seeded targets, so admin/operator/viewer keep working for later modules.
Entra is not configured in the harness: the two sign-in routes are recorded on their inactive path;
the active flow is covered by Rust tests (rust/core/src/entra.rs, views/users.rs).
"""


def uid(n: int) -> str:
    return f"40000000-0000-4000-8000-{n:012d}"


U_LOCAL, U_ENTRA, U_DISABLE, U_DELETE, U_NOMFA = (uid(i) for i in range(1, 6))
R_EDIT, R_HELD, R_MGR = uid(101), uid(102), uid(103)
MISSING = uid(999)
ADMIN = "{uid:admin}"


def case(name, method, path, as_="admin", **kw):
    c = {"name": name, "method": method, "path": path, **kw}
    if as_:
        c["as"] = as_
    return c


CASES = [
    # Reads and permission levels.
    case("400-users-list-admin", "GET", "/api/users"),
    case("401-users-list-operator", "GET", "/api/users", "operator"),
    case("402-users-list-viewer", "GET", "/api/users", "viewer"),
    case("403-users-list-anon", "GET", "/api/users", None),
    case("404-roles-list-admin", "GET", "/api/roles"),
    case("405-roles-list-viewer", "GET", "/api/roles", "viewer"),
    case("406-permissions-admin", "GET", "/api/permissions"),
    case("407-permissions-operator", "GET", "/api/permissions", "operator"),
    case("408-identity-admin", "GET", "/settings/identity"),
    case("409-identity-viewer", "GET", "/settings/identity", "viewer"),
    case("410-identity-anon", "GET", "/settings/identity", None),
    case("411-entra-login-inactive", "GET", "/auth/entra/login", "anon"),
    case("412-entra-callback-inactive", "GET", "/auth/entra/callback?code=x&state=y", "anon"),
    case("413-entra-login-admin", "GET", "/auth/entra/login"),
    case("414-users-list-anon-json-cookie", "GET", "/api/users", "anon"),
    # Create.
    case("415-create-no-username", "POST", "/api/users", json={"username": "  "}),
    case("416-create-bad-source", "POST", "/api/users", json={"username": "x1", "auth_source": "ldap"}),
    case("417-create-duplicate", "POST", "/api/users", json={"username": "operator"}),
    case("418-create-entra-unconfigured", "POST", "/api/users", json={"username": "e1", "auth_source": " Entra ", "upn": "e1@x"}),
    case("419-create-operator-denied", "POST", "/api/users", "operator", json={"username": "x2"}),
    case("420-create-local", "POST", "/api/users", json={"username": "u-created", "password": "created-pass-1", "roles": ["viewer", "nope"]}),
    case("421-create-no-json", "POST", "/api/users", body="username=x", headers={"Content-Type": "application/x-www-form-urlencoded"}),
    case("422-create-username-not-string", "POST", "/api/users", json={"username": 5}),
    case("423-create-legacy-role", "POST", "/api/users", json={"username": " u-created2 ", "roles": ["operator"], "upn": " p@x "}),
    case("424-create-explicit-role", "POST", "/api/users", json={"username": "u-created3", "role": "custom", "roles": []}),
    case("425-create-no-csrf", "POST", "/api/users", json={"username": "x3"}, csrf=False),
    case("426-create-anon", "POST", "/api/users", "anon", json={"username": "x4"}),
    case("427-create-list-body", "POST", "/api/users", json=["a"]),
    case("428-create-empty-list-body", "POST", "/api/users", json=[]),
    # Update.
    case("430-update-missing", "PATCH", f"/api/users/{MISSING}", json={"username": "x"}),
    case("431-update-empty-username", "PATCH", f"/api/users/{U_LOCAL}", json={"username": ""}),
    case("432-update-duplicate", "PATCH", f"/api/users/{U_LOCAL}", json={"username": "operator"}),
    case("433-update-upn-bound", "PATCH", f"/api/users/{U_ENTRA}", json={"upn": "new@x"}),
    case("434-update-rename", "PATCH", f"/api/users/{U_LOCAL}", json={"username": " u-local2 ", "upn": " l@x ", "is_active": 1}),
    case("435-update-disable-last-admin", "PATCH", f"/api/users/{ADMIN}", json={"is_active": False}),
    case("436-update-operator-denied", "PATCH", f"/api/users/{U_LOCAL}", "operator", json={"upn": "x"}),
    case("437-update-disable-then-conflict", "PATCH", f"/api/users/{U_NOMFA}", json={"is_active": False, "username": "admin"}),
    case("438-update-clear-upn", "PATCH", f"/api/users/{U_LOCAL}", json={"upn": None}),
    # Password.
    case("440-password-missing", "POST", f"/api/users/{MISSING}/password", json={"password": "longenough"}),
    case("441-password-entra", "POST", f"/api/users/{U_ENTRA}/password", json={"password": "longenough"}),
    case("442-password-short", "POST", f"/api/users/{U_LOCAL}/password", json={"password": "seven77"}),
    case("443-password-set", "POST", f"/api/users/{U_LOCAL}/password", json={"password": "new-target-pass"}),
    case("444-password-viewer-denied", "POST", f"/api/users/{U_LOCAL}/password", "viewer", json={"password": "longenough"}),
    # MFA.
    case("445-mfa-missing", "DELETE", f"/api/users/{MISSING}/mfa"),
    case("446-mfa-entra", "DELETE", f"/api/users/{U_ENTRA}/mfa"),
    case("447-mfa-none", "DELETE", f"/api/users/{U_NOMFA}/mfa"),
    case("448-mfa-reset", "DELETE", f"/api/users/{U_LOCAL}/mfa"),
    # Role assignment.
    case("450-roles-unknown", "PUT", f"/api/users/{U_LOCAL}/roles", json={"roles": ["viewer", "nope"]}),
    case("451-roles-last-admin", "PUT", f"/api/users/{ADMIN}/roles", json={"roles": ["viewer"]}),
    case("452-roles-set", "PUT", f"/api/users/{U_LOCAL}/roles", json={"roles": ["viewer", "operator"]}),
    case("453-roles-clear", "PUT", f"/api/users/{U_NOMFA}/roles", json={"roles": []}),
    case("454-roles-missing", "PUT", f"/api/users/{MISSING}/roles", json={"roles": []}),
    case("455-roles-duplicates", "PUT", f"/api/users/{U_NOMFA}/roles", json={"roles": ["viewer", "viewer"]}),
    case("456-roles-admin-keeps-manage", "PUT", f"/api/users/{ADMIN}/roles", json={"roles": ["admin", "r-mgr"]}),
    # Authorization override.
    case("460-override-local", "PUT", f"/api/users/{U_LOCAL}/authorization-override", json={"is_override_active": True, "override_role": "viewer"}),
    case("461-override-not-bool", "PUT", f"/api/users/{U_ENTRA}/authorization-override", json={"is_override_active": 1}),
    case("462-override-bad-role", "PUT", f"/api/users/{U_ENTRA}/authorization-override", json={"is_override_active": True, "override_role": "admin"}),
    case("463-override-unknown-inactive", "PUT", f"/api/users/{U_ENTRA}/authorization-override", json={"is_override_active": False, "override_role": "admin"}),
    case("464-override-on", "PUT", f"/api/users/{U_ENTRA}/authorization-override", json={"is_override_active": True, "override_role": " Operator "}),
    case("465-override-off", "PUT", f"/api/users/{U_ENTRA}/authorization-override", json={"is_override_active": False}),
    case("466-users-list-after-override", "GET", "/api/users"),
    case("467-override-missing", "PUT", f"/api/users/{MISSING}/authorization-override", json={"is_override_active": False}),
    # Entra binding.
    case("468-entra-binding-reset", "DELETE", f"/api/users/{U_ENTRA}/entra-binding"),
    case("469-entra-binding-missing", "DELETE", f"/api/users/{MISSING}/entra-binding"),
    # Roles.
    case("470-role-create-no-key", "POST", "/api/roles", json={"name": "x"}),
    case("471-role-create-duplicate", "POST", "/api/roles", json={"key": " Admin "}),
    case("472-role-create-unknown-perm", "POST", "/api/roles", json={"key": "r-bad", "permissions": ["x:y", "dashboard:read", "a:b"]}),
    case("473-role-create", "POST", "/api/roles", json={"key": " R-New ", "name": " New role ", "description": "  ", "permissions": ["user:read", "dashboard:read", "dashboard:read"]}),
    case("474-role-create-viewer-denied", "POST", "/api/roles", "viewer", json={"key": "r-x"}),
    case("475-role-update-builtin", "PATCH", "/api/roles/{rid:admin}", json={"name": "x"}),
    case("476-role-update-missing", "PATCH", f"/api/roles/{MISSING}", json={"name": "x"}),
    case("477-role-update-unknown-perm", "PATCH", f"/api/roles/{R_EDIT}", json={"name": "lost", "permissions": ["nope"]}),
    case("478-role-update", "PATCH", f"/api/roles/{R_EDIT}", json={"name": "", "description": " Edited ", "permissions": ["history:read", "user:manage"]}),
    case("479-role-update-last-manager", "PATCH", f"/api/roles/{R_MGR}", json={"permissions": []}),
    case("480-role-delete-builtin", "DELETE", "/api/roles/{rid:viewer}"),
    case("481-role-delete-held", "DELETE", f"/api/roles/{R_HELD}"),
    case("482-role-delete", "DELETE", f"/api/roles/{R_EDIT}"),
    case("483-role-delete-missing", "DELETE", f"/api/roles/{MISSING}"),
    case("484-roles-list-after", "GET", "/api/roles"),
    # Entra settings.
    case("485-entra-settings-missing", "POST", "/api/entra/settings", json={"viewer_app_role": "V"}),
    case("486-entra-settings-same", "POST", "/api/entra/settings", json={"viewer_app_role": "V", "operator_app_role": " V "}),
    case("487-entra-settings", "POST", "/api/entra/settings", json={"auto_provision": "yes", "viewer_app_role": " App.Viewer ", "operator_app_role": "App.Operator"}),
    case("488-identity-after-settings", "GET", "/settings/identity"),
    case("489-entra-settings-operator-denied", "POST", "/api/entra/settings", "operator", json={"viewer_app_role": "a", "operator_app_role": "b"}),
    # Destructive, last.
    case("490-delete-self", "DELETE", f"/api/users/{ADMIN}"),
    case("491-delete-missing", "DELETE", f"/api/users/{MISSING}"),
    case("492-delete", "DELETE", f"/api/users/{U_DELETE}"),
    case("493-disable", "PATCH", f"/api/users/{U_DISABLE}", json={"is_active": False}),
    case("494-patch-disabled-again", "PATCH", f"/api/users/{U_DISABLE}", json={"upn": "d@x"}),
    case("495-delete-viewer-denied", "DELETE", f"/api/users/{U_DISABLE}", "viewer"),
    case("496-users-list-final", "GET", "/api/users"),
]
