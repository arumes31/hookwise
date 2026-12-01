"""GUI_BASIC_AUTH=true: request-scoped Basic credentials and their failure limiter (5 per minute).

basic.sql disables u-disable. Valid, 2FA and disabled accounts come first: after five failures
even valid credentials get 429.
"""

import base64


def basic(user: str, password: str) -> dict:
    return {"Authorization": "Basic " + base64.b64encode(f"{user}:{password}".encode()).decode()}


OP = basic("operator", "harness-operator-pass")

CASES = [
    {"name": "b01-api-valid", "method": "GET", "path": "/api/stats", "headers": OP},
    {"name": "b02-page-valid", "method": "GET", "path": "/settings/account", "headers": OP},
    {"name": "b03-api-rbac-denied", "method": "GET", "path": "/api/users", "headers": OP},
    {"name": "b04-admin-valid", "method": "GET", "path": "/api/users", "headers": basic("admin", "harness-admin-pass")},
    {"name": "b05-post-without-csrf", "method": "DELETE", "path": "/api/dashboard/preferences", "headers": OP},
    {"name": "b06-2fa-user", "method": "GET", "path": "/api/stats", "headers": basic("u-local", "harness-target-pass")},
    {"name": "b07-disabled-user", "method": "GET", "path": "/api/stats", "headers": basic("u-disable", "harness-target-pass")},
    {"name": "b08-session-wins", "method": "GET", "path": "/api/stats", "as": "viewer", "headers": basic("viewer", "bad")},
    {"name": "b09-no-auth-api", "method": "GET", "path": "/api/stats"},
    {"name": "b10-no-auth-page", "method": "GET", "path": "/settings/account"},
    {"name": "b11-wrong-password", "method": "GET", "path": "/api/stats", "headers": basic("viewer", "bad")},
    {"name": "b12-unknown-user-page", "method": "GET", "path": "/settings/account", "headers": basic("ghost", "x")},
    {"name": "b13-empty-password", "method": "GET", "path": "/api/stats", "headers": basic("operator", "")},
    {"name": "b14-entra-user", "method": "GET", "path": "/api/stats", "headers": basic("u-entra", "harness-target-pass")},
    {"name": "b15-wrong-password-5", "method": "GET", "path": "/api/stats", "headers": basic("admin", "bad")},
    {"name": "b16-valid-after-5-failures", "method": "GET", "path": "/api/stats", "headers": OP},
    {"name": "b17-wrong-after-5-failures", "method": "GET", "path": "/settings/account", "headers": basic("viewer", "bad")},
    {"name": "b18-bearer-scheme-ignored", "method": "GET", "path": "/api/stats", "headers": {"Authorization": "Bearer x"}},
]
