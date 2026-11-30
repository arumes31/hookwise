"""Dashboard cases: pages, dashboard/activity/summary APIs, stats, metrics, health, static files (100-199).

Mutating cases undo themselves (PATCH then DELETE, PUT then DELETE), so later modules see the seed.
Static-file headers depend on the checkout (mtime, content hash); they are computed here, in the
toolbox, from the same files both apps serve.
"""

import hashlib
import os
import zlib
from email.utils import formatdate
from pathlib import Path

A = "cfg-alpha-0000000000000000000000000000000000000000000000000001"
B = "cfg-bravo-0000000000000000000000000000000000000000000000000002"
C = "cfg-charlie-000000000000000000000000000000000000000000000000003"
LOG = "00000000-0000-4000-8000-000000000101"
ROOT = Path(__file__).resolve().parents[3]


def _asset(rel: str) -> tuple[str, str, str]:
    """(content version, werkzeug ETag, Last-Modified) of static/<rel> as Flask serves it."""
    path = os.path.join(str(ROOT), "hookwise", "..", "static", rel)  # Flask's static_folder is hookwise/../static
    st = os.stat(path)
    version = hashlib.sha256(Path(path).read_bytes()).hexdigest()[:12]
    etag = f'"{st.st_mtime}-{st.st_size}-{zlib.adler32(path.encode()) & 0xFFFFFFFF}"'
    return version, etag, formatdate(st.st_mtime, usegmt=True)


CSS_V, CSS_ETAG, CSS_DATE = _asset("css/style.css")
JS_V, _, _ = _asset("js/dashboard.js")

