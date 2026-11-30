"""Sign-in, account and sign-out cases (040-099 and 990-998: sign-out runs last)."""

CASES = [
    {"name": "040-login-wrong-password", "method": "POST", "path": "/login", "form": {"username": "operator", "password": "nope"}, "as": "anon"},
    {"name": "041-login-unknown-user", "method": "POST", "path": "/login", "form": {"username": "ghost", "password": "x"}, "as": "anon"},
    {"name": "042-login-no-csrf", "method": "POST", "path": "/login", "form": {"username": "operator", "password": "harness-operator-pass"}},
    {"name": "043-account-settings", "method": "GET", "path": "/settings/account", "as": "admin"},
    {"name": "044-password-wrong-current", "method": "POST", "path": "/settings/account/password", "as": "operator",
     "form": {"current_password": "bad", "new_password": "longenough1", "confirm_password": "longenough1"}},
    {"name": "045-password-too-short", "method": "POST", "path": "/settings/account/password", "as": "operator",
     "form": {"current_password": "harness-operator-pass", "new_password": "short", "confirm_password": "short"}},
    {"name": "046-password-mismatch", "method": "POST", "path": "/settings/account/password", "as": "operator",
     "form": {"current_password": "harness-operator-pass", "new_password": "longenough1", "confirm_password": "longenough2"}},
    {"name": "047-2fa-disable-wrong-password", "method": "POST", "path": "/settings/2fa/disable", "as": "operator", "form": {"current_password": "bad"}},
    {"name": "048-revoke-own-unknown-session", "method": "POST", "path": "/settings/account/sessions/nope/revoke", "as": "operator"},
    {"name": "049-account-settings-anon", "method": "GET", "path": "/settings/account"},
    {"name": "050-logout-get-not-allowed", "method": "GET", "path": "/logout"},
    {"name": "051-account-settings-json-anon", "method": "GET", "path": "/settings/account", "headers": {"Accept": "application/json"}},
    {"name": "052-login-success", "method": "POST", "path": "/login", "as": "anon", "form": {"username": "operator", "password": "harness-operator-pass"}},
    {"name": "990-logout-viewer", "method": "POST", "path": "/logout", "as": "viewer"},
    {"name": "991-after-logout-viewer", "method": "GET", "path": "/api/stats", "as": "viewer"},
]
