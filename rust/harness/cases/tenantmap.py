"""TenantMap: list, add, edit, delete and undo (550-599). `admin_undo` is the admin browser whose
session points at the seeded undo snapshot (seed.py add_undo_identity)."""


def add(name: str, form: dict, user: str = "admin") -> dict:
    return {"name": name, "method": "POST", "path": "/tenantmap/add", "as": user, "form": form}


def edit(name: str, mapping_id: str, form: dict, user: str = "admin") -> dict:
    return {"name": name, "method": "POST", "path": f"/tenantmap/edit/{mapping_id}", "as": user, "form": form}


CASES = [
    {"name": "550-tenantmap-admin", "method": "GET", "path": "/tenantmap", "as": "admin"},
    {"name": "551-tenantmap-viewer", "method": "GET", "path": "/tenantmap", "as": "viewer"},
    {"name": "552-tenantmap-anon", "method": "GET", "path": "/tenantmap"},
    {"name": "553-tenantmap-undo-banner", "method": "GET", "path": "/tenantmap", "as": "admin_undo"},
    add("554-add-viewer-denied", {"tenant_values": "x.example", "company_id": "X"}, user="viewer"),
    add("555-add-empty", {"tenant_values": " \n ", "company_id": "X"}),
    add("556-add-no-company", {"tenant_values": "x.example", "company_id": "  "}),
    add("557-add-company-too-long", {"tenant_values": "x.example", "company_id": "C" * 51}),
    add("558-add-description-too-long", {"tenant_values": "x.example", "company_id": "X", "description": "d" * 256}),
    add("559-add-alias-too-long", {"tenant_values": "a" * 256, "company_id": "X"}),
    add("560-add-too-many", {"tenant_values": "\n".join(f"t{i}.example" for i in range(51)), "company_id": "X"}),
    add("561-add-conflict", {"tenant_values": "new.example\nCONTOSO.com.", "company_id": "X"}),
    add("562-add-conflict-legacy", {"tenant_values": "mailto@Fabrikam.Example", "company_id": "X"}),
    add("563-add-normalised", {"tenant_values": "HTTPS://Sub.Example.COM/path\r\nalice@Mail.Example.\nＡＢＣ Corp\n\nsub.example.com\nStraße.example",
                               "company_id": " ACME ", "description": "  Multi alias  "}),
    add("564-add-single-field", {"tenant_values": "", "tenant_value": "single.example", "company_id": "SINGLE"}),
    edit("565-edit-unknown", "no-such-mapping", {"tenant_values": "x.example", "company_id": "X"}),
    edit("566-edit-group-by-alias", "map-contoso-0002", {"tenant_values": "contoso.com\ncontoso.net", "company_id": "CONTOSO2", "description": ""}),
    edit("567-edit-legacy", "map-legacy-0001", {"tenant_values": "fabrikam.example\nfabrikam.net", "company_id": "FAB"}),
    edit("568-edit-conflict", "map-legacy-0001", {"tenant_values": "fabrikam.example\ncontoso.net", "company_id": "FAB"}),
    edit("569-edit-invalid", "map-contoso-0001", {"tenant_values": "contoso.com", "company_id": ""}),
    {"name": "570-delete-unknown", "method": "POST", "path": "/tenantmap/delete/no-such-mapping", "as": "admin"},
    {"name": "571-delete-legacy", "method": "POST", "path": "/tenantmap/delete/map-legacy-0001", "as": "operator"},
    {"name": "572-delete-viewer-denied", "method": "POST", "path": "/tenantmap/delete/map-contoso-0001", "as": "viewer"},
    {"name": "573-undo-without-token", "method": "POST", "path": "/tenantmap/delete/undo", "as": "admin"},
    {"name": "574-undo-restore", "method": "POST", "path": "/tenantmap/delete/undo", "as": "admin_undo"},
    {"name": "575-undo-again-expired", "method": "POST", "path": "/tenantmap/delete/undo", "as": "admin_undo"},
    {"name": "576-undo-viewer-denied", "method": "POST", "path": "/tenantmap/delete/undo", "as": "viewer"},
    add("577-add-operator", {"tenant_values": "op.example", "company_id": "OP"}, user="operator"),
    {"name": "578-tenantmap-after", "method": "GET", "path": "/tenantmap", "as": "admin"},
]
