"""System settings, maintenance mode, admin tools and configuration backups (500-549)."""

import json
import os
from pathlib import Path

A = "cfg-alpha-0000000000000000000000000000000000000000000000000001"
B = "cfg-bravo-0000000000000000000000000000000000000000000000000002"
FIXTURE = Path(__file__).resolve().parents[1] / "fixtures" / "python-backup.hwbackup"
BOUNDARY = "hwharnessboundary"


def multipart(content: str, name: str = "backup_file", filename: str = "hookwise-config.hwbackup") -> dict:
    body = (f"--{BOUNDARY}\r\nContent-Disposition: form-data; name=\"{name}\"; filename=\"{filename}\"\r\n"
            f"Content-Type: application/octet-stream\r\n\r\n{content}\r\n--{BOUNDARY}--\r\n")
    return {"body": body, "headers": {"Content-Type": f"multipart/form-data; boundary={BOUNDARY}"}}


def encrypt(value: str) -> str:
    from cryptography.fernet import Fernet
    return Fernet(os.environ["ENCRYPTION_KEY"].encode()).encrypt(value.encode()).decode()


def restore(name: str, document, user: str = "admin") -> dict:
    content = document if isinstance(document, str) else json.dumps(document)
    return {"name": name, "method": "POST", "path": "/admin/restore", "as": user, **multipart(content)}


def doc(**extra) -> dict:
    return {"format": "hookwise-config", "version": 2, "configs": [], **extra}


PYTHON_BACKUP = FIXTURE.read_text(encoding="ascii") if FIXTURE.exists() else "missing-fixture"

FULL_RESTORE = doc(
    configs=[{"id": "cfg-restored-0001", "name": "Restored endpoint", "bearer_auth_enabled": False, "allow_unauthenticated": True,
              "notify_window_minutes": 30, "retry_base_delay_seconds": "10", "retry_max_delay_seconds": 20, "board": 5,
              "json_mapping": "{}", "tags": ["backups", "restored"], "hmac_secret": "plain-hmac-secret"}],
    global_mappings=[
        {"tenant_value": "restored.example", "company_id": "RESTORED", "mapping_group_id": "map-restored-0001", "description": "From backup"},
        {"tenant_value": "contoso.com", "company_id": "CONTOSO-NEW", "mapping_group_id": "map-contoso-0001", "description": 42},
    ],
    preferences=[{"username": "admin", "timezone": "UTC", "dashboard_refresh_interval": 60},
                 {"username": "viewer", "hidden_kpis": "[\"errors\"]"},
                 {"username": "nobody", "timezone": "UTC"}],
    customer_webhooks=[
        {"id": "cwh-restored-0001", "name": "Restored PD", "comment": "from backup", "config_id": "cfg-restored-0001",
         "company_id": "ACME", "target_url": "https://events.pagerduty.com/v2/enqueue", "additional_urls": None,
         "score_path": "$.score", "minimum_score": "2.5", "severity_path": "$.severity", "minimum_severity": "Info",
         "status_path": " $.status ", "payload_format": "pagerduty", "pagerduty_routing_key": encrypt("A" * 32) if "ENCRYPTION_KEY" in os.environ else None,
         "bearer_token": None, "signing_secret": None, "is_enabled": True},
        {"id": "cwh-bravo-0001", "name": "Bravo forward moved", "config_id": B, "company_id": "ACME",
         "target_url": "https://hooks.example.com/moved", "additional_urls": "[\"https://hooks2.example.com/b\"]",
         "score_path": "$.score", "minimum_score": 7, "bearer_token": None, "signing_secret": None, "is_enabled": False},
    ],
)

