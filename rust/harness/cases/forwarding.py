"""Forwarding (customer webhooks) cases: list, create/edit, reveal, toggle, deliveries, clear, test (600-699).

Fixture rows come from seed.py (seed_forwarding): H1 ACME on-call (2 targets, severity >= high, credentials,
55 deliveries + one test delivery), H2 paused, H3 PagerDuty (score + status filters), H4 on the paused Bravo endpoint.
"""

A = "cfg-alpha-0000000000000000000000000000000000000000000000000001"
B = "cfg-bravo-0000000000000000000000000000000000000000000000000002"
H1, H2, H3, H4 = (f"00000000-0000-4000-8000-0000000006{i:02d}" for i in range(1, 5))
MISSING = "00000000-0000-4000-8000-000000000699"
TOKEN = "0123456789abcdef0123456789abcdef"
L = "/customer-webhooks"

CIPP = (
    '{"Tenant": "contoso.example", "TaskInfo": {"Command": "Get-CIPPAlertDefenderIncidents"}, "token": "secret-value", '
    '"Results": [{"IncidentName": "Ransomware", "Severity": "High", "Status": "Active", "Score": 80, '
    '"IncidentUrl": "https://security.microsoft.com/incidents/1", "x-ms-client-principal": "id"}, '
    '{"IncidentName": "Info only", "Severity": "Informational", "Status": "Resolved", "Score": 10}]}'
)
CIPP_LOW = '{"Results": [{"IncidentName": "Low one", "Severity": "Low"}]}'


def new_form(**over):
    """The create form as the browser submits it (hidden filter markers included)."""
    form = {
        "severity_filter_present": "1", "status_filter_present": "1",
        "name": "Contoso alarm", "company_id": "ACME", "config_id": A,
        "target_slot": "new", "target_url": "https://new.example.com/hook",
        "payload_format": "hookwise", "severity_path": "$.Results[*].Severity", "minimum_severity": "high",
        "bearer_token": "new-bearer", "comment": "Neu", "is_enabled": "on",
    }
    form.update(over)
    return [(k, v) for k, v in form.items() if v is not None]


def edit_form(slots=(("0", ""), ("1", "")), **over):
    form = [("severity_filter_present", "1"), ("status_filter_present", "1"), ("name", "ACME on-call 2"),
            ("company_id", "ACME"), ("config_id", A), ("payload_format", "hookwise"),
            ("severity_path", "$.Results[*].Severity"), ("minimum_severity", "high"), ("is_enabled", "on")]
    form = [(k, over.pop(k)) if k in over else (k, v) for k, v in form]
    form += list(over.items())
    for slot, value in slots:
        form += [("target_slot", slot), ("target_url", value)]
    return [(k, v) for k, v in form if v is not None]


