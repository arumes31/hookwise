"""Endpoint management cases (200-299): forms, CRUD, tokens, archive, clone, import/export, bulk.

Only the endpoint fixtures C, D and E (seed.py ENDPOINT_IDS) are changed; A and B are read only,
so later modules see them as seeded.
"""

A = "cfg-alpha-0000000000000000000000000000000000000000000000000001"


def _cid(name: str, n: int) -> str:
    return f"cfg-{name}-".ljust(63, "0") + str(n)


C, D, E = _cid("ep-charlie", 3), _cid("ep-delta", 4), _cid("ep-echo", 5)
MISSING = "cfg-missing"
XHR = {"X-Requested-With": "XMLHttpRequest"}

FORM = {  # a complete, valid endpoint form as the editor posts it
    "name": "Foxtrot new", "customer_id_default": "ACME", "board": "Service Board", "status": "New", "close_status": "Closed",
    "ticket_type": "Incident", "subtype": "", "item": "", "priority": "Priority 3", "trigger_field": "", "open_value": "down",
    "close_value": "", "ticket_prefix": "Fox:", "description_template": "{{ msg }}", "summary_remove_strings": "[DOWN]",
    "json_mapping": '{"summary": "$.title"}', "routing_rules": "[]", "maintenance_windows": "", "trusted_ips": "10.0.0.0/8",
    "hmac_secret": "fox-hmac", "bearer_auth_enabled": "true", "ai_rca_enabled": "true", "ai_prompt_template": "Why?",
    "timeout_alerts_enabled": "true", "timeout_hours": " 48 ", "notify_failure_threshold": "3", "notify_window_minutes": "2",
    "rate_limit_per_minute": "1_000", "retry_enabled": "false", "retry_max_attempts": "99", "retry_base_delay_seconds": "x",
    "retry_max_delay_seconds": "", "tags": "prod, newtag, prod", "global_routing_enabled": "true",
}


def post(name, path, user="admin", **kw):
    return {"name": name, "method": "POST", "path": path, "as": user, **kw}


def get(name, path, user="admin", **kw):
    case = {"name": name, "method": "GET", "path": path, **kw}
    if user:
        case["as"] = user
    return case


