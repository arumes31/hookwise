"""Delivery history, replay, saved searches and audit log cases (300-399; delete-all runs last)."""

A = "cfg-alpha-0000000000000000000000000000000000000000000000000001"


def L(n: int) -> str:
    """Fixed WebhookLog ids from seed.py (seed_history)."""
    return f"00000000-0000-4000-8000-000000000{n}"


SECRET, BADJSON, DLQ, PROCESSED, C_FAILED, C_DLQ, BULK, SINGLE = (L(n) for n in range(301, 309))
SAVED = L(391)
JSON_ACCEPT = {"Accept": "application/json"}

CASES = [
    # /history page and its partial
    {"name": "300-history-admin", "method": "GET", "path": "/history", "as": "admin"},
    {"name": "301-history-viewer", "method": "GET", "path": "/history", "as": "viewer"},
    {"name": "302-history-anon", "method": "GET", "path": "/history"},
    {"name": "303-history-filters", "method": "GET", "path": f"/history?status=failed&endpoint_id={A}&search=req", "as": "operator"},
    {"name": "304-history-partial", "method": "GET", "path": "/history?partial=true&status=dlq", "as": "admin"},
    {"name": "305-history-hx", "method": "GET", "path": "/history?search=hist", "as": "admin", "headers": {"HX-Request": "true"}},
    {"name": "306-history-hx-partial", "method": "GET", "path": "/history?partial=true", "as": "viewer", "headers": {"HX-Request": "true"}},
    {"name": "307-history-bad-status", "method": "GET", "path": "/history?status=bogus", "as": "admin"},
    {"name": "308-history-bad-date", "method": "GET", "path": "/history?date_from=notadate", "as": "admin"},
    {"name": "309-history-bad-month", "method": "GET", "path": "/history?date_to=2026-13-01", "as": "admin"},
    {"name": "310-history-date-range", "method": "GET", "path": "/history?date_from=2020-01-01&date_to=2099-12-31T10:00Z&source_ip=198.51", "as": "admin"},
    {"name": "311-history-bad-ticket", "method": "GET", "path": "/history?ticket=abc&status=failed", "as": "admin"},
    {"name": "312-history-ticket", "method": "GET", "path": "/history?ticket=2001", "as": "admin"},
    {"name": "313-history-page2", "method": "GET", "path": "/history?page=2&search=x%20y", "as": "admin"},
    {"name": "314-history-page-junk", "method": "GET", "path": "/history?page=abc", "as": "admin"},
    {"name": "315-history-page-zero", "method": "GET", "path": "/history?page=0&dlq_only=yes", "as": "admin"},
    {"name": "316-history-bad-processing", "method": "GET", "path": "/history?min_processing=x", "as": "admin"},
    {"name": "317-history-http-status", "method": "GET", "path": "/history?http_status=502&min_processing=1&max_retry=3", "as": "admin"},
    {"name": "318-history-bad-http-status", "method": "GET", "path": "/history?http_status=99", "as": "admin"},
    {"name": "319-history-json-anon", "method": "GET", "path": "/history", "headers": JSON_ACCEPT},
    {"name": "320-history-bad-day", "method": "GET", "path": "/history?date_from=2026-02-30", "as": "admin"},
    {"name": "321-history-bad-retry", "method": "GET", "path": "/history?min_retry=1.5", "as": "admin"},
    # /api/history/advanced
    {"name": "322-advanced-admin", "method": "GET", "path": "/api/history/advanced", "as": "admin"},
    {"name": "323-advanced-page2", "method": "GET", "path": "/api/history/advanced?per_page=2&page=2", "as": "viewer"},
    {"name": "324-advanced-no-total", "method": "GET", "path": "/api/history/advanced?include_total=FALSE&per_page=500&page=-3", "as": "admin"},
    {"name": "325-advanced-bad-filter", "method": "GET", "path": "/api/history/advanced?status=nope", "as": "admin"},
    {"name": "326-advanced-anon", "method": "GET", "path": "/api/history/advanced"},
    {"name": "327-advanced-filters", "method": "GET", "path": "/api/history/advanced?min_retry=1&max_retry=5&error_type=CW&request_id=hist&max_processing=2.0", "as": "operator"},
    {"name": "328-advanced-page-junk", "method": "GET", "path": "/api/history/advanced?page=x&per_page=y&date_from=2020-01-01", "as": "admin"},
    # diagnostics and operations
    {"name": "329-diagnostics-secret", "method": "GET", "path": f"/api/history/{SECRET}/diagnostics", "as": "admin"},
    {"name": "330-diagnostics-badjson", "method": "GET", "path": f"/api/history/{BADJSON}/diagnostics", "as": "viewer"},
    {"name": "331-diagnostics-404", "method": "GET", "path": "/api/history/nope/diagnostics", "as": "admin"},
    {"name": "332-diagnostics-anon", "method": "GET", "path": f"/api/history/{SECRET}/diagnostics"},
    {"name": "333-operations-admin", "method": "GET", "path": "/api/history/operations", "as": "admin"},
    {"name": "334-operations-viewer", "method": "GET", "path": "/api/history/operations", "as": "viewer"},
    # saved searches (own data)
    {"name": "335-saved-get-operator", "method": "GET", "path": "/api/history/saved-searches", "as": "operator"},
    {"name": "336-saved-create", "method": "POST", "path": "/api/history/saved-searches", "as": "admin",
     "json": {"name": "  DLQ alpha  ", "filters": {"status": "dlq", "endpoint_id": A, "min_retry": 1, "dlq_only": True, "max_processing": 2.5}}},
    {"name": "337-saved-bad-name", "method": "POST", "path": "/api/history/saved-searches", "as": "admin", "json": {"name": "   ", "filters": {}}},
    {"name": "338-saved-bad-key", "method": "POST", "path": "/api/history/saved-searches", "as": "admin", "json": {"name": "x", "filters": {"evil": 1}}},
    {"name": "339-saved-bad-value", "method": "POST", "path": "/api/history/saved-searches", "as": "admin", "json": {"name": "x", "filters": {"search": "y" * 201}}},
    {"name": "340-saved-null-value", "method": "POST", "path": "/api/history/saved-searches", "as": "admin", "json": {"name": "x", "filters": {"search": None}}},
    {"name": "341-saved-list-body", "method": "POST", "path": "/api/history/saved-searches", "as": "admin", "json": ["x"]},
    {"name": "342-saved-viewer-create", "method": "POST", "path": "/api/history/saved-searches", "as": "viewer", "json": {"name": 42}},
    {"name": "343-saved-get-admin", "method": "GET", "path": "/api/history/saved-searches", "as": "admin"},
    {"name": "344-saved-no-json", "method": "POST", "path": "/api/history/saved-searches", "as": "admin", "form": {"name": "x"}},
    {"name": "345-saved-delete-foreign", "method": "DELETE", "path": f"/api/history/saved-searches/{SAVED}", "as": "admin"},
    {"name": "346-saved-delete-own", "method": "DELETE", "path": f"/api/history/saved-searches/{SAVED}", "as": "operator"},
    {"name": "347-saved-anon", "method": "GET", "path": "/api/history/saved-searches"},
    # audit log
    {"name": "348-audit-admin", "method": "GET", "path": "/audit", "as": "admin"},
    {"name": "349-audit-viewer-denied", "method": "GET", "path": "/audit", "as": "viewer"},
    {"name": "350-audit-operator-page2", "method": "GET", "path": "/audit?page=2", "as": "operator"},
    {"name": "351-audit-anon", "method": "GET", "path": "/audit"},
    {"name": "352-audit-hx", "method": "GET", "path": "/audit?page=junk", "as": "admin", "headers": {"HX-Request": "true"}},
    # retry now
    {"name": "353-retry-viewer", "method": "POST", "path": f"/api/history/{SECRET}/retry", "as": "viewer"},
    {"name": "354-retry-processed", "method": "POST", "path": f"/api/history/{PROCESSED}/retry", "as": "operator"},
    {"name": "355-retry-badjson", "method": "POST", "path": f"/api/history/{BADJSON}/retry", "as": "operator"},
    {"name": "356-retry-404", "method": "POST", "path": "/api/history/nope/retry", "as": "operator"},
    {"name": "357-retry-paused", "method": "POST", "path": f"/api/history/{C_FAILED}/retry", "as": "admin"},
    {"name": "358-retry-ok", "method": "POST", "path": f"/api/history/{SECRET}/retry", "as": "operator"},
    {"name": "359-retry-already-queued", "method": "POST", "path": f"/api/history/{SECRET}/retry", "as": "admin"},
    {"name": "360-retry-anon", "method": "POST", "path": f"/api/history/{SECRET}/retry"},
    # replay with edits
    {"name": "361-edits-ok", "method": "POST", "path": f"/api/history/{PROCESSED}/replay-edits", "as": "operator",
     "json": {"payload": {"monitor": {"name": "edited", "token": "t"}, "n": 1.0, "u": "ü"}}},
    {"name": "362-edits-not-object", "method": "POST", "path": f"/api/history/{PROCESSED}/replay-edits", "as": "operator", "json": {"payload": "x"}},
    {"name": "363-edits-too-large", "method": "POST", "path": f"/api/history/{PROCESSED}/replay-edits", "as": "admin",
     "json": {"payload": {"blob": "z" * 270000}}},
    {"name": "364-edits-paused", "method": "POST", "path": f"/api/history/{C_FAILED}/replay-edits", "as": "admin", "json": {"payload": [1, 2]}},
    {"name": "365-edits-no-csrf", "method": "POST", "path": f"/api/history/{PROCESSED}/replay-edits", "as": "admin", "csrf": False, "json": {"payload": {}}},
    {"name": "366-edits-404", "method": "POST", "path": "/api/history/nope/replay-edits", "as": "admin", "json": {"payload": {}}},
    {"name": "367-edits-list-payload", "method": "POST", "path": f"/api/history/{BADJSON}/replay-edits", "as": "admin", "json": {"payload": [{"a": 1}]}},
    # dead-letter replay
    {"name": "368-dlq-mixed", "method": "POST", "path": "/api/history/dlq/replay", "as": "operator", "json": {"ids": ["zz-missing", C_DLQ, DLQ, "aa-missing"]}},
    {"name": "369-dlq-empty", "method": "POST", "path": "/api/history/dlq/replay", "as": "operator", "json": {"ids": []}},
    {"name": "370-dlq-none-queued", "method": "POST", "path": "/api/history/dlq/replay", "as": "operator", "json": {"ids": ["missing", C_DLQ]}},
    {"name": "371-dlq-viewer", "method": "POST", "path": "/api/history/dlq/replay", "as": "viewer", "json": {"ids": [DLQ]}},
    {"name": "372-dlq-bad-type", "method": "POST", "path": "/api/history/dlq/replay", "as": "admin", "json": {"ids": [1]}},
    # resend (replay_webhook, both rules)
    {"name": "373-replay-history-rule", "method": "POST", "path": f"/history/replay/{PROCESSED}", "as": "admin"},
    {"name": "374-replay-api-rule", "method": "POST", "path": f"/api/logs/{SECRET}/replay", "as": "operator"},
    {"name": "375-replay-paused", "method": "POST", "path": f"/history/replay/{C_FAILED}", "as": "admin"},
    {"name": "376-replay-badjson", "method": "POST", "path": f"/history/replay/{BADJSON}", "as": "admin"},
    {"name": "377-replay-404", "method": "POST", "path": "/api/logs/nope/replay", "as": "admin"},
    {"name": "378-replay-viewer", "method": "POST", "path": f"/history/replay/{PROCESSED}", "as": "viewer"},
    {"name": "379-replay-anon", "method": "POST", "path": f"/api/logs/{PROCESSED}/replay"},
    # deletes
    {"name": "380-bulk-empty", "method": "POST", "path": "/history/bulk-delete", "as": "admin", "json": {"ids": []}},
    {"name": "381-bulk-form", "method": "POST", "path": "/history/bulk-delete", "as": "admin", "form": {"ids": "x"}},
    {"name": "382-bulk-malformed", "method": "POST", "path": "/history/bulk-delete", "as": "admin", "body": "{nope",
     "headers": {"Content-Type": "application/json"}},
    {"name": "383-bulk-operator", "method": "POST", "path": "/history/bulk-delete", "as": "operator", "json": {"ids": [BULK]}},
    {"name": "384-bulk-ok", "method": "POST", "path": "/history/bulk-delete", "as": "admin", "json": {"ids": [BULK, "unknown-id"]}},
    {"name": "385-bulk-int-ids", "method": "POST", "path": "/history/bulk-delete", "as": "admin", "json": {"ids": [5]}},
    {"name": "386-delete-operator", "method": "POST", "path": f"/history/delete/{SINGLE}", "as": "operator"},
    {"name": "387-delete-404", "method": "POST", "path": "/history/delete/nope", "as": "admin"},
    {"name": "388-delete-ok", "method": "POST", "path": f"/history/delete/{SINGLE}", "as": "admin"},
    {"name": "389-history-after-deletes", "method": "GET", "path": "/history?partial=true", "as": "admin"},
    {"name": "390-delete-all-viewer", "method": "POST", "path": "/history/delete-all", "as": "viewer"},
    {"name": "391-delete-all-no-csrf", "method": "POST", "path": "/history/delete-all", "as": "admin", "csrf": False},
    {"name": "398-delete-all", "method": "POST", "path": "/history/delete-all", "as": "admin"},
    {"name": "399-history-empty", "method": "GET", "path": "/history", "as": "admin"},
]
