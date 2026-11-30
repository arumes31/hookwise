# App replay

Build: `rust/app/target/debug/run-original`

Passed: 555/557

Fallback rate: 0.2% (1/557 cases answered by the original)

## Distinct differences

| Cases | Id | Where | Kind |
| ---: | --- | --- | --- |
| 2 | `e06d529c` | `header set-cookie` | text |
| 1 | `6b521040` | `body` | text |

## Failing cases

### 548-restore-viewer

Arguments: `POST /admin/restore`

at header set-cookie, line 1, column 387, char 386: expected "…eBg_6vn1zc_Zo0o.⟨⟩", got "…eBg_6vn1zc_Zo0o.⟨a⟩w3zVw.lNFRnZ2aUi…"

header set-cookie:

```diff
- session=.eJyVj81OwzAQhN_F5wbZwYnd3KASl4pDQZQKhKK1vW7SHzuyHaqCeHfSlkhInDjOt5rZmU8CfWrq6PugkVRk5zXsyORMP_5iHYOtk9-iG6C8plqWUoM1aAvFKJZoJTVcCJBSUcYVVVbC4Osw7COpXomB2CgPwVQBwQwXdKbzrUujbtqYfDiOMmJKrVvHUSd04NIeugt4-4musfO6IVXORtC3ZqiYMzrNC8szXgib8ZzTTEmpMyqBKl4oZbgdUoPfnVa-t3jAcP4aY-tdfcm4t6J0j6pdzuft7HCTz4CtHtZ-w7a3q2ffbfQiLO-eXvxx8csaE4SEpoZEKiamJRVFIdgVp7mcUjEhfcRQ_6fjyeBg_6vn1zc_Zo0o.[..]A.[..]; HttpOnly; Path=/; SameSite=Lax
+ session=.eJyVj81OwzAQhN_F5wbZwYnd3KASl4pDQZQKhKK1vW7SHzuyHaqCeHfSlkhInDjOt5rZmU8CfWrq6PugkVRk5zXsyORMP_5iHYOtk9-iG6C8plqWUoM1aAvFKJZoJTVcCJBSUcYVVVbC4Osw7COpXomB2CgPwVQBwQwXdKbzrUujbtqYfDiOMmJKrVvHUSd04NIeugt4-4musfO6IVXORtC3ZqiYMzrNC8szXgib8ZzTTEmpMyqBKl4oZbgdUoPfnVa-t3jAcP4aY-tdfcm4t6J0j6pdzuft7HCTz4CtHtZ-w7a3q2ffbfQiLO-eXvxx8csaE4SEpoZEKiamJRVFIdgVp7mcUjEhfcRQ_6fjyeBg_6vn1zc_Zo0o.aw3zVw.lNFRnZ2aUiSuoxbUEl7jGI3PbhY; HttpOnly; Path=/; SameSite=Lax
```

### 550-tenantmap-admin

Arguments: `GET /tenantmap`

at header set-cookie, line 1, column 471, char 470: expected "…gIG-n2b7x8nA89s.⟨⟩", got "…gIG-n2b7x8nA89s.⟨a⟩w3zWA.LFmBqi0_f3…"

header set-cookie:

```diff
- session=.eJyVkc1OwzAQhN8lZ4LsJG7SXBFUQgIViUr8CEUbe9NYJHaxt4WCeHfcQGiBEyd7Ps2sd9dvEayprbxdO4lRGXVWQhcdDfT1L5beNRXZRzQB8qJIoCh41oSDyZqJdIK1EDJLJecZJkXdiCYRIbdC1_uovA91labSIahAFfi2tuDUCNColdWGSnCy1Rs8RL8thJ4O9bPTtAu02pN121Jhhz_AV4G9JLcN2qMM1yA3OIw4akswxD0SabP0Y_5bjw8SGjDUw2p07MFoWXt0ZQ8Glt9q8D58babClZVtVCZ8BGutwoYFq4tJzTFO-SSJM9bwGBjjMec5TFHVmBV5KOhst_skUL02Q4fea2uqocTy5my2iLt8m9SXZ_1m4Rfns8X8ZN4W1pwupdnmyfXti7i7eLo6iHoCR6gqoKjk-XTCciFyfsymWcrS7HOE6j8t7gIG-n2b7x8nA89s.[..]Q.[..]; HttpOnly; Path=/; SameSite=Lax
+ session=.eJyVkc1OwzAQhN8lZ4LsJG7SXBFUQgIViUr8CEUbe9NYJHaxt4WCeHfcQGiBEyd7Ps2sd9dvEayprbxdO4lRGXVWQhcdDfT1L5beNRXZRzQB8qJIoCh41oSDyZqJdIK1EDJLJecZJkXdiCYRIbdC1_uovA91labSIahAFfi2tuDUCNColdWGSnCy1Rs8RL8thJ4O9bPTtAu02pN121Jhhz_AV4G9JLcN2qMM1yA3OIw4akswxD0SabP0Y_5bjw8SGjDUw2p07MFoWXt0ZQ8Glt9q8D58babClZVtVCZ8BGutwoYFq4tJzTFO-SSJM9bwGBjjMec5TFHVmBV5KOhst_skUL02Q4fea2uqocTy5my2iLt8m9SXZ_1m4Rfns8X8ZN4W1pwupdnmyfXti7i7eLo6iHoCR6gqoKjk-XTCciFyfsymWcrS7HOE6j8t7gIG-n2b7x8nA89s.aw3zWA.LFmBqi0_f33KXRmonX7nc9YdtuE; HttpOnly; Path=/; SameSite=Lax
```