CASES = [
    # Editor pages
    get("200-new-form-admin", "/endpoint/new"),
    get("201-new-form-viewer", "/endpoint/new", "viewer"),
    get("202-new-form-anon", "/endpoint/new", None),
    get("203-edit-form-tags-connector", f"/endpoint/edit/{C}"),
    get("204-edit-form-missing", f"/endpoint/edit/{MISSING}"),
    get("205-edit-form-operator", f"/endpoint/edit/{A}", "operator"),
    # new_endpoint validation and saves
    post("206-new-no-auth", "/endpoint/new", form={**FORM, "bearer_auth_enabled": "", "hmac_secret": ""}),
    post("207-new-stale-no-company", "/endpoint/new", form={**FORM, "customer_id_default": "  "}),
    post("208-new-stale-placeholder", "/endpoint/new", form={**FORM, "customer_id_default": "Your_Company_Id"}),
    post("209-new-bad-tags", "/endpoint/new", form={**FORM, "tags": "ok, bad!tag"}),
    post("210-new-happy", "/endpoint/new", form=FORM),
    post("211-new-draft-another", "/endpoint/new", "operator",
         form={"name": "Golf draft", "is_draft": "true", "create_another": "true", "allow_unauthenticated": "true",
               "connectwise_delivery_enabled": "false", "timeout_alerts_enabled": "true", "tags": "newtag"}),
    post("212-new-viewer", "/endpoint/new", "viewer", form=FORM),
    post("213-new-anon", "/endpoint/new", None, form=FORM),
    # edit_endpoint
    post("214-edit-no-auth", f"/endpoint/edit/{E}", form={**FORM, "name": "Charlie nope", "bearer_auth_enabled": "",
                                                           "hmac_secret": "", "allow_unauthenticated": ""} | {"x": "1"}),
    post("215-edit-bad-tags", f"/endpoint/edit/{C}", form={**FORM, "tags": ",".join(f"t{i}" for i in range(13))}),
    post("216-edit-happy", f"/endpoint/edit/{C}",
         form={**FORM, "name": "Charlie edited", "hmac_secret": "", "bearer_auth_enabled": "", "tags": "db, ops",
               "timeout_alerts_enabled": "", "timeout_hours": "500", "notify_failure_threshold": "0",
               "rate_limit_per_minute": "abc", "retry_base_delay_seconds": "10", "retry_max_delay_seconds": "5",
               "connectwise_delivery_enabled": "false"}),
    post("217-edit-missing", f"/endpoint/edit/{MISSING}", form=FORM),
    post("218-edit-viewer", f"/endpoint/edit/{C}", "viewer", form=FORM),
    get("219-edit-form-after-save", f"/endpoint/edit/{C}", "operator"),
    # toggle and pin
    post("220-toggle-archived", f"/endpoint/toggle/{D}"),
    post("221-toggle-missing", f"/endpoint/toggle/{MISSING}"),
    post("222-toggle-viewer", f"/endpoint/toggle/{E}", "viewer"),
    post("223-pin", f"/endpoint/toggle-pin/{E}", "operator"),
    post("224-unpin", f"/endpoint/toggle-pin/{E}"),
    post("225-pin-viewer", f"/endpoint/toggle-pin/{E}", "viewer"),
    post("226-pin-missing", f"/endpoint/toggle-pin/{MISSING}"),
    # reorder
    post("227-reorder-empty", "/endpoint/reorder", json={"order": []}),
    post("228-reorder-duplicates", "/endpoint/reorder", json={"order": [C, C]}),
    post("229-reorder-unknown", "/endpoint/reorder", json={"order": [C, MISSING]}),
    post("230-reorder-happy", "/endpoint/reorder", "operator", json={"order": [E, C, D]}),
    post("231-reorder-form-body", "/endpoint/reorder", form={"order": C}),
    post("232-reorder-bad-json", "/endpoint/reorder", body="{", headers={"Content-Type": "application/json"}),
    post("233-reorder-viewer", "/endpoint/reorder", "viewer", json={"order": [E]}),
    post("234-reorder-no-key", "/endpoint/reorder", json={"other": 1}),
    # token reveal and rotation
    get("235-token-first-reveal", f"/endpoint/token/{E}"),
    get("236-token-operator", f"/endpoint/token/{E}", "operator"),
    get("237-token-viewer", f"/endpoint/token/{E}", "viewer"),
    get("238-token-viewer-json", f"/endpoint/token/{E}", "viewer", headers={"Accept": "application/json"}),
    get("239-token-missing", f"/endpoint/token/{MISSING}"),
    get("240-token-anon", f"/endpoint/token/{E}", None),
    post("241-rotate-xhr", f"/endpoint/rotate-token/{E}", headers=XHR),
    post("242-rotate-json", f"/endpoint/rotate-token/{E}", "operator", json={}),
    post("243-rotate-redirect", f"/endpoint/rotate-token/{E}"),
    post("244-rotate-viewer", f"/endpoint/rotate-token/{E}", "viewer"),
    post("245-rotate-missing", f"/endpoint/rotate-token/{MISSING}"),
    # quick update
    post("246-quick-name", f"/endpoint/quick-update/{C}", json={"field": "name", "value": "  Charlie quick  "}),
    post("247-quick-name-empty", f"/endpoint/quick-update/{C}", json={"field": "name", "value": "   "}),
    post("248-quick-name-long", f"/endpoint/quick-update/{C}", json={"field": "name", "value": "x" * 101}),
    post("249-quick-bad-field", f"/endpoint/quick-update/{C}", json={"field": "hmac_secret", "value": "x"}),
    post("250-quick-board-null", f"/endpoint/quick-update/{C}", "operator", json={"field": "board", "value": None}),
    post("251-quick-same-value", f"/endpoint/quick-update/{C}", json={"field": "priority", "value": "Priority 3"}),
    post("252-quick-int-value", f"/endpoint/quick-update/{C}", json={"field": "status", "value": 5}),
    post("253-quick-form-body", f"/endpoint/quick-update/{C}", form={"field": "name"}),
    post("254-quick-missing", f"/endpoint/quick-update/{MISSING}", json={"field": "name", "value": "x"}),
    post("255-quick-viewer", f"/endpoint/quick-update/{C}", "viewer", json={"field": "name", "value": "x"}),
    post("256-quick-unicode", f"/endpoint/quick-update/{C}", json={"field": "close_status", "value": "Gelöst ✓ 'q'"}),
    # export
    get("257-export-tags", f"/endpoint/export/{C}"),
    get("258-export-viewer", f"/endpoint/export/{A}", "viewer"),
    get("259-export-missing", f"/endpoint/export/{MISSING}"),
    # import
    post("260-import-not-a-file", "/endpoint/import", json={"format": "other", "endpoint": {}}),
    post("261-import-endpoint-not-dict", "/endpoint/import", json={"format": "hookwise-endpoint", "endpoint": [1]}),
    post("262-import-bad-name", "/endpoint/import", json={"format": "hookwise-endpoint", "endpoint": {"name": "  "}}),
    post("263-import-bad-bool", "/endpoint/import", json={"format": "hookwise-endpoint", "endpoint": {"name": "Hotel", "retry_enabled": 1}}),
    post("264-import-bad-int", "/endpoint/import", json={"format": "hookwise-endpoint", "endpoint": {"name": "Hotel", "timeout_hours": 2.0}}),
    post("265-import-bool-as-int", "/endpoint/import", json={"format": "hookwise-endpoint", "endpoint": {"name": "Hotel", "display_order": True}}),
    post("266-import-too-long", "/endpoint/import", json={"format": "hookwise-endpoint", "endpoint": {"name": "Hotel", "board": "b" * 101}}),
    post("267-import-bad-str", "/endpoint/import", json={"format": "hookwise-endpoint", "endpoint": {"name": "Hotel", "board": ["x"]}}),
    post("268-import-happy", "/endpoint/import", "operator", json={"format": "hookwise-endpoint", "version": 1, "endpoint": {
        "name": " Hotel imported ", "bearer_token": "stolen", "hmac_secret": "stolen", "is_enabled": True, "is_pinned": True,
        "tags": ["prod"], "archived_at": "2020-01-01", "id": "x", "unknown": 1, "board": "Imported board", "status": None,
        "timeout_hours": 12, "open_value": None, "retry_enabled": False, "display_order": 7, "notify_failure_threshold": 4, "json_mapping": "{}"}}),
    post("269-import-number-name", "/endpoint/import", json={"format": "hookwise-endpoint", "endpoint": {"name": 42}}),
    post("270-import-form-body", "/endpoint/import", form={"format": "hookwise-endpoint"}),
    post("271-import-viewer", "/endpoint/import", "viewer", json={"format": "hookwise-endpoint", "endpoint": {"name": "x"}}),
    # archive, restore, clone
    post("272-archive", f"/endpoint/archive/{E}", "operator"),
    post("273-archive-viewer", f"/endpoint/archive/{E}", "viewer"),
    post("274-archive-missing", f"/endpoint/archive/{MISSING}"),
    post("275-restore", f"/endpoint/restore/{D}"),
    post("276-restore-not-archived", f"/endpoint/restore/{C}"),
    post("277-clone", f"/endpoint/clone/{C}"),
    post("278-clone-viewer", f"/endpoint/clone/{C}", "viewer"),
    post("279-clone-missing", f"/endpoint/clone/{MISSING}"),
    # bulk
    post("280-bulk-pause", "/endpoint/bulk/pause", json={"ids": [C, D, E, MISSING]}),
    post("281-bulk-resume", "/endpoint/bulk/resume", "operator", json={"ids": [C, E]}),
    post("282-bulk-update", "/endpoint/bulk/update", json={"ids": [C, D, E], "field": "board", "value": "Bulk board"}),
    post("283-bulk-update-null", "/endpoint/bulk/update", json={"ids": [D], "field": "priority", "value": None}),
    post("284-bulk-update-bad-field", "/endpoint/bulk/update", json={"ids": [C], "field": "name", "value": "x"}),
    post("285-bulk-update-bad-value", "/endpoint/bulk/update", json={"ids": [C], "field": "board", "value": 5}),
    post("286-bulk-update-no-ids", "/endpoint/bulk/update", json={"field": "board", "value": "x"}),
    post("287-bulk-export", "/endpoint/bulk/export", "viewer", json={"ids": [C, A, MISSING]}),
    post("288-bulk-export-none", "/endpoint/bulk/export", json={"ids": [MISSING]}),
    post("289-bulk-archive", "/endpoint/bulk/archive", json={"ids": [C, D, E]}),
    post("290-bulk-archive-bad-ids", "/endpoint/bulk/archive", json={"ids": [C, 5]}),
    post("291-bulk-pause-empty", "/endpoint/bulk/pause", json={"ids": []}),
    post("292-bulk-resume-form", "/endpoint/bulk/resume", form={"ids": C}),
    post("293-bulk-pause-viewer", "/endpoint/bulk/pause", "viewer", json={"ids": [C]}),
    post("294-bulk-archive-viewer", "/endpoint/bulk/archive", "viewer", json={"ids": [C]}),
    post("295-bulk-export-not-list", "/endpoint/bulk/export", json={"ids": C}),
    # Python set()/in_() semantics in reorder; edit-side stale-company refusal
    post("296-reorder-int-duplicates", "/endpoint/reorder", json={"order": [1, True]}),
    post("297-reorder-null-unknown", "/endpoint/reorder", json={"order": [None, C]}),
    post("298-edit-stale-placeholder", f"/endpoint/edit/{E}",
         form={**FORM, "name": "Echo nope", "customer_id_default": "your_company_id", "connectwise_delivery_enabled": "true"}),
]
