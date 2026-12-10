"""The MCP endpoint against the real stack: a token from the account page, both protocol eras.

Runs only when the integration stack is up and HOOKWISE_IT_BASE_URL points at it;
see tests/integration/README.md.
"""

import json
import re
import urllib.error
import urllib.parse
import urllib.request
from typing import Any

import pytest

from .stack import BASE_URL, http_session, requires_stack, seed_local_users

pytestmark = requires_stack

PASSWORD = "Integration-Only-Mcp-2026"
MODERN = "2026-07-28"
META = "io.modelcontextprotocol/"


def _post(body: Any, token: str | None = None, headers: dict[str, str] | None = None) -> tuple[int, Any, Any]:
    """POST one JSON-RPC message to /mcp; returns status, decoded body (None if empty) and headers."""
    request = urllib.request.Request(f"{BASE_URL}/mcp", data=json.dumps(body).encode(), method="POST")
    request.add_header("Content-Type", "application/json")
    request.add_header("Accept", "application/json, text/event-stream")
    if token:
        request.add_header("Authorization", f"Bearer {token}")
    for name, value in (headers or {}).items():
        request.add_header(name, value)
    try:
        with urllib.request.urlopen(request, timeout=30) as response:
            status, raw, sent = response.status, response.read(), response.headers
    except urllib.error.HTTPError as error:
        status, raw, sent = error.code, error.read(), error.headers
    return status, (json.loads(raw) if raw.strip() else None), sent


def _modern(method: str, token: str, params: dict[str, Any] | None = None, **headers: str) -> tuple[int, Any]:
    """A revision 2026-07-28 request with its `_meta` and mirrored headers."""
    params = dict(params or {})
    params["_meta"] = {f"{META}protocolVersion": MODERN, f"{META}clientCapabilities": {}}
    mirrored = {"MCP-Protocol-Version": MODERN, "Mcp-Method": method}
    if method == "tools/call":
        mirrored["Mcp-Name"] = params["name"]
    mirrored.update(headers)
    status, body, _ = _post({"jsonrpc": "2.0", "id": 1, "method": method, "params": params}, token, mirrored)
    return status, body


def _csrf(page: str) -> str:
    token = re.search(r'name="csrf_token" value="([^"]+)"', page)
    assert token, "page has no csrf_token"
    return token.group(1)


@pytest.fixture(scope="module")
def viewer() -> tuple[urllib.request.OpenerDirector, str]:
    """A signed-in viewer and an API token created on its account page."""
    username = seed_local_users(PASSWORD, ("viewer",))["viewer"]
    opener = http_session(username, PASSWORD)
    with opener.open(f"{BASE_URL}/settings/account", timeout=10) as response:
        page = response.read().decode()
    assert "API tokens" in page, "the account page offers no API tokens (MCP_ENABLED?)"
    form = urllib.parse.urlencode({"csrf_token": _csrf(page), "name": "integration", "days": "30"})
    with opener.open(f"{BASE_URL}/settings/account/tokens", data=form.encode(), timeout=10) as response:
        created = response.read().decode()
    token = re.search(r'value="(hw_[A-Za-z0-9_-]+)"', created)
    assert token, "the new token is not shown"
    return opener, token.group(1)


def test_a_token_is_required() -> None:
    status, _, headers = _post({"jsonrpc": "2.0", "id": 1, "method": "tools/list"})
    assert status == 401
    assert headers["WWW-Authenticate"].startswith("Bearer")
    assert _post({"jsonrpc": "2.0", "id": 1, "method": "tools/list"}, "hw_not-a-token")[0] == 401


def test_modern_protocol(viewer: tuple[Any, str]) -> None:
    """Discovery, the permission-filtered tool list, a tool call and the transport errors."""
    _, token = viewer
    status, body = _modern("server/discover", token)
    assert status == 200, body
    assert MODERN in body["result"]["supportedVersions"]
    assert body["result"]["capabilities"] == {"tools": {}}
    assert body["result"]["resultType"] == "complete"

    status, body = _modern("tools/list", token)
    names = {tool["name"] for tool in body["result"]["tools"]}
    assert {"search_history", "get_delivery_diagnostics", "list_endpoints", "get_stats"} <= names
    assert "list_audit_log" not in names, "a viewer has no audit:read"

    for name, key in (("get_stats", None), ("search_history", "items"), ("list_tenant_map", "mappings")):
        status, body = _modern("tools/call", token, {"name": name, "arguments": {}})
        assert status == 200, body
        assert body["result"]["isError"] is False, body
        data = json.loads(body["result"]["content"][0]["text"])
        assert key is None or key in data, data

    status, body = _modern("tools/call", token, {"name": "get_delivery_diagnostics", "arguments": {"log_id": "nope"}})
    assert body["result"]["isError"] is True, body

    status, body = _modern("tools/call", token, {"name": "list_audit_log", "arguments": {}})
    assert body["error"]["code"] == -32602, "a tool outside the caller's permissions is unknown"

    status, body = _modern("tools/list", token, **{"Mcp-Method": "tools/call"})
    assert (status, body["error"]["code"]) == (400, -32020)
    status, body = _modern("resources/list", token)
    assert (status, body["error"]["code"]) == (404, -32601)


def test_legacy_handshake(viewer: tuple[Any, str]) -> None:
    """Clients of the 2025 revisions initialize first and send no `_meta`."""
    _, token = viewer
    status, body, _ = _post(
        {"jsonrpc": "2.0", "id": 1, "method": "initialize", "params": {"protocolVersion": "2025-06-18"}}, token
    )
    assert status == 200, body
    assert body["result"]["protocolVersion"] == "2025-06-18"
    assert body["result"]["serverInfo"]["name"] == "hookwise"
    assert _post({"jsonrpc": "2.0", "method": "notifications/initialized"}, token)[:2] == (202, None)
    status, body, _ = _post(
        {"jsonrpc": "2.0", "id": 2, "method": "tools/call", "params": {"name": "list_endpoints"}},
        token,
        {"MCP-Protocol-Version": "2025-06-18"},
    )
    assert status == 200 and body["result"]["isError"] is False, body


def test_a_revoked_token_stops_working(viewer: tuple[Any, str]) -> None:
    opener, token = viewer
    with opener.open(f"{BASE_URL}/settings/account", timeout=10) as response:
        page = response.read().decode()
    action = re.search(r'action="(/settings/account/tokens/[^"/]+/revoke)"', page)
    assert action, "the account page lists no token to revoke"
    form = urllib.parse.urlencode({"csrf_token": _csrf(page)})
    opener.open(f"{BASE_URL}{action.group(1)}", data=form.encode(), timeout=10).close()
    assert _modern("tools/list", token)[0] == 401