CASES = [
    {"name": "500-settings-admin", "method": "GET", "path": "/settings", "as": "admin"},
    {"name": "501-settings-viewer", "method": "GET", "path": "/settings", "as": "viewer"},
    {"name": "502-settings-anon", "method": "GET", "path": "/settings"},
    {"name": "503-update-settings-viewer", "method": "POST", "path": "/settings/update", "as": "viewer", "form": {"log_retention_days": "10"}},
    {"name": "504-update-settings-zero", "method": "POST", "path": "/settings/update", "as": "admin", "form": {"log_retention_days": "0"}},
    {"name": "505-update-settings-nan", "method": "POST", "path": "/settings/update", "as": "admin", "form": {"log_retention_days": "abc"}},
    {"name": "506-update-settings", "method": "POST", "path": "/settings/update", "as": "admin",
     "form": {"log_retention_days": " 45 ", "health_webhook": "https://Discord.com/api/webhooks/1/secret-token",
              "cipp_app_certificate_exclude_names": "App A\r\napp a\n  Hornet*  \n\n"}},
    {"name": "507-settings-after-update", "method": "GET", "path": "/settings", "as": "admin"},
    {"name": "508-maintenance-page-viewer", "method": "GET", "path": "/admin/maintenance", "as": "viewer"},
    {"name": "509-maintenance-state-json", "method": "GET", "path": "/admin/maintenance", "as": "admin", "headers": {"Accept": "application/json"}},
    {"name": "510-maintenance-operator-denied", "method": "POST", "path": "/admin/maintenance", "as": "operator", "form": {"enabled": "true"}},
    # ON then OFF immediately, so later cases are not answered 503.
    {"name": "511-maintenance-on-form", "method": "POST", "path": "/admin/maintenance", "as": "admin", "form": {"enabled": "true"}},
    {"name": "512-maintenance-off-json", "method": "POST", "path": "/admin/maintenance", "as": "admin", "json": {"enabled": False}},
    {"name": "513-maintenance-toggle-on-xhr", "method": "POST", "path": "/admin/maintenance", "as": "admin", "headers": {"X-Requested-With": "XMLHttpRequest"}},
    {"name": "514-maintenance-off-text", "method": "POST", "path": "/admin/maintenance", "as": "admin", "json": {"enabled": " OFF "}},
    {"name": "515-maintenance-page-admin", "method": "GET", "path": "/admin/maintenance", "as": "admin"},
    {"name": "516-maintenance-json-list", "method": "POST", "path": "/admin/maintenance", "as": "admin", "json": [1]},
    {"name": "517-clear-cache", "method": "POST", "path": "/admin/clear-cache", "as": "admin"},
    {"name": "518-clear-cache-viewer", "method": "POST", "path": "/admin/clear-cache", "as": "viewer"},
    {"name": "519-generate-api-key", "method": "POST", "path": "/admin/generate-api-key", "as": "admin"},
    {"name": "520-settings-key-configured", "method": "GET", "path": "/settings", "as": "admin"},
    {"name": "521-llm-test", "method": "POST", "path": "/admin/llm-test", "as": "admin", "json": {"prompt": "Say hi"}},
    {"name": "522-llm-test-list", "method": "POST", "path": "/admin/llm-test", "as": "admin", "json": []},
    {"name": "523-llm-test-empty-prompt", "method": "POST", "path": "/admin/llm-test", "as": "admin", "json": {"prompt": ""}},
    {"name": "524-llm-test-form", "method": "POST", "path": "/admin/llm-test", "as": "admin", "form": {"prompt": "x"}},
    {"name": "525-llm-test-viewer", "method": "POST", "path": "/admin/llm-test", "as": "viewer", "json": {"prompt": "x"}},
    {"name": "526-llm-status-pending", "method": "GET", "path": "/admin/llm-test/status/unknown-task-id", "as": "admin"},
    {"name": "527-llm-status-viewer", "method": "GET", "path": "/admin/llm-test/status/unknown-task-id", "as": "viewer"},
    {"name": "528-feedback", "method": "POST", "path": "/api/feedback", "as": "viewer", "json": {"message": "Great ✓", "ua": None, "x": 1}},
    {"name": "529-feedback-form", "method": "POST", "path": "/api/feedback", "as": "viewer", "form": {"message": "x"}},
    {"name": "530-feedback-bad-json", "method": "POST", "path": "/api/feedback", "as": "viewer", "body": "{bad", "headers": {"Content-Type": "application/json"}},
    {"name": "531-feedback-anon", "method": "POST", "path": "/api/feedback", "as": "anon", "json": {"message": "x"}},
    {"name": "532-feedback-list", "method": "POST", "path": "/api/feedback", "as": "admin", "json": [1]},
    {"name": "533-trigger-timeout-check", "method": "POST", "path": "/api/activity/trigger-timeout-check", "as": "admin"},
    {"name": "534-trigger-timeout-viewer", "method": "POST", "path": "/api/activity/trigger-timeout-check", "as": "viewer"},
    {"name": "535-backup", "method": "GET", "path": "/admin/backup", "as": "admin"},
    {"name": "536-backup-operator", "method": "GET", "path": "/admin/backup", "as": "operator"},
    {"name": "537-restore-no-file", "method": "POST", "path": "/admin/restore", "as": "admin", "form": {"backup_file": "x"}},
    restore("538-restore-garbage", "not-a-backup-token"),
    restore("539-restore-bad-version", doc(version=3)),
    restore("540-restore-unhashable-version", doc(version=[])),
    restore("541-restore-python-backup", PYTHON_BACKUP + "\r\n"),
    restore("542-restore-full", FULL_RESTORE),
    restore("543-restore-name-too-long", doc(configs=[{"id": "cfg-x", "name": "n" * 101}])),
    restore("544-restore-no-auth-mode", doc(configs=[{"id": "cfg-x", "name": "x", "bearer_auth_enabled": False}])),
    restore("545-restore-duplicate-ids", doc(configs=[{"id": "cfg-x", "name": "x"}, {"id": "cfg-x", "name": "y"}])),
    restore("546-restore-bad-target", doc(customer_webhooks=[{**FULL_RESTORE["customer_webhooks"][1], "target_url": "http://hooks.example.com/x"}])),
    restore("547-restore-legacy-list", [{"id": "cfg-legacy-0001", "name": "Legacy endpoint", "timeout_hours": 12}]),
    restore("548-restore-viewer", doc(), user="viewer"),
    restore("549-restore-db-error", doc(configs=[{"id": A, "name": "Alpha uptime", "notify_window_minutes": "abc"}])),
]