CASES = [
    # list
    {"name": "600-fwd-list-anon", "method": "GET", "path": L},
    {"name": "601-fwd-list-admin", "method": "GET", "path": L, "as": "admin"},
    {"name": "602-fwd-list-viewer", "method": "GET", "path": L, "as": "viewer"},
    {"name": "603-fwd-list-operator", "method": "GET", "path": L, "as": "operator"},
    # new
    {"name": "650-fwd-new-form-admin", "method": "GET", "path": f"{L}/new", "as": "admin"},
    {"name": "651-fwd-new-form-viewer", "method": "GET", "path": f"{L}/new", "as": "viewer"},
    {"name": "652-fwd-new-form-anon", "method": "GET", "path": f"{L}/new"},
    {"name": "653-fwd-new-post-viewer", "method": "POST", "path": f"{L}/new", "as": "viewer", "form": new_form()},
    {"name": "654-fwd-new-post-admin", "method": "POST", "path": f"{L}/new", "as": "admin", "form": new_form()},
    {"name": "655-fwd-new-http-url", "method": "POST", "path": f"{L}/new", "as": "admin", "form": new_form(target_url="http://new.example.com/")},
    {"name": "656-fwd-new-private-ip", "method": "POST", "path": f"{L}/new", "as": "operator", "form": new_form(target_url="https://10.1.2.3/hook")},
    {"name": "657-fwd-new-missing-name", "method": "POST", "path": f"{L}/new", "as": "admin", "form": new_form(name="  ")},
    {"name": "658-fwd-new-pagerduty-no-key", "method": "POST", "path": f"{L}/new", "as": "admin",
     "form": new_form(payload_format="pagerduty", target_url="https://events.pagerduty.com/v2/enqueue")},
    {"name": "659-fwd-new-pagerduty", "method": "POST", "path": f"{L}/new", "as": "admin",
     "form": new_form(payload_format="pagerduty", target_url="https://events.pagerduty.com/v2/enqueue",
                      pagerduty_routing_key="0123456789ABCDEFabcdef0123456789", score_path="$.Results[*].Score", minimum_score="7.5",
                      status_path="$.Results[*].Status")},
    {"name": "660-fwd-new-duplicate-urls", "method": "POST", "path": f"{L}/new", "as": "admin",
     "form": new_form() + [("target_slot", "new"), ("target_url", "https://new.example.com/hook")]},
    {"name": "661-fwd-new-bad-score-path", "method": "POST", "path": f"{L}/new", "as": "admin",
     "form": new_form(score_path="$.Results[*]", minimum_score="5")},
    {"name": "662-fwd-new-bad-minimum-score", "method": "POST", "path": f"{L}/new", "as": "admin",
     "form": new_form(score_path="$.score", minimum_score="-1")},
    {"name": "663-fwd-new-unknown-config", "method": "POST", "path": f"{L}/new", "as": "admin", "form": new_form(config_id="nope")},
    {"name": "664-fwd-new-credential-newline", "method": "POST", "path": f"{L}/new", "as": "admin", "form": new_form(signing_secret="a\nb")},
    {"name": "665-fwd-new-bad-severity", "method": "POST", "path": f"{L}/new", "as": "admin", "form": new_form(minimum_severity="urgent")},
    {"name": "666-fwd-new-bad-format", "method": "POST", "path": f"{L}/new", "as": "admin", "form": new_form(payload_format="xml")},
    {"name": "667-fwd-new-no-filters", "method": "POST", "path": f"{L}/new", "as": "operator",
     "form": [("name", "Minimal"), ("company_id", "ACME"), ("config_id", A), ("target_url", "https://min.example.com/")]},
    # edit
    {"name": "670-fwd-edit-form-admin", "method": "GET", "path": f"{L}/{H1}/edit", "as": "admin"},
    {"name": "671-fwd-edit-form-operator-pd", "method": "GET", "path": f"{L}/{H3}/edit", "as": "operator"},
    {"name": "672-fwd-edit-form-viewer", "method": "GET", "path": f"{L}/{H1}/edit", "as": "viewer"},
    {"name": "673-fwd-edit-missing", "method": "GET", "path": f"{L}/{MISSING}/edit", "as": "admin"},
    {"name": "674-fwd-edit-keep-targets", "method": "POST", "path": f"{L}/{H1}/edit", "as": "admin", "form": edit_form()},
    {"name": "675-fwd-edit-retarget", "method": "POST", "path": f"{L}/{H1}/edit", "as": "admin",
     "form": edit_form(slots=(("0", "https://moved.example.com/hook"), ("1", "")))},
    {"name": "676-fwd-edit-company-locked", "method": "POST", "path": f"{L}/{H1}/edit", "as": "admin", "form": edit_form(company_id="OTHER")},
    {"name": "677-fwd-edit-bad-slot", "method": "POST", "path": f"{L}/{H1}/edit", "as": "admin", "form": edit_form(slots=(("7", ""),))},
    {"name": "678-fwd-edit-severity-medium", "method": "POST", "path": f"{L}/{H1}/edit", "as": "operator",
     "form": edit_form(minimum_severity="medium", clear_bearer_token="on", signing_secret="rotated-secret")},
    {"name": "679-fwd-edit-drop-target", "method": "POST", "path": f"{L}/{H1}/edit", "as": "admin", "form": edit_form(slots=(("1", ""),))},
    {"name": "680-fwd-edit-pd-clear-key", "method": "POST", "path": f"{L}/{H3}/edit", "as": "admin",
     "form": edit_form(slots=(("0", ""),), payload_format="pagerduty", clear_pagerduty_routing_key="on",
                       severity_path="", status_path="$.Results[*].Status", score_path="$.Results[*].Score", minimum_score="50", name="ACME PagerDuty")},
    {"name": "681-fwd-edit-pd-to-hookwise", "method": "POST", "path": f"{L}/{H3}/edit", "as": "admin",
     "form": edit_form(slots=(("0", "https://hooks.example.com/pd"),), payload_format="hookwise", severity_path="",
                       status_path="$.Results[*].Status", name="ACME former PD")},
    # reveal
    {"name": "604-fwd-reveal-admin", "method": "POST", "path": f"{L}/{H1}/targets/1/reveal", "as": "admin"},
    {"name": "605-fwd-reveal-out-of-range", "method": "POST", "path": f"{L}/{H1}/targets/5/reveal", "as": "admin"},
    {"name": "606-fwd-reveal-operator", "method": "POST", "path": f"{L}/{H1}/targets/0/reveal", "as": "operator"},
    {"name": "607-fwd-reveal-viewer", "method": "POST", "path": f"{L}/{H1}/targets/0/reveal", "as": "viewer"},
    {"name": "608-fwd-reveal-anon", "method": "POST", "path": f"{L}/{H1}/targets/0/reveal"},
    {"name": "609-fwd-reveal-missing", "method": "POST", "path": f"{L}/{MISSING}/targets/0/reveal", "as": "admin"},
    # toggle
    {"name": "685-fwd-toggle-admin", "method": "POST", "path": f"{L}/{H2}/toggle", "as": "admin"},
    {"name": "686-fwd-toggle-operator", "method": "POST", "path": f"{L}/{H1}/toggle", "as": "operator"},
    {"name": "687-fwd-toggle-viewer", "method": "POST", "path": f"{L}/{H1}/toggle", "as": "viewer"},
    {"name": "688-fwd-toggle-missing", "method": "POST", "path": f"{L}/{MISSING}/toggle", "as": "admin"},
    # deliveries
    {"name": "610-fwd-deliveries-admin", "method": "GET", "path": f"{L}/{H1}/deliveries", "as": "admin"},
    {"name": "611-fwd-deliveries-page2", "method": "GET", "path": f"{L}/{H1}/deliveries?page=2", "as": "viewer"},
    {"name": "612-fwd-deliveries-bad-page", "method": "GET", "path": f"{L}/{H1}/deliveries?page=abc", "as": "operator"},
    {"name": "613-fwd-deliveries-empty", "method": "GET", "path": f"{L}/{H2}/deliveries?page=0", "as": "admin"},
    {"name": "614-fwd-deliveries-missing", "method": "GET", "path": f"{L}/{MISSING}/deliveries", "as": "admin"},
    {"name": "615-fwd-deliveries-anon", "method": "GET", "path": f"{L}/{H1}/deliveries"},
    # clear
    {"name": "690-fwd-clear-admin", "method": "POST", "path": f"{L}/{H1}/deliveries/clear", "as": "admin"},
    {"name": "691-fwd-clear-operator", "method": "POST", "path": f"{L}/{H1}/deliveries/clear", "as": "operator"},
    {"name": "692-fwd-clear-viewer", "method": "POST", "path": f"{L}/{H1}/deliveries/clear", "as": "viewer"},
    {"name": "693-fwd-clear-missing", "method": "POST", "path": f"{L}/{MISSING}/deliveries/clear", "as": "admin"},
    # test
    {"name": "620-fwd-test-form-admin", "method": "GET", "path": f"{L}/{H1}/test", "as": "admin"},
    {"name": "621-fwd-test-latest-operator", "method": "GET", "path": f"{L}/{H1}/test?latest=1", "as": "operator"},
    {"name": "622-fwd-test-log-missing", "method": "GET", "path": f"{L}/{H1}/test?log_id=nope", "as": "admin"},
    {"name": "623-fwd-test-viewer", "method": "GET", "path": f"{L}/{H1}/test", "as": "viewer"},
    {"name": "624-fwd-test-anon", "method": "GET", "path": f"{L}/{H1}/test"},
    {"name": "625-fwd-test-missing", "method": "GET", "path": f"{L}/{MISSING}/test", "as": "admin"},
    {"name": "626-fwd-test-form-status-hook", "method": "GET", "path": f"{L}/{H3}/test", "as": "operator"},
    {"name": "627-fwd-test-batch-admin", "method": "GET", "path": f"{L}/{H1}/test?batch={TOKEN}", "as": "admin"},
    {"name": "628-fwd-test-preview", "method": "POST", "path": f"{L}/{H1}/test", "as": "admin", "form": {"payload": CIPP, "action": "preview"}},
    {"name": "629-fwd-test-preview-pagerduty", "method": "POST", "path": f"{L}/{H3}/test", "as": "operator", "form": {"payload": CIPP}},
    {"name": "630-fwd-test-below-threshold", "method": "POST", "path": f"{L}/{H1}/test", "as": "admin", "form": {"payload": CIPP_LOW}},
    {"name": "631-fwd-test-invalid-json", "method": "POST", "path": f"{L}/{H1}/test", "as": "admin", "form": {"payload": "{nope"}},
    {"name": "632-fwd-test-not-object", "method": "POST", "path": f"{L}/{H1}/test", "as": "admin", "form": {"payload": "[1, 2]"}},
    {"name": "633-fwd-test-nan", "method": "POST", "path": f"{L}/{H1}/test", "as": "admin", "form": {"payload": '{"a": NaN}'}},
    {"name": "634-fwd-test-bad-action", "method": "POST", "path": f"{L}/{H1}/test", "as": "admin", "form": {"payload": CIPP, "action": "launch"}},
    {"name": "635-fwd-test-disabled-endpoint", "method": "POST", "path": f"{L}/{H4}/test", "as": "admin", "form": {"payload": CIPP}},
    {"name": "636-fwd-test-paused-connector", "method": "POST", "path": f"{L}/{H2}/test", "as": "admin", "form": {"payload": CIPP}},
    {"name": "637-fwd-test-send-unconfirmed", "method": "POST", "path": f"{L}/{H1}/test", "as": "admin_fwd",
     "form": {"payload": CIPP, "action": "send", "test_token": TOKEN}},
    {"name": "638-fwd-test-send-no-token", "method": "POST", "path": f"{L}/{H1}/test", "as": "admin",
     "form": {"payload": CIPP, "action": "send", "confirm_send": "on", "test_token": TOKEN}},
    {"name": "639-fwd-test-send", "method": "POST", "path": f"{L}/{H1}/test", "as": "admin_fwd",
     "form": {"payload": CIPP, "action": "send", "confirm_send": "on", "test_token": TOKEN}},
    {"name": "640-fwd-test-send-not-eligible", "method": "POST", "path": f"{L}/{H1}/test", "as": "admin_fwd",
     "form": {"payload": CIPP_LOW, "action": "send", "confirm_send": "on", "test_token": TOKEN}},
    {"name": "641-fwd-test-viewer-post", "method": "POST", "path": f"{L}/{H1}/test", "as": "viewer", "form": {"payload": CIPP}},
    # ingest stages matching alarms for H1 (both targets) inside the ingest transaction
    {"name": "645-fwd-ingest-stages", "method": "POST", "path": f"/w/{A}", "json": {"Tenant": "contoso.example", "Results": [
        {"IncidentName": "Ransomware", "Severity": "High", "Score": 1.50, "password": "hide"},
        {"IncidentName": "Noise", "Severity": "Low"}]},
     "headers": {"Authorization": "Bearer alpha-bearer-token-0001"}},
]