CASES = [
    # Pages (010-index-admin lives in core.py)
    {"name": "100-index-operator", "method": "GET", "path": "/", "as": "operator"},
    {"name": "101-index-viewer", "method": "GET", "path": "/", "as": "viewer"},
    {"name": "102-index-htmx-partial", "method": "GET", "path": "/", "as": "admin", "headers": {"HX-Request": "true"}},
    {"name": "103-webhooks-admin", "method": "GET", "path": "/webhooks", "as": "admin"},
    {"name": "104-webhooks-viewer", "method": "GET", "path": "/webhooks?partial=true", "as": "viewer"},
    {"name": "105-webhooks-anon", "method": "GET", "path": "/webhooks"},
    {"name": "106-webhook-detail-redirect", "method": "GET", "path": f"/webhooks/{C}", "as": "operator"},
    {"name": "107-webhook-detail-missing", "method": "GET", "path": "/webhooks/nope", "as": "admin"},
    {"name": "108-detail-json-charlie", "method": "GET", "path": f"/api/webhooks/{C}/detail", "as": "viewer"},
    {"name": "109-detail-json-missing", "method": "GET", "path": "/api/webhooks/nope/detail", "as": "admin"},
    {"name": "110-detail-json-empty", "method": "GET", "path": f"/api/webhooks/{B}/detail", "as": "admin"},
    {"name": "111-detail-json-anon", "method": "GET", "path": f"/api/webhooks/{A}/detail"},
    {"name": "112-favicon", "method": "GET", "path": "/favicon.ico"},
    {"name": "113-favicon-admin", "method": "GET", "path": "/favicon.ico", "as": "admin"},
    # Dashboard overview / analytics
    {"name": "115-overview-admin", "method": "GET", "path": "/api/dashboard/overview", "as": "admin"},
    {"name": "116-overview-7d-viewer", "method": "GET", "path": "/api/dashboard/overview?range=7d", "as": "viewer"},
    {"name": "117-overview-bad-range", "method": "GET", "path": "/api/dashboard/overview?range=1y", "as": "admin"},
    {"name": "118-overview-custom", "method": "GET", "path": "/api/dashboard/overview?range=custom&from=2026-01-01T00:00:00Z&to=2026-01-31T12:00:00%2B02:00", "as": "operator"},
    {"name": "119-overview-custom-reversed", "method": "GET", "path": "/api/dashboard/overview?range=custom&from=2026-02-01&to=2026-01-01", "as": "admin"},
    {"name": "120-overview-custom-missing", "method": "GET", "path": "/api/dashboard/overview?range=custom&from=2026-01-01", "as": "admin"},
    {"name": "121-overview-anon", "method": "GET", "path": "/api/dashboard/overview"},
    {"name": "122-analytics-admin", "method": "GET", "path": "/api/dashboard/analytics", "as": "admin"},
    {"name": "123-analytics-30d-berlin", "method": "GET", "path": "/api/dashboard/analytics?range=30d&timezone=Europe/Berlin", "as": "viewer"},
    {"name": "124-analytics-bad-tz", "method": "GET", "path": "/api/dashboard/analytics?timezone=Mars/Base", "as": "admin"},
    {"name": "125-analytics-90d-tokyo", "method": "GET", "path": "/api/dashboard/analytics?range=90d&timezone=Asia/Tokyo", "as": "operator"},
    {"name": "126-analytics-bad-range", "method": "GET", "path": "/api/dashboard/analytics?range=custom", "as": "admin"},
    # Preferences (PATCH ... DELETE restores the seed)
    {"name": "130-prefs-get-default", "method": "GET", "path": "/api/dashboard/preferences", "as": "admin"},
    {"name": "131-prefs-patch", "method": "PATCH", "path": "/api/dashboard/preferences", "as": "admin",
     "json": {"layout": ["total_events", "success_rate"], "hidden": ["stale_endpoints"], "compact": 1, "interval": 60,
              "timezone": "Europe/Vienna", "activity_buffer_size": 500, "browser_notifications_enabled": True}},
    {"name": "132-prefs-get-saved", "method": "GET", "path": "/api/dashboard/preferences", "as": "admin"},
    {"name": "133-prefs-patch-update", "method": "PATCH", "path": "/api/dashboard/preferences", "as": "admin",
     "json": {"layout": [], "interval": 0, "sound_notifications_enabled": "yes"}},
    {"name": "134-prefs-bad-layout", "method": "PATCH", "path": "/api/dashboard/preferences", "as": "admin", "json": {"layout": ["nope"]}},
    {"name": "135-prefs-dup-layout", "method": "PATCH", "path": "/api/dashboard/preferences", "as": "admin", "json": {"layout": ["total_events", "total_events"]}},
    {"name": "136-prefs-bad-hidden", "method": "PATCH", "path": "/api/dashboard/preferences", "as": "admin", "json": {"hidden": "total_events"}},
    {"name": "137-prefs-bad-interval", "method": "PATCH", "path": "/api/dashboard/preferences", "as": "admin", "json": {"interval": 45}},
    {"name": "138-prefs-bad-tz", "method": "PATCH", "path": "/api/dashboard/preferences", "as": "admin", "json": {"timezone": "Nowhere/City"}},
    {"name": "139-prefs-no-json", "method": "PATCH", "path": "/api/dashboard/preferences", "as": "viewer", "body": "not json"},
    {"name": "140-prefs-no-csrf", "method": "PATCH", "path": "/api/dashboard/preferences", "as": "admin", "csrf": False, "json": {}},
    {"name": "141-prefs-delete", "method": "DELETE", "path": "/api/dashboard/preferences", "as": "admin"},
    {"name": "142-prefs-delete-viewer", "method": "DELETE", "path": "/api/dashboard/preferences", "as": "viewer"},
    {"name": "143-prefs-anon", "method": "GET", "path": "/api/dashboard/preferences"},
    # Activity stream / history / annotations (PUT ... DELETE restores the seed)
    {"name": "145-activity-stream-admin", "method": "GET", "path": "/api/activity/stream", "as": "admin"},
    {"name": "146-activity-stream-failed", "method": "GET", "path": "/api/activity/stream?status=failed&limit=1", "as": "viewer"},
    {"name": "147-activity-stream-filters", "method": "GET", "path": f"/api/activity/stream?severity=success&action=close&board=Ops%20Board&endpoint_id={C}", "as": "operator"},
    {"name": "148-activity-stream-bad-limit", "method": "GET", "path": "/api/activity/stream?limit=abc&severity=failure&status=bogus", "as": "admin"},
    {"name": "149-activity-stream-limit-0", "method": "GET", "path": "/api/activity/stream?limit=0", "as": "admin"},
    {"name": "150-activity-history-admin", "method": "GET", "path": "/api/activity/history", "as": "admin"},
    {"name": "151-activity-history-viewer", "method": "GET", "path": "/api/activity/history", "as": "viewer"},
    {"name": "152-activity-history-anon", "method": "GET", "path": "/api/activity/history"},
    {"name": "153-annotation-put", "method": "PUT", "path": f"/api/activity/events/{LOG}/annotation", "as": "admin",
     "json": {"text": "  checked with ünicode  ", "is_pinned": True}},
    {"name": "154-activity-stream-annotated", "method": "GET", "path": "/api/activity/stream?limit=3", "as": "admin"},
    {"name": "155-annotation-update", "method": "PUT", "path": f"/api/activity/events/{LOG}/annotation", "as": "admin", "json": {"text": 42}},
    {"name": "156-annotation-bad-pinned", "method": "PUT", "path": f"/api/activity/events/{LOG}/annotation", "as": "admin", "json": {"is_pinned": "yes"}},
    {"name": "157-annotation-too-long", "method": "PUT", "path": f"/api/activity/events/{LOG}/annotation", "as": "admin", "json": {"text": "x" * 281}},
    {"name": "158-annotation-delete", "method": "DELETE", "path": f"/api/activity/events/{LOG}/annotation", "as": "admin"},
    {"name": "159-annotation-empty", "method": "PUT", "path": f"/api/activity/events/{LOG}/annotation", "as": "viewer", "json": {}},
    {"name": "160-annotation-missing-log", "method": "PUT", "path": "/api/activity/events/nope/annotation", "as": "admin", "json": {"text": "x"}},
    {"name": "161-annotation-pinned-only", "method": "PUT", "path": f"/api/activity/events/{LOG}/annotation", "as": "viewer", "json": {"is_pinned": True}},
    {"name": "162-annotation-delete-viewer", "method": "DELETE", "path": f"/api/activity/events/{LOG}/annotation", "as": "viewer"},
    # Endpoint summary
    {"name": "165-summary-admin", "method": "GET", "path": "/api/endpoints/summary", "as": "admin"},
    {"name": "166-summary-last4", "method": "GET", "path": "/api/endpoints/summary?token_suffix=0003", "as": "viewer"},
    {"name": "167-summary-full-token-operator", "method": "GET", "path": "/api/endpoints/summary?token_suffix=charlie-bearer-token-0003", "as": "operator"},
    {"name": "168-summary-full-token-viewer", "method": "GET", "path": "/api/endpoints/summary?token_suffix=charlie-bearer-token-0003", "as": "viewer"},
    {"name": "169-summary-wrong-token", "method": "GET", "path": "/api/endpoints/summary?token_suffix=xxxx-token-0003", "as": "admin"},
    {"name": "170-summary-bad-suffix", "method": "GET", "path": "/api/endpoints/summary?token_suffix=ab", "as": "admin"},
    # Stats
    {"name": "172-stats-admin", "method": "GET", "path": "/api/stats", "as": "admin"},
    {"name": "173-stats-history-daily", "method": "GET", "path": "/api/stats/history", "as": "viewer"},
    {"name": "174-stats-history-weekly", "method": "GET", "path": "/api/stats/history?period=weekly", "as": "admin"},
    {"name": "175-stats-history-monthly", "method": "GET", "path": "/api/stats/history?period=monthly", "as": "operator"},
    {"name": "176-stats-history-anon", "method": "GET", "path": "/api/stats/history"},
    # Metrics and health
    {"name": "178-metrics-admin", "method": "GET", "path": "/metrics", "as": "admin"},
    {"name": "179-metrics-anon", "method": "GET", "path": "/metrics"},
    {"name": "180-health-services-admin", "method": "GET", "path": "/health/services", "as": "admin"},
    {"name": "181-health-services-viewer", "method": "GET", "path": "/health/services", "as": "viewer"},
    {"name": "182-health-services-anon", "method": "GET", "path": "/health/services"},
    {"name": "183-health-llm-admin", "method": "GET", "path": "/health/llm", "as": "admin"},
    {"name": "184-api-health-llm-operator", "method": "GET", "path": "/api/health/llm", "as": "operator"},
    {"name": "185-health-llm-anon", "method": "GET", "path": "/health/llm"},
    # Static files
    {"name": "187-static-versioned", "method": "GET", "path": f"/static/css/style.css?v={CSS_V}"},
    {"name": "188-static-unversioned", "method": "GET", "path": "/static/css/style.css"},
    {"name": "189-static-stale-version", "method": "GET", "path": "/static/js/dashboard.js?v=000000000000", "as": "viewer"},
    {"name": "190-static-if-none-match", "method": "GET", "path": f"/static/css/style.css?v={CSS_V}", "headers": {"If-None-Match": CSS_ETAG}},
    {"name": "191-static-if-modified-since", "method": "GET", "path": "/static/css/style.css", "headers": {"If-Modified-Since": CSS_DATE}},
    {"name": "192-static-range", "method": "GET", "path": f"/static/js/dashboard.js?v={JS_V}", "headers": {"Range": "bytes=0-99"}},
    {"name": "193-static-range-suffix", "method": "GET", "path": "/static/css/style.css", "headers": {"Range": "bytes=-16"}},
    {"name": "194-static-range-unsatisfiable", "method": "GET", "path": "/static/css/style.css", "headers": {"Range": "bytes=99999999-"}},
    {"name": "195-static-missing", "method": "GET", "path": "/static/css/missing.css"},
    {"name": "196-static-svg", "method": "GET", "path": "/static/img/favicon.svg"},
    {"name": "197-static-font", "method": "GET", "path": "/static/fonts/geist-latin.woff2"},
    {"name": "198-static-png-etag-miss", "method": "GET", "path": "/static/img/logo.png", "headers": {"If-None-Match": '"other"'}},
    {"name": "199-static-dir", "method": "GET", "path": "/static/css"},
]