at body, line 23, column 95, char 1401: expected "…TRlMjhiZjVmMjUi.⟨⟩", got "…TRlMjhiZjVmMjUi.⟨a⟩w3zWA.-kknwND7TW…"

body:

```diff
  ⋮
      <link href="/static/css/hookwise-console.css?v=5eb33b94e179" rel="stylesheet">
      <meta name="hookwise-logo-url" content="/static/img/logo.png?v=6bac096cb166">
      <meta name="hookwise-ticket-url-template" content="http://127.0.0.1:35199/v4_6_release/services/system_io/Service/fv_sr100_request.rails?service_recid={ticket_id}">
-     <meta name="csrf-token" content="IjE4ODJhODgxNGYyYTgwY2IwNTM2ZWI1NWM0M2MxMTRlMjhiZjVmMjUi.[..]Q.[..]">
+     <meta name="csrf-token" content="IjE4ODJhODgxNGYyYTgwY2IwNTM2ZWI1NWM0M2MxMTRlMjhiZjVmMjUi.aw3zWA.-kknwND7TWyTQ3gWwuKFjt4dSok">
      <meta name="hw-account" content="[..]">
      
      <meta name="hw-perms" content="audit:read dashboard:read endpoint:archive endpoint:read endpoint:test endpoint:write history:delete history:read history:retry secret:reveal secret:rotate settings:read settings:write tenantmap:read tenantmap:write user:manage user:read">
  ⋮
  </head>
  
  <body class="" hx-boost="true"
-     hx-headers='{"X-CSRFToken": "IjE4ODJhODgxNGYyYTgwY2IwNTM2ZWI1NWM0M2MxMTRlMjhiZjVmMjUi.[..]Q.[..]"}'>
+     hx-headers='{"X-CSRFToken": "IjE4ODJhODgxNGYyYTgwY2IwNTM2ZWI1NWM0M2MxMTRlMjhiZjVmMjUi.aw3zWA.-kknwND7TWyTQ3gWwuKFjt4dSok"}'>
      
      
  <svg xmlns="http://www.w3.org/2000/svg" class="hw-sprite" aria-hidden="true" focusable="false">
  ⋮
                  </a>
                  
                  <form action="/logout" method="POST" hx-boost="false" style="display: contents">
-                     <input type="hidden" name="csrf_token" value="IjE4ODJhODgxNGYyYTgwY2IwNTM2ZWI1NWM0M2MxMTRlMjhiZjVmMjUi.[..]Q.[..]">
+                     <input type="hidden" name="csrf_token" value="IjE4ODJhODgxNGYyYTgwY2IwNTM2ZWI1NWM0M2MxMTRlMjhiZjVmMjUi.aw3zWA.-kknwND7TWyTQ3gWwuKFjt4dSok">
                      <button type="submit" class="nav-link nav-logout">
                          
  <svg class="nav-icon" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true" focusable="false">
  ⋮
                          <form action="/tenantmap/delete/map-contoso-0001" method="POST" hx-boost="false"
                              class="d-inline hw-confirm-mapping-delete"
                              data-mapping-label="contoso.com, contoso.onmicrosoft.com">
-                             <input type="hidden" name="csrf_token" value="IjE4ODJhODgxNGYyYTgwY2IwNTM2ZWI1NWM0M2MxMTRlMjhiZjVmMjUi.[..]Q.[..]">
+                             <input type="hidden" name="csrf_token" value="IjE4ODJhODgxNGYyYTgwY2IwNTM2ZWI1NWM0M2MxMTRlMjhiZjVmMjUi.aw3zWA.-kknwND7TWyTQ3gWwuKFjt4dSok">
                              <button type="button" class="btn btn-sm btn-link text-danger p-0 text-decoration-none" data-braucht="tenantmap:write"
                                  data-tooltip="Delete Mapping" aria-label="Delete mapping" onclick="confirmMappingDelete(this)">
                                  <svg class="hw-icon" width="16" height="16" aria-hidden="true" focusable="false"><use href="#i-trash-fill"></use></svg>
  ⋮
                          <form action="/tenantmap/delete/map-legacy-0001" method="POST" hx-boost="false"
                              class="d-inline hw-confirm-mapping-delete"
                              data-mapping-label="Fabrikam.Example">
-                             <input type="hidden" name="csrf_token" value="IjE4ODJhODgxNGYyYTgwY2IwNTM2ZWI1NWM0M2MxMTRlMjhiZjVmMjUi.[..]Q.[..]">
+                             <input type="hidden" name="csrf_token" value="IjE4ODJhODgxNGYyYTgwY2IwNTM2ZWI1NWM0M2MxMTRlMjhiZjVmMjUi.aw3zWA.-kknwND7TWyTQ3gWwuKFjt4dSok">
                              <button type="button" class="btn btn-sm btn-link text-danger p-0 text-decoration-none" data-braucht="tenantmap:write"
                                  data-tooltip="Delete Mapping" aria-label="Delete mapping" onclick="confirmMappingDelete(this)">
                                  <svg class="hw-icon" width="16" height="16" aria-hidden="true" focusable="false"><use href="#i-trash-fill"></use></svg>
  ⋮
                          <form action="/tenantmap/delete/map-restored-0001" method="POST" hx-boost="false"
                              class="d-inline hw-confirm-mapping-delete"
                              data-mapping-label="restored.example">
-                             <input type="hidden" name="csrf_token" value="IjE4ODJhODgxNGYyYTgwY2IwNTM2ZWI1NWM0M2MxMTRlMjhiZjVmMjUi.[..]Q.[..]">
+                             <input type="hidden" name="csrf_token" value="IjE4ODJhODgxNGYyYTgwY2IwNTM2ZWI1NWM0M2MxMTRlMjhiZjVmMjUi.aw3zWA.-kknwND7TWyTQ3gWwuKFjt4dSok">
                              <button type="button" class="btn btn-sm btn-link text-danger p-0 text-decoration-none" data-braucht="tenantmap:write"
                                  data-tooltip="Delete Mapping" aria-label="Delete mapping" onclick="confirmMappingDelete(this)">
                                  <svg class="hw-icon" width="16" height="16" aria-hidden="true" focusable="false"><use href="#i-trash-fill"></use></svg>
  ⋮
                  <button type="button" class="btn-close btn-close-white" data-bs-dismiss="modal" aria-label="Close add mapping dialog"></button>
              </div>
              <form action="/tenantmap/add" method="POST" hx-boost="false">
-                     <input type="hidden" name="csrf_token" value="IjE4ODJhODgxNGYyYTgwY2IwNTM2ZWI1NWM0M2MxMTRlMjhiZjVmMjUi.[..]Q.[..]">
+                     <input type="hidden" name="csrf_token" value="IjE4ODJhODgxNGYyYTgwY2IwNTM2ZWI1NWM0M2MxMTRlMjhiZjVmMjUi.aw3zWA.-kknwND7TWyTQ3gWwuKFjt4dSok">
                      <div class="mb-3">
                          <label for="add_tenant_values" class="small text-secondary fw-bold text-uppercase ls-1 mb-2">Tenant Values</label>
                          <textarea id="add_tenant_values" name="tenant_values" rows="6"
  ⋮
                  <button type="button" class="btn-close btn-close-white" data-bs-dismiss="modal" aria-label="Close edit mapping dialog"></button>
              </div>
              <form id="editMappingForm" method="POST" action="/tenantmap/edit/0" hx-boost="false">
-                     <input type="hidden" name="csrf_token" value="IjE4ODJhODgxNGYyYTgwY2IwNTM2ZWI1NWM0M2MxMTRlMjhiZjVmMjUi.[..]Q.[..]">
+                     <input type="hidden" name="csrf_token" value="IjE4ODJhODgxNGYyYTgwY2IwNTM2ZWI1NWM0M2MxMTRlMjhiZjVmMjUi.aw3zWA.-kknwND7TWyTQ3gWwuKFjt4dSok">
                      <div class="mb-3">
                          <label for="edit_tenant_values" class="small text-secondary fw-bold text-uppercase ls-1 mb-2">Tenant Values</label>
                          <textarea id="edit_tenant_values" name="tenant_values" rows="6"
  ⋮
```
