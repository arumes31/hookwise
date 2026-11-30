# App replay

Build: `rust/app/target/debug/run-original`

Passed: 305/591

Fallback rate: 0.0% (0/591 cases answered by the original)

## Distinct differences

| Cases | Id | Where | Kind |
| ---: | --- | --- | --- |
| 247 | `e06d529c` | `header set-cookie` | text |
| 117 | `6b521040` | `body` | text |
| 1 | `d8abf081` | `body $.points[].average_latency` | value |
| 1 | `41de645c` | `body $.response_ms` | value |

## Failing cases

### 123-analytics-30d-berlin

Arguments: `GET '/api/dashboard/analytics?range=30d&timezone=Europe/Berlin'`

at body $.points[1].average_latency (value): expected 0.67, got 0.838

body:

```diff
- {"endpoint_activity":[{"failed":5,"id":"cfg-alpha-0000000000000000000000000000000000000000000000000001","name":"Alpha uptime","processed":11},{"failed":0,"id":"cfg-charlie-000000000000000000000000000000000000000000000000003","name":"Charlie heartbeat","processed":3}],"points":[{"anomaly":false,"average_latency":0.25,"busiest":false,"failed":0,"failure_rate":0.0,"highest_failure":false,"label":"2026-11-28","p50":0.25,"p95":0.25,"p99":0.25,"processed":1,"successful":1,"volume":1},{"anomaly":false,"average_latency":0.67,"busiest":true,"failed":5,"failure_rate":38.5,"highest_failure":true,"label":"2026-11-30","p50":0.5,"p95":1.45,"p99":1.49,"processed":4,"successful":6,"volume":13}],"range":"30d","timezone":"Europe/Berlin","updated_at":"[..]"}
+ {"endpoint_activity":[{"failed":5,"id":"cfg-alpha-0000000000000000000000000000000000000000000000000001","name":"Alpha uptime","processed":11},{"failed":0,"id":"cfg-charlie-000000000000000000000000000000000000000000000000003","name":"Charlie heartbeat","processed":3}],"points":[{"anomaly":false,"average_latency":0.25,"busiest":false,"failed":0,"failure_rate":0.0,"highest_failure":false,"label":"2026-11-28","p50":0.25,"p95":0.25,"p99":0.25,"processed":1,"successful":1,"volume":1},{"anomaly":false,"average_latency":0.838,"busiest":true,"failed":4,"failure_rate":36.4,"highest_failure":false,"label":"2026-11-30","p50":0.875,"p95":1.462,"p99":1.493,"processed":4,"successful":6,"volume":11},{"anomaly":false,"average_latency":0.0,"busiest":false,"failed":1,"failure_rate":50.0,"highest_failure":true,"label":"2026-12-01","p50":0.0,"p95":0.0,"p99":0.0,"processed":0,"successful":0,"volume":2}],"range":"30d","timezone":"Europe/Berlin","updated_at":"[..]"}
```

### 184-api-health-llm-operator

Arguments: `GET /api/health/llm`

at body $.response_ms (value): expected 2, got 4

body:

```diff
- {"model":"unknown","models":[],"response_ms":2,"status":"ok"}
+ {"model":"unknown","models":[],"response_ms":4,"status":"ok"}
```

### 259-export-missing

Arguments: `GET /endpoint/export/cfg-missing`

at body, line 23, column 97, char 1402: expected "…jMjE3ZjA4NjIi.aw⟨3⟩", got "…jMjE3ZjA4NjIi.aw⟨4⟩AcQ.5vW-VqqYyUCW…"

body:

```diff
  ⋮
      <link href="/static/css/hookwise-console.css?v=5eb33b94e179" rel="stylesheet">
      <meta name="hookwise-logo-url" content="/static/img/logo.png?v=6bac096cb166">
      <meta name="hookwise-ticket-url-template" content="http://127.0.0.1:38923/v4_6_release/services/system_io/Service/fv_sr100_request.rails?service_recid={ticket_id}">
-     <meta name="csrf-token" content="IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw3[..]">
+     <meta name="csrf-token" content="IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw4AcQ.5vW-VqqYyUCW1TWc3i9ffWT6efY">
      <meta name="hw-account" content="[..]">
      
      <meta name="hw-perms" content="audit:read dashboard:read endpoint:archive endpoint:read endpoint:test endpoint:write history:delete history:read history:retry secret:reveal secret:rotate settings:read settings:write tenantmap:read tenantmap:write user:manage user:read">
  ⋮
  </head>
  
  <body class="" hx-boost="true"
-     hx-headers='{"X-CSRFToken": "IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw3[..]"}'>
+     hx-headers='{"X-CSRFToken": "IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw4AcQ.5vW-VqqYyUCW1TWc3i9ffWT6efY"}'>
      
      
  <svg xmlns="http://www.w3.org/2000/svg" class="hw-sprite" aria-hidden="true" focusable="false">
  ⋮
                  </a>
                  
                  <form action="/logout" method="POST" hx-boost="false" style="display: contents">
-                     <input type="hidden" name="csrf_token" value="IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw3[..]">
+                     <input type="hidden" name="csrf_token" value="IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw4AcQ.5vW-VqqYyUCW1TWc3i9ffWT6efY">
                      <button type="submit" class="nav-link nav-logout">
                          
  <svg class="nav-icon" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true" focusable="false">
  ⋮
```

### 272-archive

Arguments: `POST /endpoint/archive/cfg-ep-echo-0000000000000000000000000000000000000000000000000005`

at header set-cookie, line 1, column 536, char 535: expected "…SwVfb2B_Gq3dA.aw⟨3⟩", got "…SwVfb2B_Gq3dA.aw⟨4⟩Adg.sC4KdR0bEB16…"

header set-cookie:

```diff
- session=.eJyVUkFu2zAQ_IrAs2VIkURZuuXgukUvBdImMBpDWJHLiIhEuuTKgRvk76UUCzWaU0_kDHZ2Z5Z8ZY3qwXfoWf3zlUUUDjag9_CEbMW2Rh6tNhQ9sq3obOQsAeEji8CJTp9QrqO9HSMBJnLoyTqMNEVgzqQHXLPD22HFYKSu8XZ0AlnNeiugZ-_s74-08E41ZJ_RBHJTVTIRFYhM8ARVm2dVJlWpOOS8VcBVJmSVSh50R3TDFCH0lZpqhyADK0Oy1oKTC4GXPPXF_zX1bwmFQNf4xWmaBJ2egp6X-r-Q3DlgjyJcAzzhnGjB8-ZmTKTNk1_0hAYMDXD8SLxPPFzSNXi0omP1zYJHLcOSEl5AqgoZ801WxHmSYFwlUsWtKtosb1Uq8yJ0dbaf9jx6dLMJ77U1zdxh92XXvzw_fMfNjn_G-5O73d_t9vD1rr0vf3z7lZw-0TbmD0VR-iupJ3CEsoHwZdKy4kkZnqtal2myKXi5mic1_-NwEhgYJpc2BISwVfb2B_Gq3dA.aw3[..]; HttpOnly; Path=/; SameSite=Lax
+ session=.eJyVUkFu2zAQ_IrAs2VIkURZuuXgukUvBdImMBpDWJHLiIhEuuTKgRvk76UUCzWaU0_kDHZ2Z5Z8ZY3qwXfoWf3zlUUUDjag9_CEbMW2Rh6tNhQ9sq3obOQsAeEji8CJTp9QrqO9HSMBJnLoyTqMNEVgzqQHXLPD22HFYKSu8XZ0AlnNeiugZ-_s74-08E41ZJ_RBHJTVTIRFYhM8ARVm2dVJlWpOOS8VcBVJmSVSh50R3TDFCH0lZpqhyADK0Oy1oKTC4GXPPXF_zX1bwmFQNf4xWmaBJ2egp6X-r-Q3DlgjyJcAzzhnGjB8-ZmTKTNk1_0hAYMDXD8SLxPPFzSNXi0omP1zYJHLcOSEl5AqgoZ801WxHmSYFwlUsWtKtosb1Uq8yJ0dbaf9jx6dLMJ77U1zdxh92XXvzw_fMfNjn_G-5O73d_t9vD1rr0vf3z7lZw-0TbmD0VR-iupJ3CEsoHwZdKy4kkZnqtal2myKXi5mic1_-NwEhgYJpc2BISwVfb2B_Gq3dA.aw4Adg.sC4KdR0bEB16Gi_l02Z-VfNAYK8; HttpOnly; Path=/; SameSite=Lax
```

### 274-archive-missing

Arguments: `POST /endpoint/archive/cfg-missing`

at body, line 23, column 97, char 1402: expected "…jMjE3ZjA4NjIi.aw⟨3⟩", got "…jMjE3ZjA4NjIi.aw⟨4⟩Adw.ZoCrYVnPAnBz…"

body:

```diff
  ⋮
      <link href="/static/css/hookwise-console.css?v=5eb33b94e179" rel="stylesheet">
      <meta name="hookwise-logo-url" content="/static/img/logo.png?v=6bac096cb166">
      <meta name="hookwise-ticket-url-template" content="http://127.0.0.1:38923/v4_6_release/services/system_io/Service/fv_sr100_request.rails?service_recid={ticket_id}">
-     <meta name="csrf-token" content="IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw3[..]">
+     <meta name="csrf-token" content="IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw4Adw.ZoCrYVnPAnBzHvrxpaR24rA2LVQ">
      <meta name="hw-account" content="[..]">
      
      <meta name="hw-perms" content="audit:read dashboard:read endpoint:archive endpoint:read endpoint:test endpoint:write history:delete history:read history:retry secret:reveal secret:rotate settings:read settings:write tenantmap:read tenantmap:write user:manage user:read">
  ⋮
  </head>
  
  <body class="" hx-boost="true"
-     hx-headers='{"X-CSRFToken": "IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw3[..]"}'>
+     hx-headers='{"X-CSRFToken": "IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw4Adw.ZoCrYVnPAnBzHvrxpaR24rA2LVQ"}'>
      
      
  <svg xmlns="http://www.w3.org/2000/svg" class="hw-sprite" aria-hidden="true" focusable="false">
  ⋮
                  </a>
                  
                  <form action="/logout" method="POST" hx-boost="false" style="display: contents">
-                     <input type="hidden" name="csrf_token" value="IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw3[..]">
+                     <input type="hidden" name="csrf_token" value="IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw4Adw.ZoCrYVnPAnBzHvrxpaR24rA2LVQ">
                      <button type="submit" class="nav-link nav-logout">
                          
  <svg class="nav-icon" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true" focusable="false">
  ⋮
```

### 275-restore

Arguments: `POST /endpoint/restore/cfg-ep-delta-000000000000000000000000000000000000000000000000004`

at header set-cookie, line 1, column 541, char 540: expected "…YTi7ffgPzBOmr.aw⟨3⟩", got "…YTi7ffgPzBOmr.aw⟨4⟩Adw.q3nXoTttlWL2…"

header set-cookie:

```diff
- session=.eJyVUstu2zAQ_BWBpwaIApHW-5wUqIP21KJpGoNYiyuLiEQK5DpBGuTfS8lW7banXEjOYGc5s-Qrk20PvkPP6p-vLKKwsQG9hx2yS3Zj1Gi1oeiBXWNPEIFrOv2E6oFFDj1Zhyr6MMLeo7q4Ypu3zSWDPXXS271rkNWstw307MD--p9uvGsl2Uc0geSJaDlw2ApRJsDztORKFTzLeBHWpBG8aJMyF0E3ohsmy6Gv0lQ7BBVYFZJsLTi1EHj0Xx99n1P_llDIc46fnaZJ0Okp50utsMe_iGODEyT3ErDHJhwDfMI54oItwSz3SKTNzi_6P3i5kNCAoQHGpeJELCVh3q4ewBxeaUZz7eY4GYmjbTpWiwXvtQoDRtVUGQDEiqcQp0Wbx9tkBbHI2nSVtkWRVkno52w_vRGoQZvZoPfaGjm3uP-4_nIPIh4reesl_egzkYPh2d1uFd_lX0uD3_j3T-ty_fz5TOoJHKGSEP4XL6o8Kcqqqq4yUaRJeQgg3-NwEhgYTi7ffgPzBOmr.aw3[..]; HttpOnly; Path=/; SameSite=Lax
+ session=.eJyVUstu2zAQ_BWBpwaIApHW-5wUqIP21KJpGoNYiyuLiEQK5DpBGuTfS8lW7banXEjOYGc5s-Qrk20PvkPP6p-vLKKwsQG9hx2yS3Zj1Gi1oeiBXWNPEIFrOv2E6oFFDj1Zhyr6MMLeo7q4Ypu3zSWDPXXS271rkNWstw307MD--p9uvGsl2Uc0geSJaDlw2ApRJsDztORKFTzLeBHWpBG8aJMyF0E3ohsmy6Gv0lQ7BBVYFZJsLTi1EHj0Xx99n1P_llDIc46fnaZJ0Okp50utsMe_iGODEyT3ErDHJhwDfMI54oItwSz3SKTNzi_6P3i5kNCAoQHGpeJELCVh3q4ewBxeaUZz7eY4GYmjbTpWiwXvtQoDRtVUGQDEiqcQp0Wbx9tkBbHI2nSVtkWRVkno52w_vRGoQZvZoPfaGjm3uP-4_nIPIh4reesl_egzkYPh2d1uFd_lX0uD3_j3T-ty_fz5TOoJHKGSEP4XL6o8Kcqqqq4yUaRJeQgg3-NwEhgYTi7ffgPzBOmr.aw4Adw.q3nXoTttlWL227Z1XY65ta6tyjE; HttpOnly; Path=/; SameSite=Lax
```

### 276-restore-not-archived

Arguments: `POST /endpoint/restore/cfg-ep-charlie-0000000000000000000000000000000000000000000000003`

at header set-cookie, line 1, column 545, char 544: expected "…GhrPLl1_3AelQ.aw⟨3⟩", got "…GhrPLl1_3AelQ.aw⟨4⟩AeA.6scBKFMPU8mX…"

header set-cookie:

```diff
- session=.eJyVUsFu1DAU_JXIJ5CaKvYmcZIrAolFcAJRSlfWW_tlYzWxg-20KlX_HSe7YRc4cbE9ozfPM89-JqLtwXfoSfP9mSQhbmRA7-GA5Iq8NWq02oTkjrzpwPUakx-Tlvd3JHHog3WoklcjTB7V62uye9ldEZhCJ7ydnETSkN5K6MmR_fkvLb1rRbD3aCJJM9ZSoLBnrMqAlnlFleK0KCiPayYZ5W1WlSzqRnTD7Dj2VTo0DkFFVsUgewtOrQSe7DfgZKcf8JL6uyTEPJf40ekwCzo953xqFPb4B3FqcIbBPUXsUcZjhA-4RFyxDbDIPYagzcGv-t94vTCgARMGGNeKM7GWxHm7ZgBzfKQFLbW702QEjlZ2pGErnrSKA0Yl6wIAUkVzSHPeluk-20DKijbf5C3neZ3Ffs728xuBGrRZDHqvrRFLi9t320-3wNKxFh-8CN_6gpVgaHFz2KQ35efK4Bf69f222j5-vJD6AC6gEhC_F-V1mfGqruvrgvE8q44BxP84nAUGhrPLl1_3AelQ.aw3[..]; HttpOnly; Path=/; SameSite=Lax
+ session=.eJyVUsFu1DAU_JXIJ5CaKvYmcZIrAolFcAJRSlfWW_tlYzWxg-20KlX_HSe7YRc4cbE9ozfPM89-JqLtwXfoSfP9mSQhbmRA7-GA5Iq8NWq02oTkjrzpwPUakx-Tlvd3JHHog3WoklcjTB7V62uye9ldEZhCJ7ydnETSkN5K6MmR_fkvLb1rRbD3aCJJM9ZSoLBnrMqAlnlFleK0KCiPayYZ5W1WlSzqRnTD7Dj2VTo0DkFFVsUgewtOrQSe7DfgZKcf8JL6uyTEPJf40ekwCzo953xqFPb4B3FqcIbBPUXsUcZjhA-4RFyxDbDIPYagzcGv-t94vTCgARMGGNeKM7GWxHm7ZgBzfKQFLbW702QEjlZ2pGErnrSKA0Yl6wIAUkVzSHPeluk-20DKijbf5C3neZ3Ffs728xuBGrRZDHqvrRFLi9t320-3wNKxFh-8CN_6gpVgaHFz2KQ35efK4Bf69f222j5-vJD6AC6gEhC_F-V1mfGqruvrgvE8q44BxP84nAUGhrPLl1_3AelQ.aw4AeA.6scBKFMPU8mXdZ2G_YhI0mm92Hk; HttpOnly; Path=/; SameSite=Lax
```

### 277-clone

Arguments: `POST /endpoint/clone/cfg-ep-charlie-0000000000000000000000000000000000000000000000003`

at header set-cookie, line 1, column 547, char 546: expected "…Ocq334Bdl7qog.aw⟨3⟩", got "…Ocq334Bdl7qog.aw⟨4⟩AeA.8GkKpan-dvx8…"

header set-cookie:

```diff
- session=.eJyVUtFu2yAU_RWX57oyxDa2X6dNWqbuadW6rpF1A9cxKgYPcKus6r-POPGSbU97Ac7ROYd7L7ySttPge_Sk-f5KkhA3MqD3sENyTd4bOVplQvJI3vXgtMLkx6TE0yNJhLYGZeInIaK8m7TeX5HN2-aawBT61tvJCSQN0VaAJkf257-08K5rg31CE0masY4ChS1jVQa0zCsqJadFQXlcM8Eo77KqZNE3ohsONcdcqULjEGRkZWxla8HJhcBTAw040atnvKT-lgT04RK_OBUOhl75YN2-kajxD-IUcIbB7SP2KOIxwmecW1ywDTDbPYagzM4v_t94uTCgARMGGBfFmVgkk0fXDGCOzzSjWbs5TabF0YqeNGzBk5JxwChFXQBAKmkOac67Mt1mK0hZ0eWrvOM8r7OY56w-vBHIQZm5QO-VNe0c8fBh_fkBWDrW7Sffhm-6YCUYWtzvVul9-aUyeEe_flxX65fbC6sP4ALKFuIHo7wuM17VdX1TMJ5n1bGB9n8qPBgMDOcq334Bdl7qog.aw3[..]; HttpOnly; Path=/; SameSite=Lax
+ session=.eJyVUtFu2yAU_RWX57oyxDa2X6dNWqbuadW6rpF1A9cxKgYPcKus6r-POPGSbU97Ac7ROYd7L7ySttPge_Sk-f5KkhA3MqD3sENyTd4bOVplQvJI3vXgtMLkx6TE0yNJhLYGZeInIaK8m7TeX5HN2-aawBT61tvJCSQN0VaAJkf257-08K5rg31CE0masY4ChS1jVQa0zCsqJadFQXlcM8Eo77KqZNE3ohsONcdcqULjEGRkZWxla8HJhcBTAw040atnvKT-lgT04RK_OBUOhl75YN2-kajxD-IUcIbB7SP2KOIxwmecW1ywDTDbPYagzM4v_t94uTCgARMGGBfFmVgkk0fXDGCOzzSjWbs5TabF0YqeNGzBk5JxwChFXQBAKmkOac67Mt1mK0hZ0eWrvOM8r7OY56w-vBHIQZm5QO-VNe0c8fBh_fkBWDrW7Sffhm-6YCUYWtzvVul9-aUyeEe_flxX65fbC6sP4ALKFuIHo7wuM17VdX1TMJ5n1bGB9n8qPBgMDOcq334Bdl7qog.aw4AeA.8GkKpan-dvx8Mkk0CeFrCNwNSl8; HttpOnly; Path=/; SameSite=Lax
```

### 279-clone-missing

Arguments: `POST /endpoint/clone/cfg-missing`

at body, line 23, column 97, char 1402: expected "…jMjE3ZjA4NjIi.aw⟨3⟩", got "…jMjE3ZjA4NjIi.aw⟨4⟩AeQ.EnhsXM_QU9Fl…"

body:

```diff
  ⋮
      <link href="/static/css/hookwise-console.css?v=5eb33b94e179" rel="stylesheet">
      <meta name="hookwise-logo-url" content="/static/img/logo.png?v=6bac096cb166">
      <meta name="hookwise-ticket-url-template" content="http://127.0.0.1:38923/v4_6_release/services/system_io/Service/fv_sr100_request.rails?service_recid={ticket_id}">
-     <meta name="csrf-token" content="IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw3[..]">
+     <meta name="csrf-token" content="IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw4AeQ.EnhsXM_QU9FlY7dfsv2P8CGixNQ">
      <meta name="hw-account" content="[..]">
      
      <meta name="hw-perms" content="audit:read dashboard:read endpoint:archive endpoint:read endpoint:test endpoint:write history:delete history:read history:retry secret:reveal secret:rotate settings:read settings:write tenantmap:read tenantmap:write user:manage user:read">
  ⋮
  </head>
  
  <body class="" hx-boost="true"
-     hx-headers='{"X-CSRFToken": "IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw3[..]"}'>
+     hx-headers='{"X-CSRFToken": "IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw4AeQ.EnhsXM_QU9FlY7dfsv2P8CGixNQ"}'>
      
      
  <svg xmlns="http://www.w3.org/2000/svg" class="hw-sprite" aria-hidden="true" focusable="false">
  ⋮
                  </a>
                  
                  <form action="/logout" method="POST" hx-boost="false" style="display: contents">
-                     <input type="hidden" name="csrf_token" value="IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw3[..]">
+                     <input type="hidden" name="csrf_token" value="IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw4AeQ.EnhsXM_QU9FlY7dfsv2P8CGixNQ">
                      <button type="submit" class="nav-link nav-logout">
                          
  <svg class="nav-icon" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true" focusable="false">
  ⋮
```

### 298-edit-stale-placeholder

Arguments: `POST /endpoint/edit/cfg-ep-echo-0000000000000000000000000000000000000000000000000005`

at body, line 23, column 97, char 1407: expected "…jMjE3ZjA4NjIi.aw⟨3⟩", got "…jMjE3ZjA4NjIi.aw⟨4⟩AgQ.qpxoJscIUjtK…"

body:

```diff
  ⋮
      <link href="/static/css/hookwise-console.css?v=5eb33b94e179" rel="stylesheet">
      <meta name="hookwise-logo-url" content="/static/img/logo.png?v=6bac096cb166">
      <meta name="hookwise-ticket-url-template" content="http://127.0.0.1:38923/v4_6_release/services/system_io/Service/fv_sr100_request.rails?service_recid={ticket_id}">
-     <meta name="csrf-token" content="IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw3[..]">
+     <meta name="csrf-token" content="IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw4AgQ.qpxoJscIUjtKtsGb7O-gUDRhX4o">
      <meta name="hw-account" content="[..]">
      
      <meta name="hw-perms" content="audit:read dashboard:read endpoint:archive endpoint:read endpoint:test endpoint:write history:delete history:read history:retry secret:reveal secret:rotate settings:read settings:write tenantmap:read tenantmap:write user:manage user:read">
  ⋮
  </head>
  
  <body class="" hx-boost="true"
-     hx-headers='{"X-CSRFToken": "IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw3[..]"}'>
+     hx-headers='{"X-CSRFToken": "IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw4AgQ.qpxoJscIUjtKtsGb7O-gUDRhX4o"}'>
      
      
  <svg xmlns="http://www.w3.org/2000/svg" class="hw-sprite" aria-hidden="true" focusable="false">
  ⋮
                  </a>
                  
                  <form action="/logout" method="POST" hx-boost="false" style="display: contents">
-                     <input type="hidden" name="csrf_token" value="IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw3[..]">
+                     <input type="hidden" name="csrf_token" value="IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw4AgQ.qpxoJscIUjtKtsGb7O-gUDRhX4o">
                      <button type="submit" class="nav-link nav-logout">
                          
  <svg class="nav-icon" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true" focusable="false">
  ⋮
              </div>
              <div class="card-body p-4">
                  <form method="POST" id="endpoint-form" hx-boost="false">
-                     <input type="hidden" name="csrf_token" value="IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw3[..]"
+                     <input type="hidden" name="csrf_token" value="IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw4AgQ.qpxoJscIUjtKtsGb7O-gUDRhX4o"
                          data-autosave="ignore" />
  
                      
  ⋮
```

### 300-history-admin

Arguments: `GET /history`

at body, line 23, column 97, char 1401: expected "…jMjE3ZjA4NjIi.aw⟨3⟩", got "…jMjE3ZjA4NjIi.aw⟨4⟩AgQ.qpxoJscIUjtK…"

body:

```diff
  ⋮
      <link href="/static/css/hookwise-console.css?v=5eb33b94e179" rel="stylesheet">
      <meta name="hookwise-logo-url" content="/static/img/logo.png?v=6bac096cb166">
      <meta name="hookwise-ticket-url-template" content="http://127.0.0.1:38923/v4_6_release/services/system_io/Service/fv_sr100_request.rails?service_recid={ticket_id}">
-     <meta name="csrf-token" content="IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw3[..]">
+     <meta name="csrf-token" content="IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw4AgQ.qpxoJscIUjtKtsGb7O-gUDRhX4o">
      <meta name="hw-account" content="[..]">
      
      <meta name="hw-perms" content="audit:read dashboard:read endpoint:archive endpoint:read endpoint:test endpoint:write history:delete history:read history:retry secret:reveal secret:rotate settings:read settings:write tenantmap:read tenantmap:write user:manage user:read">
  ⋮
  </head>
  
  <body class="" hx-boost="true"
-     hx-headers='{"X-CSRFToken": "IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw3[..]"}'>
+     hx-headers='{"X-CSRFToken": "IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw4AgQ.qpxoJscIUjtKtsGb7O-gUDRhX4o"}'>
      
      
  <svg xmlns="http://www.w3.org/2000/svg" class="hw-sprite" aria-hidden="true" focusable="false">
  ⋮
                  </a>
                  
                  <form action="/logout" method="POST" hx-boost="false" style="display: contents">
-                     <input type="hidden" name="csrf_token" value="IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw3[..]">
+                     <input type="hidden" name="csrf_token" value="IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw4AgQ.qpxoJscIUjtKtsGb7O-gUDRhX4o">
                      <button type="submit" class="nav-link nav-logout">
                          
  <svg class="nav-icon" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true" focusable="false">
  ⋮
```

### 301-history-viewer

Arguments: `GET /history`

at body, line 23, column 97, char 1401: expected "…lMTI0ZTk4ZDEi.aw⟨3⟩", got "…lMTI0ZTk4ZDEi.aw⟨4⟩Agg.sYbbWUsONj7V…"

body:

```diff
  ⋮
      <link href="/static/css/hookwise-console.css?v=5eb33b94e179" rel="stylesheet">
      <meta name="hookwise-logo-url" content="/static/img/logo.png?v=6bac096cb166">
      <meta name="hookwise-ticket-url-template" content="http://127.0.0.1:38923/v4_6_release/services/system_io/Service/fv_sr100_request.rails?service_recid={ticket_id}">
-     <meta name="csrf-token" content="IjRjMTVkNjU1ZmVmYjQ0NGJkODYwZjlmMjU2OGY1YjRlMTI0ZTk4ZDEi.aw3[..]">
+     <meta name="csrf-token" content="IjRjMTVkNjU1ZmVmYjQ0NGJkODYwZjlmMjU2OGY1YjRlMTI0ZTk4ZDEi.aw4Agg.sYbbWUsONj7V14O83NPJKYsu9TA">
      <meta name="hw-account" content="[..]">
      
      <meta name="hw-perms" content="dashboard:read endpoint:read history:read settings:read tenantmap:read">
  ⋮
  </head>
  
  <body class="" hx-boost="true"
-     hx-headers='{"X-CSRFToken": "IjRjMTVkNjU1ZmVmYjQ0NGJkODYwZjlmMjU2OGY1YjRlMTI0ZTk4ZDEi.aw3[..]"}'>
+     hx-headers='{"X-CSRFToken": "IjRjMTVkNjU1ZmVmYjQ0NGJkODYwZjlmMjU2OGY1YjRlMTI0ZTk4ZDEi.aw4Agg.sYbbWUsONj7V14O83NPJKYsu9TA"}'>
      
      
  <svg xmlns="http://www.w3.org/2000/svg" class="hw-sprite" aria-hidden="true" focusable="false">
  ⋮
                  </a>
                  
                  <form action="/logout" method="POST" hx-boost="false" style="display: contents">
-                     <input type="hidden" name="csrf_token" value="IjRjMTVkNjU1ZmVmYjQ0NGJkODYwZjlmMjU2OGY1YjRlMTI0ZTk4ZDEi.aw3[..]">
+                     <input type="hidden" name="csrf_token" value="IjRjMTVkNjU1ZmVmYjQ0NGJkODYwZjlmMjU2OGY1YjRlMTI0ZTk4ZDEi.aw4Agg.sYbbWUsONj7V14O83NPJKYsu9TA">
                      <button type="submit" class="nav-link nav-logout">
                          
  <svg class="nav-icon" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true" focusable="false">
  ⋮
```

### 303-history-filters

Arguments: `GET '/history?status=failed&endpoint_id=cfg-alpha-0000000000000000000000000000000000000000000000000001&search=req'`

at body, line 23, column 97, char 1401: expected "…2ZjNjZDkxZDYi.aw⟨3⟩", got "…2ZjNjZDkxZDYi.aw⟨4⟩Agg.LNy5m0MPB-0x…"

body:

```diff
  ⋮
      <link href="/static/css/hookwise-console.css?v=5eb33b94e179" rel="stylesheet">
      <meta name="hookwise-logo-url" content="/static/img/logo.png?v=6bac096cb166">
      <meta name="hookwise-ticket-url-template" content="http://127.0.0.1:38923/v4_6_release/services/system_io/Service/fv_sr100_request.rails?service_recid={ticket_id}">
-     <meta name="csrf-token" content="Ijg5OWQwYzlhYzNjNjBlZmI0MzkzZGY3ZjZhNDZiZmE2ZjNjZDkxZDYi.aw3[..]">
+     <meta name="csrf-token" content="Ijg5OWQwYzlhYzNjNjBlZmI0MzkzZGY3ZjZhNDZiZmE2ZjNjZDkxZDYi.aw4Agg.LNy5m0MPB-0xTLTN20-W1sXM9KE">
      <meta name="hw-account" content="[..]">
      
      <meta name="hw-perms" content="audit:read dashboard:read endpoint:archive endpoint:read endpoint:test endpoint:write history:read history:retry secret:reveal secret:rotate settings:read tenantmap:read tenantmap:write">
  ⋮
  </head>
  
  <body class="" hx-boost="true"
-     hx-headers='{"X-CSRFToken": "Ijg5OWQwYzlhYzNjNjBlZmI0MzkzZGY3ZjZhNDZiZmE2ZjNjZDkxZDYi.aw3[..]"}'>
+     hx-headers='{"X-CSRFToken": "Ijg5OWQwYzlhYzNjNjBlZmI0MzkzZGY3ZjZhNDZiZmE2ZjNjZDkxZDYi.aw4Agg.LNy5m0MPB-0xTLTN20-W1sXM9KE"}'>
      
      
  <svg xmlns="http://www.w3.org/2000/svg" class="hw-sprite" aria-hidden="true" focusable="false">
  ⋮
                  </a>
                  
                  <form action="/logout" method="POST" hx-boost="false" style="display: contents">
-                     <input type="hidden" name="csrf_token" value="Ijg5OWQwYzlhYzNjNjBlZmI0MzkzZGY3ZjZhNDZiZmE2ZjNjZDkxZDYi.aw3[..]">
+                     <input type="hidden" name="csrf_token" value="Ijg5OWQwYzlhYzNjNjBlZmI0MzkzZGY3ZjZhNDZiZmE2ZjNjZDkxZDYi.aw4Agg.LNy5m0MPB-0xTLTN20-W1sXM9KE">
                      <button type="submit" class="nav-link nav-logout">
                          
  <svg class="nav-icon" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true" focusable="false">
  ⋮
```

### 305-history-hx

Arguments: `GET '/history?search=hist'`

at body, line 23, column 97, char 1401: expected "…jMjE3ZjA4NjIi.aw⟨3⟩", got "…jMjE3ZjA4NjIi.aw⟨4⟩Agw.Ec6b73NgStpx…"

body:

```diff
  ⋮
      <link href="/static/css/hookwise-console.css?v=5eb33b94e179" rel="stylesheet">
      <meta name="hookwise-logo-url" content="/static/img/logo.png?v=6bac096cb166">
      <meta name="hookwise-ticket-url-template" content="http://127.0.0.1:38923/v4_6_release/services/system_io/Service/fv_sr100_request.rails?service_recid={ticket_id}">
-     <meta name="csrf-token" content="IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw3[..]">
+     <meta name="csrf-token" content="IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw4Agw.Ec6b73NgStpx0SfBs5VgevHjDmg">
      <meta name="hw-account" content="[..]">
      
      <meta name="hw-perms" content="audit:read dashboard:read endpoint:archive endpoint:read endpoint:test endpoint:write history:delete history:read history:retry secret:reveal secret:rotate settings:read settings:write tenantmap:read tenantmap:write user:manage user:read">
  ⋮
  </head>
  
  <body class="" hx-boost="true"
-     hx-headers='{"X-CSRFToken": "IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw3[..]"}'>
+     hx-headers='{"X-CSRFToken": "IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw4Agw.Ec6b73NgStpx0SfBs5VgevHjDmg"}'>
      
      
  <svg xmlns="http://www.w3.org/2000/svg" class="hw-sprite" aria-hidden="true" focusable="false">
  ⋮
                  </a>
                  
                  <form action="/logout" method="POST" hx-boost="false" style="display: contents">
-                     <input type="hidden" name="csrf_token" value="IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw3[..]">
+                     <input type="hidden" name="csrf_token" value="IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw4Agw.Ec6b73NgStpx0SfBs5VgevHjDmg">
                      <button type="submit" class="nav-link nav-logout">
                          
  <svg class="nav-icon" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true" focusable="false">
  ⋮
```

### 307-history-bad-status

Arguments: `GET '/history?status=bogus'`

at header set-cookie, line 1, column 465, char 464: expected "…B_tTlxycJO85T.aw⟨3⟩", got "…B_tTlxycJO85T.aw⟨4⟩AhA.23AKerFxQU2c…"

header set-cookie:

```diff
- session=.eJyVkUFOwzAQRe-SNUGxm8RJDoBEEaxAlCJkTeNJY5HYkT1tVRB3xw0NLbBiY_l9_T-eGb9HsKFWertxNUZV1NkauuhiVN_-yrV3jST7iiaILOENAwYrzosEWJ4WTCnBsoyJcCY1Z6JJipyH3ICu91H1HOoqTZVDUEFV4NuVBacmAY0arDZUgatbvcVz6beF0NM575ymQ6DVnqzbVwo7_CEcC5yQ3D6wxzpcA25xHHFiSzDGPRJps_ZT_punBwkNGOphmBwnYbJsPLqqBwPrbxq9L8fNSBxs3UYVn3ijVVgwqrrMACBWLIU4FU0er5IZxDxr0lnaCJGWSajnbHf4I1C9NmOD3mtr5FhieTW_WwKPh1LeeElPXcZzMCxbrGfxIr8vDD6wx-t5Md_dnkU9gSNUEiiqmCjzRBRlWV5mXKRJ8TWA_E-Hh4CB_tTlxycJO85T.aw3[..]; HttpOnly; Path=/; SameSite=Lax
+ session=.eJyVkUFOwzAQRe-SNUGxm8RJDoBEEaxAlCJkTeNJY5HYkT1tVRB3xw0NLbBiY_l9_T-eGb9HsKFWertxNUZV1NkauuhiVN_-yrV3jST7iiaILOENAwYrzosEWJ4WTCnBsoyJcCY1Z6JJipyH3ICu91H1HOoqTZVDUEFV4NuVBacmAY0arDZUgatbvcVz6beF0NM575ymQ6DVnqzbVwo7_CEcC5yQ3D6wxzpcA25xHHFiSzDGPRJps_ZT_punBwkNGOphmBwnYbJsPLqqBwPrbxq9L8fNSBxs3UYVn3ijVVgwqrrMACBWLIU4FU0er5IZxDxr0lnaCJGWSajnbHf4I1C9NmOD3mtr5FhieTW_WwKPh1LeeElPXcZzMCxbrGfxIr8vDD6wx-t5Md_dnkU9gSNUEiiqmCjzRBRlWV5mXKRJ8TWA_E-Hh4CB_tTlxycJO85T.aw4AhA.23AKerFxQU2cboRICoVVD5KWPbA; HttpOnly; Path=/; SameSite=Lax
```

at body, line 23, column 97, char 1401: expected "…jMjE3ZjA4NjIi.aw⟨3⟩", got "…jMjE3ZjA4NjIi.aw⟨4⟩AhA.uZum8GkhSsuy…"

body:

```diff
  ⋮
      <link href="/static/css/hookwise-console.css?v=5eb33b94e179" rel="stylesheet">
      <meta name="hookwise-logo-url" content="/static/img/logo.png?v=6bac096cb166">
      <meta name="hookwise-ticket-url-template" content="http://127.0.0.1:38923/v4_6_release/services/system_io/Service/fv_sr100_request.rails?service_recid={ticket_id}">
-     <meta name="csrf-token" content="IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw3[..]">
+     <meta name="csrf-token" content="IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw4AhA.uZum8GkhSsuyFc5fLoWm9uaQpx8">
      <meta name="hw-account" content="[..]">
      
      <meta name="hw-perms" content="audit:read dashboard:read endpoint:archive endpoint:read endpoint:test endpoint:write history:delete history:read history:retry secret:reveal secret:rotate settings:read settings:write tenantmap:read tenantmap:write user:manage user:read">
  ⋮
  </head>
  
  <body class="" hx-boost="true"
-     hx-headers='{"X-CSRFToken": "IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw3[..]"}'>
+     hx-headers='{"X-CSRFToken": "IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw4AhA.uZum8GkhSsuyFc5fLoWm9uaQpx8"}'>
      
      
  <svg xmlns="http://www.w3.org/2000/svg" class="hw-sprite" aria-hidden="true" focusable="false">
  ⋮
                  </a>
                  
                  <form action="/logout" method="POST" hx-boost="false" style="display: contents">
-                     <input type="hidden" name="csrf_token" value="IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw3[..]">
+                     <input type="hidden" name="csrf_token" value="IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw4AhA.uZum8GkhSsuyFc5fLoWm9uaQpx8">
                      <button type="submit" class="nav-link nav-logout">
                          
  <svg class="nav-icon" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true" focusable="false">
  ⋮
```

### 308-history-bad-date

Arguments: `GET '/history?date_from=notadate'`

at header set-cookie, line 1, column 465, char 464: expected "…B_tTlxycJO85T.aw⟨3⟩", got "…B_tTlxycJO85T.aw⟨4⟩AhQ.fACJwoqeKFpB…"

header set-cookie:

```diff
- session=.eJyVkUFOwzAQRe-SNUGxm8RJDoBEEaxAlCJkTeNJY5HYkT1tVRB3xw0NLbBiY_l9_T-eGb9HsKFWertxNUZV1NkauuhiVN_-yrV3jST7iiaILOENAwYrzosEWJ4WTCnBsoyJcCY1Z6JJipyH3ICu91H1HOoqTZVDUEFV4NuVBacmAY0arDZUgatbvcVz6beF0NM575ymQ6DVnqzbVwo7_CEcC5yQ3D6wxzpcA25xHHFiSzDGPRJps_ZT_punBwkNGOphmBwnYbJsPLqqBwPrbxq9L8fNSBxs3UYVn3ijVVgwqrrMACBWLIU4FU0er5IZxDxr0lnaCJGWSajnbHf4I1C9NmOD3mtr5FhieTW_WwKPh1LeeElPXcZzMCxbrGfxIr8vDD6wx-t5Md_dnkU9gSNUEiiqmCjzRBRlWV5mXKRJ8TWA_E-Hh4CB_tTlxycJO85T.aw3[..]; HttpOnly; Path=/; SameSite=Lax
+ session=.eJyVkUFOwzAQRe-SNUGxm8RJDoBEEaxAlCJkTeNJY5HYkT1tVRB3xw0NLbBiY_l9_T-eGb9HsKFWertxNUZV1NkauuhiVN_-yrV3jST7iiaILOENAwYrzosEWJ4WTCnBsoyJcCY1Z6JJipyH3ICu91H1HOoqTZVDUEFV4NuVBacmAY0arDZUgatbvcVz6beF0NM575ymQ6DVnqzbVwo7_CEcC5yQ3D6wxzpcA25xHHFiSzDGPRJps_ZT_punBwkNGOphmBwnYbJsPLqqBwPrbxq9L8fNSBxs3UYVn3ijVVgwqrrMACBWLIU4FU0er5IZxDxr0lnaCJGWSajnbHf4I1C9NmOD3mtr5FhieTW_WwKPh1LeeElPXcZzMCxbrGfxIr8vDD6wx-t5Md_dnkU9gSNUEiiqmCjzRBRlWV5mXKRJ8TWA_E-Hh4CB_tTlxycJO85T.aw4AhQ.fACJwoqeKFpB0Ke_phS284oWLKk; HttpOnly; Path=/; SameSite=Lax
```

at body, line 23, column 97, char 1401: expected "…jMjE3ZjA4NjIi.aw⟨3⟩", got "…jMjE3ZjA4NjIi.aw⟨4⟩AhQ.LknNfBNVUn0t…"

body:

```diff
  ⋮
      <link href="/static/css/hookwise-console.css?v=5eb33b94e179" rel="stylesheet">
      <meta name="hookwise-logo-url" content="/static/img/logo.png?v=6bac096cb166">
      <meta name="hookwise-ticket-url-template" content="http://127.0.0.1:38923/v4_6_release/services/system_io/Service/fv_sr100_request.rails?service_recid={ticket_id}">
-     <meta name="csrf-token" content="IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw3[..]">
+     <meta name="csrf-token" content="IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw4AhQ.LknNfBNVUn0tX0oe5Ka7qx3aXVY">
      <meta name="hw-account" content="[..]">
      
      <meta name="hw-perms" content="audit:read dashboard:read endpoint:archive endpoint:read endpoint:test endpoint:write history:delete history:read history:retry secret:reveal secret:rotate settings:read settings:write tenantmap:read tenantmap:write user:manage user:read">
  ⋮
  </head>
  
  <body class="" hx-boost="true"
-     hx-headers='{"X-CSRFToken": "IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw3[..]"}'>
+     hx-headers='{"X-CSRFToken": "IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw4AhQ.LknNfBNVUn0tX0oe5Ka7qx3aXVY"}'>
      
      
  <svg xmlns="http://www.w3.org/2000/svg" class="hw-sprite" aria-hidden="true" focusable="false">
  ⋮
                  </a>
                  
                  <form action="/logout" method="POST" hx-boost="false" style="display: contents">
-                     <input type="hidden" name="csrf_token" value="IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw3[..]">
+                     <input type="hidden" name="csrf_token" value="IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw4AhQ.LknNfBNVUn0tX0oe5Ka7qx3aXVY">
                      <button type="submit" class="nav-link nav-logout">
                          
  <svg class="nav-icon" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true" focusable="false">
  ⋮
```

### 309-history-bad-month

Arguments: `GET '/history?date_to=2026-13-01'`

at header set-cookie, line 1, column 465, char 464: expected "…B_tTlxycJO85T.aw⟨3⟩", got "…B_tTlxycJO85T.aw⟨4⟩AhQ.fACJwoqeKFpB…"

header set-cookie:

```diff
- session=.eJyVkUFOwzAQRe-SNUGxm8RJDoBEEaxAlCJkTeNJY5HYkT1tVRB3xw0NLbBiY_l9_T-eGb9HsKFWertxNUZV1NkauuhiVN_-yrV3jST7iiaILOENAwYrzosEWJ4WTCnBsoyJcCY1Z6JJipyH3ICu91H1HOoqTZVDUEFV4NuVBacmAY0arDZUgatbvcVz6beF0NM575ymQ6DVnqzbVwo7_CEcC5yQ3D6wxzpcA25xHHFiSzDGPRJps_ZT_punBwkNGOphmBwnYbJsPLqqBwPrbxq9L8fNSBxs3UYVn3ijVVgwqrrMACBWLIU4FU0er5IZxDxr0lnaCJGWSajnbHf4I1C9NmOD3mtr5FhieTW_WwKPh1LeeElPXcZzMCxbrGfxIr8vDD6wx-t5Md_dnkU9gSNUEiiqmCjzRBRlWV5mXKRJ8TWA_E-Hh4CB_tTlxycJO85T.aw3[..]; HttpOnly; Path=/; SameSite=Lax
+ session=.eJyVkUFOwzAQRe-SNUGxm8RJDoBEEaxAlCJkTeNJY5HYkT1tVRB3xw0NLbBiY_l9_T-eGb9HsKFWertxNUZV1NkauuhiVN_-yrV3jST7iiaILOENAwYrzosEWJ4WTCnBsoyJcCY1Z6JJipyH3ICu91H1HOoqTZVDUEFV4NuVBacmAY0arDZUgatbvcVz6beF0NM575ymQ6DVnqzbVwo7_CEcC5yQ3D6wxzpcA25xHHFiSzDGPRJps_ZT_punBwkNGOphmBwnYbJsPLqqBwPrbxq9L8fNSBxs3UYVn3ijVVgwqrrMACBWLIU4FU0er5IZxDxr0lnaCJGWSajnbHf4I1C9NmOD3mtr5FhieTW_WwKPh1LeeElPXcZzMCxbrGfxIr8vDD6wx-t5Md_dnkU9gSNUEiiqmCjzRBRlWV5mXKRJ8TWA_E-Hh4CB_tTlxycJO85T.aw4AhQ.fACJwoqeKFpB0Ke_phS284oWLKk; HttpOnly; Path=/; SameSite=Lax
```

at body, line 23, column 97, char 1401: expected "…jMjE3ZjA4NjIi.aw⟨3⟩", got "…jMjE3ZjA4NjIi.aw⟨4⟩AhQ.LknNfBNVUn0t…"

body:

```diff
  ⋮
      <link href="/static/css/hookwise-console.css?v=5eb33b94e179" rel="stylesheet">
      <meta name="hookwise-logo-url" content="/static/img/logo.png?v=6bac096cb166">
      <meta name="hookwise-ticket-url-template" content="http://127.0.0.1:38923/v4_6_release/services/system_io/Service/fv_sr100_request.rails?service_recid={ticket_id}">
-     <meta name="csrf-token" content="IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw3[..]">
+     <meta name="csrf-token" content="IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw4AhQ.LknNfBNVUn0tX0oe5Ka7qx3aXVY">
      <meta name="hw-account" content="[..]">
      
      <meta name="hw-perms" content="audit:read dashboard:read endpoint:archive endpoint:read endpoint:test endpoint:write history:delete history:read history:retry secret:reveal secret:rotate settings:read settings:write tenantmap:read tenantmap:write user:manage user:read">
  ⋮
  </head>
  
  <body class="" hx-boost="true"
-     hx-headers='{"X-CSRFToken": "IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw3[..]"}'>
+     hx-headers='{"X-CSRFToken": "IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw4AhQ.LknNfBNVUn0tX0oe5Ka7qx3aXVY"}'>
      
      
  <svg xmlns="http://www.w3.org/2000/svg" class="hw-sprite" aria-hidden="true" focusable="false">
  ⋮
                  </a>
                  
                  <form action="/logout" method="POST" hx-boost="false" style="display: contents">
-                     <input type="hidden" name="csrf_token" value="IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw3[..]">
+                     <input type="hidden" name="csrf_token" value="IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw4AhQ.LknNfBNVUn0tX0oe5Ka7qx3aXVY">
                      <button type="submit" class="nav-link nav-logout">
                          
  <svg class="nav-icon" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true" focusable="false">
  ⋮
```

### 310-history-date-range

Arguments: `GET '/history?date_from=2020-01-01&date_to=2099-12-31T10:00Z&source_ip=198.51'`

at body, line 23, column 97, char 1401: expected "…jMjE3ZjA4NjIi.aw⟨3⟩", got "…jMjE3ZjA4NjIi.aw⟨4⟩AhQ.LknNfBNVUn0t…"

body:

```diff
  ⋮
      <link href="/static/css/hookwise-console.css?v=5eb33b94e179" rel="stylesheet">
      <meta name="hookwise-logo-url" content="/static/img/logo.png?v=6bac096cb166">
      <meta name="hookwise-ticket-url-template" content="http://127.0.0.1:38923/v4_6_release/services/system_io/Service/fv_sr100_request.rails?service_recid={ticket_id}">
-     <meta name="csrf-token" content="IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw3[..]">
+     <meta name="csrf-token" content="IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw4AhQ.LknNfBNVUn0tX0oe5Ka7qx3aXVY">
      <meta name="hw-account" content="[..]">
      
      <meta name="hw-perms" content="audit:read dashboard:read endpoint:archive endpoint:read endpoint:test endpoint:write history:delete history:read history:retry secret:reveal secret:rotate settings:read settings:write tenantmap:read tenantmap:write user:manage user:read">
  ⋮
  </head>
  
  <body class="" hx-boost="true"
-     hx-headers='{"X-CSRFToken": "IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw3[..]"}'>
+     hx-headers='{"X-CSRFToken": "IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw4AhQ.LknNfBNVUn0tX0oe5Ka7qx3aXVY"}'>
      
      
  <svg xmlns="http://www.w3.org/2000/svg" class="hw-sprite" aria-hidden="true" focusable="false">
  ⋮
                  </a>
                  
                  <form action="/logout" method="POST" hx-boost="false" style="display: contents">
-                     <input type="hidden" name="csrf_token" value="IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw3[..]">
+                     <input type="hidden" name="csrf_token" value="IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw4AhQ.LknNfBNVUn0tX0oe5Ka7qx3aXVY">
                      <button type="submit" class="nav-link nav-logout">
                          
  <svg class="nav-icon" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true" focusable="false">
  ⋮
```

### 311-history-bad-ticket

Arguments: `GET '/history?ticket=abc&status=failed'`

at header set-cookie, line 1, column 465, char 464: expected "…B_tTlxycJO85T.aw⟨3⟩", got "…B_tTlxycJO85T.aw⟨4⟩Ahg.m5Y7tyWZqqeP…"

header set-cookie:

```diff
- session=.eJyVkUFOwzAQRe-SNUGxm8RJDoBEEaxAlCJkTeNJY5HYkT1tVRB3xw0NLbBiY_l9_T-eGb9HsKFWertxNUZV1NkauuhiVN_-yrV3jST7iiaILOENAwYrzosEWJ4WTCnBsoyJcCY1Z6JJipyH3ICu91H1HOoqTZVDUEFV4NuVBacmAY0arDZUgatbvcVz6beF0NM575ymQ6DVnqzbVwo7_CEcC5yQ3D6wxzpcA25xHHFiSzDGPRJps_ZT_punBwkNGOphmBwnYbJsPLqqBwPrbxq9L8fNSBxs3UYVn3ijVVgwqrrMACBWLIU4FU0er5IZxDxr0lnaCJGWSajnbHf4I1C9NmOD3mtr5FhieTW_WwKPh1LeeElPXcZzMCxbrGfxIr8vDD6wx-t5Md_dnkU9gSNUEiiqmCjzRBRlWV5mXKRJ8TWA_E-Hh4CB_tTlxycJO85T.aw3[..]; HttpOnly; Path=/; SameSite=Lax
+ session=.eJyVkUFOwzAQRe-SNUGxm8RJDoBEEaxAlCJkTeNJY5HYkT1tVRB3xw0NLbBiY_l9_T-eGb9HsKFWertxNUZV1NkauuhiVN_-yrV3jST7iiaILOENAwYrzosEWJ4WTCnBsoyJcCY1Z6JJipyH3ICu91H1HOoqTZVDUEFV4NuVBacmAY0arDZUgatbvcVz6beF0NM575ymQ6DVnqzbVwo7_CEcC5yQ3D6wxzpcA25xHHFiSzDGPRJps_ZT_punBwkNGOphmBwnYbJsPLqqBwPrbxq9L8fNSBxs3UYVn3ijVVgwqrrMACBWLIU4FU0er5IZxDxr0lnaCJGWSajnbHf4I1C9NmOD3mtr5FhieTW_WwKPh1LeeElPXcZzMCxbrGfxIr8vDD6wx-t5Md_dnkU9gSNUEiiqmCjzRBRlWV5mXKRJ8TWA_E-Hh4CB_tTlxycJO85T.aw4Ahg.m5Y7tyWZqqePSn-WglHyR_OgVlw; HttpOnly; Path=/; SameSite=Lax
```

at body, line 23, column 97, char 1401: expected "…jMjE3ZjA4NjIi.aw⟨3⟩", got "…jMjE3ZjA4NjIi.aw⟨4⟩Ahg.DY8S_KhAz5kY…"

body:

```diff
  ⋮
      <link href="/static/css/hookwise-console.css?v=5eb33b94e179" rel="stylesheet">
      <meta name="hookwise-logo-url" content="/static/img/logo.png?v=6bac096cb166">
      <meta name="hookwise-ticket-url-template" content="http://127.0.0.1:38923/v4_6_release/services/system_io/Service/fv_sr100_request.rails?service_recid={ticket_id}">
-     <meta name="csrf-token" content="IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw3[..]">
+     <meta name="csrf-token" content="IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw4Ahg.DY8S_KhAz5kYAS2qy-lo4n9_qbA">
      <meta name="hw-account" content="[..]">
      
      <meta name="hw-perms" content="audit:read dashboard:read endpoint:archive endpoint:read endpoint:test endpoint:write history:delete history:read history:retry secret:reveal secret:rotate settings:read settings:write tenantmap:read tenantmap:write user:manage user:read">
  ⋮
  </head>
  
  <body class="" hx-boost="true"
-     hx-headers='{"X-CSRFToken": "IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw3[..]"}'>
+     hx-headers='{"X-CSRFToken": "IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw4Ahg.DY8S_KhAz5kYAS2qy-lo4n9_qbA"}'>
      
      
  <svg xmlns="http://www.w3.org/2000/svg" class="hw-sprite" aria-hidden="true" focusable="false">
  ⋮
                  </a>
                  
                  <form action="/logout" method="POST" hx-boost="false" style="display: contents">
-                     <input type="hidden" name="csrf_token" value="IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw3[..]">
+                     <input type="hidden" name="csrf_token" value="IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw4Ahg.DY8S_KhAz5kYAS2qy-lo4n9_qbA">
                      <button type="submit" class="nav-link nav-logout">
                          
  <svg class="nav-icon" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true" focusable="false">
  ⋮
```

### 312-history-ticket

Arguments: `GET '/history?ticket=2001'`

at body, line 23, column 97, char 1401: expected "…jMjE3ZjA4NjIi.aw⟨3⟩", got "…jMjE3ZjA4NjIi.aw⟨4⟩Ahg.DY8S_KhAz5kY…"

body:

```diff
  ⋮
      <link href="/static/css/hookwise-console.css?v=5eb33b94e179" rel="stylesheet">
      <meta name="hookwise-logo-url" content="/static/img/logo.png?v=6bac096cb166">
      <meta name="hookwise-ticket-url-template" content="http://127.0.0.1:38923/v4_6_release/services/system_io/Service/fv_sr100_request.rails?service_recid={ticket_id}">
-     <meta name="csrf-token" content="IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw3[..]">
+     <meta name="csrf-token" content="IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw4Ahg.DY8S_KhAz5kYAS2qy-lo4n9_qbA">
      <meta name="hw-account" content="[..]">
      
      <meta name="hw-perms" content="audit:read dashboard:read endpoint:archive endpoint:read endpoint:test endpoint:write history:delete history:read history:retry secret:reveal secret:rotate settings:read settings:write tenantmap:read tenantmap:write user:manage user:read">
  ⋮
  </head>
  
  <body class="" hx-boost="true"
-     hx-headers='{"X-CSRFToken": "IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw3[..]"}'>
+     hx-headers='{"X-CSRFToken": "IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw4Ahg.DY8S_KhAz5kYAS2qy-lo4n9_qbA"}'>
      
      
  <svg xmlns="http://www.w3.org/2000/svg" class="hw-sprite" aria-hidden="true" focusable="false">
  ⋮
                  </a>
                  
                  <form action="/logout" method="POST" hx-boost="false" style="display: contents">
-                     <input type="hidden" name="csrf_token" value="IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw3[..]">
+                     <input type="hidden" name="csrf_token" value="IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw4Ahg.DY8S_KhAz5kYAS2qy-lo4n9_qbA">
                      <button type="submit" class="nav-link nav-logout">
                          
  <svg class="nav-icon" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true" focusable="false">
  ⋮
```

### 313-history-page2

Arguments: `GET '/history?page=2&search=x%20y'`

at body, line 23, column 97, char 1401: expected "…jMjE3ZjA4NjIi.aw⟨3⟩", got "…jMjE3ZjA4NjIi.aw⟨4⟩Ahw.pqaoN06KbkmK…"

body:

```diff
  ⋮
      <link href="/static/css/hookwise-console.css?v=5eb33b94e179" rel="stylesheet">
      <meta name="hookwise-logo-url" content="/static/img/logo.png?v=6bac096cb166">
      <meta name="hookwise-ticket-url-template" content="http://127.0.0.1:38923/v4_6_release/services/system_io/Service/fv_sr100_request.rails?service_recid={ticket_id}">
-     <meta name="csrf-token" content="IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw3[..]">
+     <meta name="csrf-token" content="IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw4Ahw.pqaoN06KbkmKOGTIMlTl4zvVbww">
      <meta name="hw-account" content="[..]">
      
      <meta name="hw-perms" content="audit:read dashboard:read endpoint:archive endpoint:read endpoint:test endpoint:write history:delete history:read history:retry secret:reveal secret:rotate settings:read settings:write tenantmap:read tenantmap:write user:manage user:read">
  ⋮
  </head>
  
  <body class="" hx-boost="true"
-     hx-headers='{"X-CSRFToken": "IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw3[..]"}'>
+     hx-headers='{"X-CSRFToken": "IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw4Ahw.pqaoN06KbkmKOGTIMlTl4zvVbww"}'>
      
      
  <svg xmlns="http://www.w3.org/2000/svg" class="hw-sprite" aria-hidden="true" focusable="false">
  ⋮
                  </a>
                  
                  <form action="/logout" method="POST" hx-boost="false" style="display: contents">
-                     <input type="hidden" name="csrf_token" value="IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw3[..]">
+                     <input type="hidden" name="csrf_token" value="IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw4Ahw.pqaoN06KbkmKOGTIMlTl4zvVbww">
                      <button type="submit" class="nav-link nav-logout">
                          
  <svg class="nav-icon" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true" focusable="false">
  ⋮
```

### 314-history-page-junk

Arguments: `GET '/history?page=abc'`

at body, line 23, column 97, char 1401: expected "…jMjE3ZjA4NjIi.aw⟨3⟩", got "…jMjE3ZjA4NjIi.aw⟨4⟩Ahw.pqaoN06KbkmK…"

body:

```diff
  ⋮
      <link href="/static/css/hookwise-console.css?v=5eb33b94e179" rel="stylesheet">
      <meta name="hookwise-logo-url" content="/static/img/logo.png?v=6bac096cb166">
      <meta name="hookwise-ticket-url-template" content="http://127.0.0.1:38923/v4_6_release/services/system_io/Service/fv_sr100_request.rails?service_recid={ticket_id}">
-     <meta name="csrf-token" content="IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw3[..]">
+     <meta name="csrf-token" content="IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw4Ahw.pqaoN06KbkmKOGTIMlTl4zvVbww">
      <meta name="hw-account" content="[..]">
      
      <meta name="hw-perms" content="audit:read dashboard:read endpoint:archive endpoint:read endpoint:test endpoint:write history:delete history:read history:retry secret:reveal secret:rotate settings:read settings:write tenantmap:read tenantmap:write user:manage user:read">
  ⋮
  </head>
  
  <body class="" hx-boost="true"
-     hx-headers='{"X-CSRFToken": "IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw3[..]"}'>
+     hx-headers='{"X-CSRFToken": "IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw4Ahw.pqaoN06KbkmKOGTIMlTl4zvVbww"}'>
      
      
  <svg xmlns="http://www.w3.org/2000/svg" class="hw-sprite" aria-hidden="true" focusable="false">
  ⋮
                  </a>
                  
                  <form action="/logout" method="POST" hx-boost="false" style="display: contents">
-                     <input type="hidden" name="csrf_token" value="IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw3[..]">
+                     <input type="hidden" name="csrf_token" value="IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw4Ahw.pqaoN06KbkmKOGTIMlTl4zvVbww">
                      <button type="submit" class="nav-link nav-logout">
                          
  <svg class="nav-icon" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true" focusable="false">
  ⋮
```

### 315-history-page-zero

Arguments: `GET '/history?page=0&dlq_only=yes'`

at body, line 23, column 97, char 1401: expected "…jMjE3ZjA4NjIi.aw⟨3⟩", got "…jMjE3ZjA4NjIi.aw⟨4⟩Ahw.pqaoN06KbkmK…"

body:

```diff
  ⋮
      <link href="/static/css/hookwise-console.css?v=5eb33b94e179" rel="stylesheet">
      <meta name="hookwise-logo-url" content="/static/img/logo.png?v=6bac096cb166">
      <meta name="hookwise-ticket-url-template" content="http://127.0.0.1:38923/v4_6_release/services/system_io/Service/fv_sr100_request.rails?service_recid={ticket_id}">
-     <meta name="csrf-token" content="IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw3[..]">
+     <meta name="csrf-token" content="IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw4Ahw.pqaoN06KbkmKOGTIMlTl4zvVbww">
      <meta name="hw-account" content="[..]">
      
      <meta name="hw-perms" content="audit:read dashboard:read endpoint:archive endpoint:read endpoint:test endpoint:write history:delete history:read history:retry secret:reveal secret:rotate settings:read settings:write tenantmap:read tenantmap:write user:manage user:read">
  ⋮
  </head>
  
  <body class="" hx-boost="true"
-     hx-headers='{"X-CSRFToken": "IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw3[..]"}'>
+     hx-headers='{"X-CSRFToken": "IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw4Ahw.pqaoN06KbkmKOGTIMlTl4zvVbww"}'>
      
      
  <svg xmlns="http://www.w3.org/2000/svg" class="hw-sprite" aria-hidden="true" focusable="false">
  ⋮
                  </a>
                  
                  <form action="/logout" method="POST" hx-boost="false" style="display: contents">
-                     <input type="hidden" name="csrf_token" value="IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw3[..]">
+                     <input type="hidden" name="csrf_token" value="IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw4Ahw.pqaoN06KbkmKOGTIMlTl4zvVbww">
                      <button type="submit" class="nav-link nav-logout">
                          
  <svg class="nav-icon" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true" focusable="false">
  ⋮
```

### 316-history-bad-processing

Arguments: `GET '/history?min_processing=x'`

at header set-cookie, line 1, column 465, char 464: expected "…B_tTlxycJO85T.aw⟨3⟩", got "…B_tTlxycJO85T.aw⟨4⟩AiA.j5xFwDSREG2S…"

header set-cookie:

```diff
- session=.eJyVkUFOwzAQRe-SNUGxm8RJDoBEEaxAlCJkTeNJY5HYkT1tVRB3xw0NLbBiY_l9_T-eGb9HsKFWertxNUZV1NkauuhiVN_-yrV3jST7iiaILOENAwYrzosEWJ4WTCnBsoyJcCY1Z6JJipyH3ICu91H1HOoqTZVDUEFV4NuVBacmAY0arDZUgatbvcVz6beF0NM575ymQ6DVnqzbVwo7_CEcC5yQ3D6wxzpcA25xHHFiSzDGPRJps_ZT_punBwkNGOphmBwnYbJsPLqqBwPrbxq9L8fNSBxs3UYVn3ijVVgwqrrMACBWLIU4FU0er5IZxDxr0lnaCJGWSajnbHf4I1C9NmOD3mtr5FhieTW_WwKPh1LeeElPXcZzMCxbrGfxIr8vDD6wx-t5Md_dnkU9gSNUEiiqmCjzRBRlWV5mXKRJ8TWA_E-Hh4CB_tTlxycJO85T.aw3[..]; HttpOnly; Path=/; SameSite=Lax
+ session=.eJyVkUFOwzAQRe-SNUGxm8RJDoBEEaxAlCJkTeNJY5HYkT1tVRB3xw0NLbBiY_l9_T-eGb9HsKFWertxNUZV1NkauuhiVN_-yrV3jST7iiaILOENAwYrzosEWJ4WTCnBsoyJcCY1Z6JJipyH3ICu91H1HOoqTZVDUEFV4NuVBacmAY0arDZUgatbvcVz6beF0NM575ymQ6DVnqzbVwo7_CEcC5yQ3D6wxzpcA25xHHFiSzDGPRJps_ZT_punBwkNGOphmBwnYbJsPLqqBwPrbxq9L8fNSBxs3UYVn3ijVVgwqrrMACBWLIU4FU0er5IZxDxr0lnaCJGWSajnbHf4I1C9NmOD3mtr5FhieTW_WwKPh1LeeElPXcZzMCxbrGfxIr8vDD6wx-t5Md_dnkU9gSNUEiiqmCjzRBRlWV5mXKRJ8TWA_E-Hh4CB_tTlxycJO85T.aw4AiA.j5xFwDSREG2SMAp8m340p_1ijrA; HttpOnly; Path=/; SameSite=Lax
```

at body, line 23, column 97, char 1401: expected "…jMjE3ZjA4NjIi.aw⟨3⟩", got "…jMjE3ZjA4NjIi.aw⟨4⟩AiA.ET5jTdVwltV6…"

body:

```diff
  ⋮
      <link href="/static/css/hookwise-console.css?v=5eb33b94e179" rel="stylesheet">
      <meta name="hookwise-logo-url" content="/static/img/logo.png?v=6bac096cb166">
      <meta name="hookwise-ticket-url-template" content="http://127.0.0.1:38923/v4_6_release/services/system_io/Service/fv_sr100_request.rails?service_recid={ticket_id}">
-     <meta name="csrf-token" content="IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw3[..]">
+     <meta name="csrf-token" content="IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw4AiA.ET5jTdVwltV6RlRd53vcQV22cTI">
      <meta name="hw-account" content="[..]">
      
      <meta name="hw-perms" content="audit:read dashboard:read endpoint:archive endpoint:read endpoint:test endpoint:write history:delete history:read history:retry secret:reveal secret:rotate settings:read settings:write tenantmap:read tenantmap:write user:manage user:read">
  ⋮
  </head>
  
  <body class="" hx-boost="true"
-     hx-headers='{"X-CSRFToken": "IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw3[..]"}'>
+     hx-headers='{"X-CSRFToken": "IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw4AiA.ET5jTdVwltV6RlRd53vcQV22cTI"}'>
      
      
  <svg xmlns="http://www.w3.org/2000/svg" class="hw-sprite" aria-hidden="true" focusable="false">
  ⋮
                  </a>
                  
                  <form action="/logout" method="POST" hx-boost="false" style="display: contents">
-                     <input type="hidden" name="csrf_token" value="IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw3[..]">
+                     <input type="hidden" name="csrf_token" value="IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw4AiA.ET5jTdVwltV6RlRd53vcQV22cTI">
                      <button type="submit" class="nav-link nav-logout">
                          
  <svg class="nav-icon" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true" focusable="false">
  ⋮
```

### 317-history-http-status

Arguments: `GET '/history?http_status=502&min_processing=1&max_retry=3'`

at body, line 23, column 97, char 1401: expected "…jMjE3ZjA4NjIi.aw⟨3⟩", got "…jMjE3ZjA4NjIi.aw⟨4⟩AiA.ET5jTdVwltV6…"

body:

```diff
  ⋮
      <link href="/static/css/hookwise-console.css?v=5eb33b94e179" rel="stylesheet">
      <meta name="hookwise-logo-url" content="/static/img/logo.png?v=6bac096cb166">
      <meta name="hookwise-ticket-url-template" content="http://127.0.0.1:38923/v4_6_release/services/system_io/Service/fv_sr100_request.rails?service_recid={ticket_id}">
-     <meta name="csrf-token" content="IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw3[..]">
+     <meta name="csrf-token" content="IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw4AiA.ET5jTdVwltV6RlRd53vcQV22cTI">
      <meta name="hw-account" content="[..]">
      
      <meta name="hw-perms" content="audit:read dashboard:read endpoint:archive endpoint:read endpoint:test endpoint:write history:delete history:read history:retry secret:reveal secret:rotate settings:read settings:write tenantmap:read tenantmap:write user:manage user:read">
  ⋮
  </head>
  
  <body class="" hx-boost="true"
-     hx-headers='{"X-CSRFToken": "IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw3[..]"}'>
+     hx-headers='{"X-CSRFToken": "IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw4AiA.ET5jTdVwltV6RlRd53vcQV22cTI"}'>
      
      
  <svg xmlns="http://www.w3.org/2000/svg" class="hw-sprite" aria-hidden="true" focusable="false">
  ⋮
                  </a>
                  
                  <form action="/logout" method="POST" hx-boost="false" style="display: contents">
-                     <input type="hidden" name="csrf_token" value="IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw3[..]">
+                     <input type="hidden" name="csrf_token" value="IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw4AiA.ET5jTdVwltV6RlRd53vcQV22cTI">
                      <button type="submit" class="nav-link nav-logout">
                          
  <svg class="nav-icon" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true" focusable="false">
  ⋮
```

### 318-history-bad-http-status

Arguments: `GET '/history?http_status=99'`

at header set-cookie, line 1, column 465, char 464: expected "…B_tTlxycJO85T.aw⟨3⟩", got "…B_tTlxycJO85T.aw⟨4⟩AiQ.Fl982d8z1pNC…"

header set-cookie:

```diff
- session=.eJyVkUFOwzAQRe-SNUGxm8RJDoBEEaxAlCJkTeNJY5HYkT1tVRB3xw0NLbBiY_l9_T-eGb9HsKFWertxNUZV1NkauuhiVN_-yrV3jST7iiaILOENAwYrzosEWJ4WTCnBsoyJcCY1Z6JJipyH3ICu91H1HOoqTZVDUEFV4NuVBacmAY0arDZUgatbvcVz6beF0NM575ymQ6DVnqzbVwo7_CEcC5yQ3D6wxzpcA25xHHFiSzDGPRJps_ZT_punBwkNGOphmBwnYbJsPLqqBwPrbxq9L8fNSBxs3UYVn3ijVVgwqrrMACBWLIU4FU0er5IZxDxr0lnaCJGWSajnbHf4I1C9NmOD3mtr5FhieTW_WwKPh1LeeElPXcZzMCxbrGfxIr8vDD6wx-t5Md_dnkU9gSNUEiiqmCjzRBRlWV5mXKRJ8TWA_E-Hh4CB_tTlxycJO85T.aw3[..]; HttpOnly; Path=/; SameSite=Lax
+ session=.eJyVkUFOwzAQRe-SNUGxm8RJDoBEEaxAlCJkTeNJY5HYkT1tVRB3xw0NLbBiY_l9_T-eGb9HsKFWertxNUZV1NkauuhiVN_-yrV3jST7iiaILOENAwYrzosEWJ4WTCnBsoyJcCY1Z6JJipyH3ICu91H1HOoqTZVDUEFV4NuVBacmAY0arDZUgatbvcVz6beF0NM575ymQ6DVnqzbVwo7_CEcC5yQ3D6wxzpcA25xHHFiSzDGPRJps_ZT_punBwkNGOphmBwnYbJsPLqqBwPrbxq9L8fNSBxs3UYVn3ijVVgwqrrMACBWLIU4FU0er5IZxDxr0lnaCJGWSajnbHf4I1C9NmOD3mtr5FhieTW_WwKPh1LeeElPXcZzMCxbrGfxIr8vDD6wx-t5Md_dnkU9gSNUEiiqmCjzRBRlWV5mXKRJ8TWA_E-Hh4CB_tTlxycJO85T.aw4AiQ.Fl982d8z1pNCG9pP9vgVEBPOVa4; HttpOnly; Path=/; SameSite=Lax
```

at body, line 23, column 97, char 1401: expected "…jMjE3ZjA4NjIi.aw⟨3⟩", got "…jMjE3ZjA4NjIi.aw⟨4⟩AiQ.7KZ5C-k3cU-_…"

body:

```diff
  ⋮
      <link href="/static/css/hookwise-console.css?v=5eb33b94e179" rel="stylesheet">
      <meta name="hookwise-logo-url" content="/static/img/logo.png?v=6bac096cb166">
      <meta name="hookwise-ticket-url-template" content="http://127.0.0.1:38923/v4_6_release/services/system_io/Service/fv_sr100_request.rails?service_recid={ticket_id}">
-     <meta name="csrf-token" content="IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw3[..]">
+     <meta name="csrf-token" content="IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw4AiQ.7KZ5C-k3cU-_NeStkMDpAakylU0">
      <meta name="hw-account" content="[..]">
      
      <meta name="hw-perms" content="audit:read dashboard:read endpoint:archive endpoint:read endpoint:test endpoint:write history:delete history:read history:retry secret:reveal secret:rotate settings:read settings:write tenantmap:read tenantmap:write user:manage user:read">
  ⋮
  </head>
  
  <body class="" hx-boost="true"
-     hx-headers='{"X-CSRFToken": "IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw3[..]"}'>
+     hx-headers='{"X-CSRFToken": "IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw4AiQ.7KZ5C-k3cU-_NeStkMDpAakylU0"}'>
      
      
  <svg xmlns="http://www.w3.org/2000/svg" class="hw-sprite" aria-hidden="true" focusable="false">
  ⋮
                  </a>
                  
                  <form action="/logout" method="POST" hx-boost="false" style="display: contents">
-                     <input type="hidden" name="csrf_token" value="IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw3[..]">
+                     <input type="hidden" name="csrf_token" value="IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw4AiQ.7KZ5C-k3cU-_NeStkMDpAakylU0">
                      <button type="submit" class="nav-link nav-logout">
                          
  <svg class="nav-icon" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true" focusable="false">
  ⋮
```

### 320-history-bad-day

Arguments: `GET '/history?date_from=2026-02-30'`

at header set-cookie, line 1, column 465, char 464: expected "…B_tTlxycJO85T.aw⟨3⟩", got "…B_tTlxycJO85T.aw⟨4⟩Aig.nMxc_5OYInI7…"

header set-cookie:

```diff
- session=.eJyVkUFOwzAQRe-SNUGxm8RJDoBEEaxAlCJkTeNJY5HYkT1tVRB3xw0NLbBiY_l9_T-eGb9HsKFWertxNUZV1NkauuhiVN_-yrV3jST7iiaILOENAwYrzosEWJ4WTCnBsoyJcCY1Z6JJipyH3ICu91H1HOoqTZVDUEFV4NuVBacmAY0arDZUgatbvcVz6beF0NM575ymQ6DVnqzbVwo7_CEcC5yQ3D6wxzpcA25xHHFiSzDGPRJps_ZT_punBwkNGOphmBwnYbJsPLqqBwPrbxq9L8fNSBxs3UYVn3ijVVgwqrrMACBWLIU4FU0er5IZxDxr0lnaCJGWSajnbHf4I1C9NmOD3mtr5FhieTW_WwKPh1LeeElPXcZzMCxbrGfxIr8vDD6wx-t5Md_dnkU9gSNUEiiqmCjzRBRlWV5mXKRJ8TWA_E-Hh4CB_tTlxycJO85T.aw3[..]; HttpOnly; Path=/; SameSite=Lax
+ session=.eJyVkUFOwzAQRe-SNUGxm8RJDoBEEaxAlCJkTeNJY5HYkT1tVRB3xw0NLbBiY_l9_T-eGb9HsKFWertxNUZV1NkauuhiVN_-yrV3jST7iiaILOENAwYrzosEWJ4WTCnBsoyJcCY1Z6JJipyH3ICu91H1HOoqTZVDUEFV4NuVBacmAY0arDZUgatbvcVz6beF0NM575ymQ6DVnqzbVwo7_CEcC5yQ3D6wxzpcA25xHHFiSzDGPRJps_ZT_punBwkNGOphmBwnYbJsPLqqBwPrbxq9L8fNSBxs3UYVn3ijVVgwqrrMACBWLIU4FU0er5IZxDxr0lnaCJGWSajnbHf4I1C9NmOD3mtr5FhieTW_WwKPh1LeeElPXcZzMCxbrGfxIr8vDD6wx-t5Md_dnkU9gSNUEiiqmCjzRBRlWV5mXKRJ8TWA_E-Hh4CB_tTlxycJO85T.aw4Aig.nMxc_5OYInI77cqPsCJWwFCPnZo; HttpOnly; Path=/; SameSite=Lax
```

at body, line 23, column 97, char 1401: expected "…jMjE3ZjA4NjIi.aw⟨3⟩", got "…jMjE3ZjA4NjIi.aw⟨4⟩Aig.Ej7-xbu8rwnR…"

body:

```diff
  ⋮
      <link href="/static/css/hookwise-console.css?v=5eb33b94e179" rel="stylesheet">
      <meta name="hookwise-logo-url" content="/static/img/logo.png?v=6bac096cb166">
      <meta name="hookwise-ticket-url-template" content="http://127.0.0.1:38923/v4_6_release/services/system_io/Service/fv_sr100_request.rails?service_recid={ticket_id}">
-     <meta name="csrf-token" content="IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw3[..]">
+     <meta name="csrf-token" content="IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw4Aig.Ej7-xbu8rwnRgH0mbzNFwuLVJXk">
      <meta name="hw-account" content="[..]">
      
      <meta name="hw-perms" content="audit:read dashboard:read endpoint:archive endpoint:read endpoint:test endpoint:write history:delete history:read history:retry secret:reveal secret:rotate settings:read settings:write tenantmap:read tenantmap:write user:manage user:read">
  ⋮
  </head>
  
  <body class="" hx-boost="true"
-     hx-headers='{"X-CSRFToken": "IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw3[..]"}'>
+     hx-headers='{"X-CSRFToken": "IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw4Aig.Ej7-xbu8rwnRgH0mbzNFwuLVJXk"}'>
      
      
  <svg xmlns="http://www.w3.org/2000/svg" class="hw-sprite" aria-hidden="true" focusable="false">
  ⋮
                  </a>
                  
                  <form action="/logout" method="POST" hx-boost="false" style="display: contents">
-                     <input type="hidden" name="csrf_token" value="IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw3[..]">
+                     <input type="hidden" name="csrf_token" value="IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw4Aig.Ej7-xbu8rwnRgH0mbzNFwuLVJXk">
                      <button type="submit" class="nav-link nav-logout">
                          
  <svg class="nav-icon" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true" focusable="false">
  ⋮
```

### 321-history-bad-retry

Arguments: `GET '/history?min_retry=1.5'`

at header set-cookie, line 1, column 465, char 464: expected "…B_tTlxycJO85T.aw⟨3⟩", got "…B_tTlxycJO85T.aw⟨4⟩Aig.nMxc_5OYInI7…"

header set-cookie:

```diff
- session=.eJyVkUFOwzAQRe-SNUGxm8RJDoBEEaxAlCJkTeNJY5HYkT1tVRB3xw0NLbBiY_l9_T-eGb9HsKFWertxNUZV1NkauuhiVN_-yrV3jST7iiaILOENAwYrzosEWJ4WTCnBsoyJcCY1Z6JJipyH3ICu91H1HOoqTZVDUEFV4NuVBacmAY0arDZUgatbvcVz6beF0NM575ymQ6DVnqzbVwo7_CEcC5yQ3D6wxzpcA25xHHFiSzDGPRJps_ZT_punBwkNGOphmBwnYbJsPLqqBwPrbxq9L8fNSBxs3UYVn3ijVVgwqrrMACBWLIU4FU0er5IZxDxr0lnaCJGWSajnbHf4I1C9NmOD3mtr5FhieTW_WwKPh1LeeElPXcZzMCxbrGfxIr8vDD6wx-t5Md_dnkU9gSNUEiiqmCjzRBRlWV5mXKRJ8TWA_E-Hh4CB_tTlxycJO85T.aw3[..]; HttpOnly; Path=/; SameSite=Lax
+ session=.eJyVkUFOwzAQRe-SNUGxm8RJDoBEEaxAlCJkTeNJY5HYkT1tVRB3xw0NLbBiY_l9_T-eGb9HsKFWertxNUZV1NkauuhiVN_-yrV3jST7iiaILOENAwYrzosEWJ4WTCnBsoyJcCY1Z6JJipyH3ICu91H1HOoqTZVDUEFV4NuVBacmAY0arDZUgatbvcVz6beF0NM575ymQ6DVnqzbVwo7_CEcC5yQ3D6wxzpcA25xHHFiSzDGPRJps_ZT_punBwkNGOphmBwnYbJsPLqqBwPrbxq9L8fNSBxs3UYVn3ijVVgwqrrMACBWLIU4FU0er5IZxDxr0lnaCJGWSajnbHf4I1C9NmOD3mtr5FhieTW_WwKPh1LeeElPXcZzMCxbrGfxIr8vDD6wx-t5Md_dnkU9gSNUEiiqmCjzRBRlWV5mXKRJ8TWA_E-Hh4CB_tTlxycJO85T.aw4Aig.nMxc_5OYInI77cqPsCJWwFCPnZo; HttpOnly; Path=/; SameSite=Lax
```

at body, line 23, column 97, char 1401: expected "…jMjE3ZjA4NjIi.aw⟨3⟩", got "…jMjE3ZjA4NjIi.aw⟨4⟩Aig.Ej7-xbu8rwnR…"

body:

```diff
  ⋮
      <link href="/static/css/hookwise-console.css?v=5eb33b94e179" rel="stylesheet">
      <meta name="hookwise-logo-url" content="/static/img/logo.png?v=6bac096cb166">
      <meta name="hookwise-ticket-url-template" content="http://127.0.0.1:38923/v4_6_release/services/system_io/Service/fv_sr100_request.rails?service_recid={ticket_id}">
-     <meta name="csrf-token" content="IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw3[..]">
+     <meta name="csrf-token" content="IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw4Aig.Ej7-xbu8rwnRgH0mbzNFwuLVJXk">
      <meta name="hw-account" content="[..]">
      
      <meta name="hw-perms" content="audit:read dashboard:read endpoint:archive endpoint:read endpoint:test endpoint:write history:delete history:read history:retry secret:reveal secret:rotate settings:read settings:write tenantmap:read tenantmap:write user:manage user:read">
  ⋮
  </head>
  
  <body class="" hx-boost="true"
-     hx-headers='{"X-CSRFToken": "IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw3[..]"}'>
+     hx-headers='{"X-CSRFToken": "IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw4Aig.Ej7-xbu8rwnRgH0mbzNFwuLVJXk"}'>
      
      
  <svg xmlns="http://www.w3.org/2000/svg" class="hw-sprite" aria-hidden="true" focusable="false">
  ⋮
                  </a>
                  
                  <form action="/logout" method="POST" hx-boost="false" style="display: contents">
-                     <input type="hidden" name="csrf_token" value="IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw3[..]">
+                     <input type="hidden" name="csrf_token" value="IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw4Aig.Ej7-xbu8rwnRgH0mbzNFwuLVJXk">
                      <button type="submit" class="nav-link nav-logout">
                          
  <svg class="nav-icon" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true" focusable="false">
  ⋮
```

### 331-diagnostics-404

Arguments: `GET /api/history/nope/diagnostics`

at body, line 23, column 97, char 1402: expected "…jMjE3ZjA4NjIi.aw⟨3⟩", got "…jMjE3ZjA4NjIi.aw⟨4⟩Ajg.-9VEycE7Fzsh…"

body:

```diff
  ⋮
      <link href="/static/css/hookwise-console.css?v=5eb33b94e179" rel="stylesheet">
      <meta name="hookwise-logo-url" content="/static/img/logo.png?v=6bac096cb166">
      <meta name="hookwise-ticket-url-template" content="http://127.0.0.1:38923/v4_6_release/services/system_io/Service/fv_sr100_request.rails?service_recid={ticket_id}">
-     <meta name="csrf-token" content="IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw3[..]">
+     <meta name="csrf-token" content="IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw4Ajg.-9VEycE7FzshyfCMTKgeuGNaWY4">
      <meta name="hw-account" content="[..]">
      
      <meta name="hw-perms" content="audit:read dashboard:read endpoint:archive endpoint:read endpoint:test endpoint:write history:delete history:read history:retry secret:reveal secret:rotate settings:read settings:write tenantmap:read tenantmap:write user:manage user:read">
  ⋮
  </head>
  
  <body class="" hx-boost="true"
-     hx-headers='{"X-CSRFToken": "IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw3[..]"}'>
+     hx-headers='{"X-CSRFToken": "IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw4Ajg.-9VEycE7FzshyfCMTKgeuGNaWY4"}'>
      
      
  <svg xmlns="http://www.w3.org/2000/svg" class="hw-sprite" aria-hidden="true" focusable="false">
  ⋮
                  </a>
                  
                  <form action="/logout" method="POST" hx-boost="false" style="display: contents">
-                     <input type="hidden" name="csrf_token" value="IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw3[..]">
+                     <input type="hidden" name="csrf_token" value="IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw4Ajg.-9VEycE7FzshyfCMTKgeuGNaWY4">
                      <button type="submit" class="nav-link nav-logout">
                          
  <svg class="nav-icon" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true" focusable="false">
  ⋮
```

### 341-saved-list-body

Arguments: `POST /api/history/saved-searches`

at body, line 23, column 97, char 1402: expected "…jMjE3ZjA4NjIi.aw⟨3⟩", got "…jMjE3ZjA4NjIi.aw⟨4⟩Akg.Z75TAfJTSfWQ…"

body:

```diff
  ⋮
      <link href="/static/css/hookwise-console.css?v=5eb33b94e179" rel="stylesheet">
      <meta name="hookwise-logo-url" content="/static/img/logo.png?v=6bac096cb166">
      <meta name="hookwise-ticket-url-template" content="http://127.0.0.1:38923/v4_6_release/services/system_io/Service/fv_sr100_request.rails?service_recid={ticket_id}">
-     <meta name="csrf-token" content="IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw3[..]">
+     <meta name="csrf-token" content="IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw4Akg.Z75TAfJTSfWQ9pSIYXqF0zEZmZ8">
      <meta name="hw-account" content="[..]">
      
      <meta name="hw-perms" content="audit:read dashboard:read endpoint:archive endpoint:read endpoint:test endpoint:write history:delete history:read history:retry secret:reveal secret:rotate settings:read settings:write tenantmap:read tenantmap:write user:manage user:read">
  ⋮
  </head>
  
  <body class="" hx-boost="true"
-     hx-headers='{"X-CSRFToken": "IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw3[..]"}'>
+     hx-headers='{"X-CSRFToken": "IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw4Akg.Z75TAfJTSfWQ9pSIYXqF0zEZmZ8"}'>
      
      
  <svg xmlns="http://www.w3.org/2000/svg" class="hw-sprite" aria-hidden="true" focusable="false">
  ⋮
                  </a>
                  
                  <form action="/logout" method="POST" hx-boost="false" style="display: contents">
-                     <input type="hidden" name="csrf_token" value="IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw3[..]">
+                     <input type="hidden" name="csrf_token" value="IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw4Akg.Z75TAfJTSfWQ9pSIYXqF0zEZmZ8">
                      <button type="submit" class="nav-link nav-logout">
                          
  <svg class="nav-icon" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true" focusable="false">
  ⋮
```

### 345-saved-delete-foreign

Arguments: `DELETE /api/history/saved-searches/00000000-0000-4000-8000-000000000391`

at body, line 23, column 97, char 1402: expected "…jMjE3ZjA4NjIi.aw⟨3⟩", got "…jMjE3ZjA4NjIi.aw⟨4⟩AlA.aUj6cIV1WnJK…"

body:

```diff
  ⋮
      <link href="/static/css/hookwise-console.css?v=5eb33b94e179" rel="stylesheet">
      <meta name="hookwise-logo-url" content="/static/img/logo.png?v=6bac096cb166">
      <meta name="hookwise-ticket-url-template" content="http://127.0.0.1:38923/v4_6_release/services/system_io/Service/fv_sr100_request.rails?service_recid={ticket_id}">
-     <meta name="csrf-token" content="IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw3[..]">
+     <meta name="csrf-token" content="IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw4AlA.aUj6cIV1WnJKkTcaQIr_N_0SKsI">
      <meta name="hw-account" content="[..]">
      
      <meta name="hw-perms" content="audit:read dashboard:read endpoint:archive endpoint:read endpoint:test endpoint:write history:delete history:read history:retry secret:reveal secret:rotate settings:read settings:write tenantmap:read tenantmap:write user:manage user:read">
  ⋮
  </head>
  
  <body class="" hx-boost="true"
-     hx-headers='{"X-CSRFToken": "IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw3[..]"}'>
+     hx-headers='{"X-CSRFToken": "IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw4AlA.aUj6cIV1WnJKkTcaQIr_N_0SKsI"}'>
      
      
  <svg xmlns="http://www.w3.org/2000/svg" class="hw-sprite" aria-hidden="true" focusable="false">
  ⋮
                  </a>
                  
                  <form action="/logout" method="POST" hx-boost="false" style="display: contents">
-                     <input type="hidden" name="csrf_token" value="IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw3[..]">
+                     <input type="hidden" name="csrf_token" value="IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw4AlA.aUj6cIV1WnJKkTcaQIr_N_0SKsI">
                      <button type="submit" class="nav-link nav-logout">
                          
  <svg class="nav-icon" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true" focusable="false">
  ⋮
```

### 348-audit-admin

Arguments: `GET /audit`

at body, line 23, column 97, char 1403: expected "…jMjE3ZjA4NjIi.aw⟨3⟩", got "…jMjE3ZjA4NjIi.aw⟨4⟩Alg.8Wdc_cq454bH…"

body:

```diff
  ⋮
      <link href="/static/css/hookwise-console.css?v=5eb33b94e179" rel="stylesheet">
      <meta name="hookwise-logo-url" content="/static/img/logo.png?v=6bac096cb166">
      <meta name="hookwise-ticket-url-template" content="http://127.0.0.1:38923/v4_6_release/services/system_io/Service/fv_sr100_request.rails?service_recid={ticket_id}">
-     <meta name="csrf-token" content="IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw3[..]">
+     <meta name="csrf-token" content="IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw4Alg.8Wdc_cq454bHLzpWBWAVgzvRUrA">
      <meta name="hw-account" content="[..]">
      
      <meta name="hw-perms" content="audit:read dashboard:read endpoint:archive endpoint:read endpoint:test endpoint:write history:delete history:read history:retry secret:reveal secret:rotate settings:read settings:write tenantmap:read tenantmap:write user:manage user:read">
  ⋮
  </head>
  
  <body class="" hx-boost="true"
-     hx-headers='{"X-CSRFToken": "IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw3[..]"}'>
+     hx-headers='{"X-CSRFToken": "IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw4Alg.8Wdc_cq454bHLzpWBWAVgzvRUrA"}'>
      
      
  <svg xmlns="http://www.w3.org/2000/svg" class="hw-sprite" aria-hidden="true" focusable="false">
  ⋮
                  </a>
                  
                  <form action="/logout" method="POST" hx-boost="false" style="display: contents">
-                     <input type="hidden" name="csrf_token" value="IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw3[..]">
+                     <input type="hidden" name="csrf_token" value="IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw4Alg.8Wdc_cq454bHLzpWBWAVgzvRUrA">
                      <button type="submit" class="nav-link nav-logout">
                          
  <svg class="nav-icon" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true" focusable="false">
  ⋮
```

### 349-audit-viewer-denied

Arguments: `GET /audit`

at body, line 23, column 97, char 1403: expected "…lMTI0ZTk4ZDEi.aw⟨3⟩", got "…lMTI0ZTk4ZDEi.aw⟨4⟩Alw.8_I_fo838Ov7…"

body:

```diff
  ⋮
      <link href="/static/css/hookwise-console.css?v=5eb33b94e179" rel="stylesheet">
      <meta name="hookwise-logo-url" content="/static/img/logo.png?v=6bac096cb166">
      <meta name="hookwise-ticket-url-template" content="http://127.0.0.1:38923/v4_6_release/services/system_io/Service/fv_sr100_request.rails?service_recid={ticket_id}">
-     <meta name="csrf-token" content="IjRjMTVkNjU1ZmVmYjQ0NGJkODYwZjlmMjU2OGY1YjRlMTI0ZTk4ZDEi.aw3[..]">
+     <meta name="csrf-token" content="IjRjMTVkNjU1ZmVmYjQ0NGJkODYwZjlmMjU2OGY1YjRlMTI0ZTk4ZDEi.aw4Alw.8_I_fo838Ov7alCuGx4sGVJxljY">
      <meta name="hw-account" content="[..]">
      
      <meta name="hw-perms" content="dashboard:read endpoint:read history:read settings:read tenantmap:read">
  ⋮
  </head>
  
  <body class="" hx-boost="true"
-     hx-headers='{"X-CSRFToken": "IjRjMTVkNjU1ZmVmYjQ0NGJkODYwZjlmMjU2OGY1YjRlMTI0ZTk4ZDEi.aw3[..]"}'>
+     hx-headers='{"X-CSRFToken": "IjRjMTVkNjU1ZmVmYjQ0NGJkODYwZjlmMjU2OGY1YjRlMTI0ZTk4ZDEi.aw4Alw.8_I_fo838Ov7alCuGx4sGVJxljY"}'>
      
      
  <svg xmlns="http://www.w3.org/2000/svg" class="hw-sprite" aria-hidden="true" focusable="false">
  ⋮
                  </a>
                  
                  <form action="/logout" method="POST" hx-boost="false" style="display: contents">
-                     <input type="hidden" name="csrf_token" value="IjRjMTVkNjU1ZmVmYjQ0NGJkODYwZjlmMjU2OGY1YjRlMTI0ZTk4ZDEi.aw3[..]">
+                     <input type="hidden" name="csrf_token" value="IjRjMTVkNjU1ZmVmYjQ0NGJkODYwZjlmMjU2OGY1YjRlMTI0ZTk4ZDEi.aw4Alw.8_I_fo838Ov7alCuGx4sGVJxljY">
                      <button type="submit" class="nav-link nav-logout">
                          
  <svg class="nav-icon" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true" focusable="false">
  ⋮
```

### 350-audit-operator-page2

Arguments: `GET '/audit?page=2'`

at body, line 23, column 97, char 1403: expected "…2ZjNjZDkxZDYi.aw⟨3⟩", got "…2ZjNjZDkxZDYi.aw⟨4⟩Alw.xfsSuMpiIzWt…"

body:

```diff
  ⋮
      <link href="/static/css/hookwise-console.css?v=5eb33b94e179" rel="stylesheet">
      <meta name="hookwise-logo-url" content="/static/img/logo.png?v=6bac096cb166">
      <meta name="hookwise-ticket-url-template" content="http://127.0.0.1:38923/v4_6_release/services/system_io/Service/fv_sr100_request.rails?service_recid={ticket_id}">
-     <meta name="csrf-token" content="Ijg5OWQwYzlhYzNjNjBlZmI0MzkzZGY3ZjZhNDZiZmE2ZjNjZDkxZDYi.aw3[..]">
+     <meta name="csrf-token" content="Ijg5OWQwYzlhYzNjNjBlZmI0MzkzZGY3ZjZhNDZiZmE2ZjNjZDkxZDYi.aw4Alw.xfsSuMpiIzWtu_2pkuHnDxQ74ug">
      <meta name="hw-account" content="[..]">
      
      <meta name="hw-perms" content="audit:read dashboard:read endpoint:archive endpoint:read endpoint:test endpoint:write history:read history:retry secret:reveal secret:rotate settings:read tenantmap:read tenantmap:write">
  ⋮
  </head>
  
  <body class="" hx-boost="true"
-     hx-headers='{"X-CSRFToken": "Ijg5OWQwYzlhYzNjNjBlZmI0MzkzZGY3ZjZhNDZiZmE2ZjNjZDkxZDYi.aw3[..]"}'>
+     hx-headers='{"X-CSRFToken": "Ijg5OWQwYzlhYzNjNjBlZmI0MzkzZGY3ZjZhNDZiZmE2ZjNjZDkxZDYi.aw4Alw.xfsSuMpiIzWtu_2pkuHnDxQ74ug"}'>
      
      
  <svg xmlns="http://www.w3.org/2000/svg" class="hw-sprite" aria-hidden="true" focusable="false">
  ⋮
                  </a>
                  
                  <form action="/logout" method="POST" hx-boost="false" style="display: contents">
-                     <input type="hidden" name="csrf_token" value="Ijg5OWQwYzlhYzNjNjBlZmI0MzkzZGY3ZjZhNDZiZmE2ZjNjZDkxZDYi.aw3[..]">
+                     <input type="hidden" name="csrf_token" value="Ijg5OWQwYzlhYzNjNjBlZmI0MzkzZGY3ZjZhNDZiZmE2ZjNjZDkxZDYi.aw4Alw.xfsSuMpiIzWtu_2pkuHnDxQ74ug">
                      <button type="submit" class="nav-link nav-logout">
                          
  <svg class="nav-icon" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true" focusable="false">
  ⋮
```

### 352-audit-hx

Arguments: `GET '/audit?page=junk'`

at body, line 23, column 97, char 1403: expected "…jMjE3ZjA4NjIi.aw⟨3⟩", got "…jMjE3ZjA4NjIi.aw⟨4⟩AmA.hIKFQKmNA9c4…"

body:

```diff
  ⋮
      <link href="/static/css/hookwise-console.css?v=5eb33b94e179" rel="stylesheet">
      <meta name="hookwise-logo-url" content="/static/img/logo.png?v=6bac096cb166">
      <meta name="hookwise-ticket-url-template" content="http://127.0.0.1:38923/v4_6_release/services/system_io/Service/fv_sr100_request.rails?service_recid={ticket_id}">
-     <meta name="csrf-token" content="IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw3[..]">
+     <meta name="csrf-token" content="IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw4AmA.hIKFQKmNA9c4jBaVCKTHS9cPlPI">
      <meta name="hw-account" content="[..]">
      
      <meta name="hw-perms" content="audit:read dashboard:read endpoint:archive endpoint:read endpoint:test endpoint:write history:delete history:read history:retry secret:reveal secret:rotate settings:read settings:write tenantmap:read tenantmap:write user:manage user:read">
  ⋮
  </head>
  
  <body class="" hx-boost="true"
-     hx-headers='{"X-CSRFToken": "IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw3[..]"}'>
+     hx-headers='{"X-CSRFToken": "IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw4AmA.hIKFQKmNA9c4jBaVCKTHS9cPlPI"}'>
      
      
  <svg xmlns="http://www.w3.org/2000/svg" class="hw-sprite" aria-hidden="true" focusable="false">
  ⋮
                  </a>
                  
                  <form action="/logout" method="POST" hx-boost="false" style="display: contents">
-                     <input type="hidden" name="csrf_token" value="IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw3[..]">
+                     <input type="hidden" name="csrf_token" value="IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw4AmA.hIKFQKmNA9c4jBaVCKTHS9cPlPI">
                      <button type="submit" class="nav-link nav-logout">
                          
  <svg class="nav-icon" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true" focusable="false">
  ⋮
```

### 356-retry-404

Arguments: `POST /api/history/nope/retry`

at body, line 23, column 97, char 1402: expected "…2ZjNjZDkxZDYi.aw⟨3⟩", got "…2ZjNjZDkxZDYi.aw⟨4⟩Amg.kf2nQmD43EJH…"

body:

```diff
  ⋮
      <link href="/static/css/hookwise-console.css?v=5eb33b94e179" rel="stylesheet">
      <meta name="hookwise-logo-url" content="/static/img/logo.png?v=6bac096cb166">
      <meta name="hookwise-ticket-url-template" content="http://127.0.0.1:38923/v4_6_release/services/system_io/Service/fv_sr100_request.rails?service_recid={ticket_id}">
-     <meta name="csrf-token" content="Ijg5OWQwYzlhYzNjNjBlZmI0MzkzZGY3ZjZhNDZiZmE2ZjNjZDkxZDYi.aw3[..]">
+     <meta name="csrf-token" content="Ijg5OWQwYzlhYzNjNjBlZmI0MzkzZGY3ZjZhNDZiZmE2ZjNjZDkxZDYi.aw4Amg.kf2nQmD43EJHnIeql_2lXAYB7Ms">
      <meta name="hw-account" content="[..]">
      
      <meta name="hw-perms" content="audit:read dashboard:read endpoint:archive endpoint:read endpoint:test endpoint:write history:read history:retry secret:reveal secret:rotate settings:read tenantmap:read tenantmap:write">
  ⋮
  </head>
  
  <body class="" hx-boost="true"
-     hx-headers='{"X-CSRFToken": "Ijg5OWQwYzlhYzNjNjBlZmI0MzkzZGY3ZjZhNDZiZmE2ZjNjZDkxZDYi.aw3[..]"}'>
+     hx-headers='{"X-CSRFToken": "Ijg5OWQwYzlhYzNjNjBlZmI0MzkzZGY3ZjZhNDZiZmE2ZjNjZDkxZDYi.aw4Amg.kf2nQmD43EJHnIeql_2lXAYB7Ms"}'>
      
      
  <svg xmlns="http://www.w3.org/2000/svg" class="hw-sprite" aria-hidden="true" focusable="false">
  ⋮
                  </a>
                  
                  <form action="/logout" method="POST" hx-boost="false" style="display: contents">
-                     <input type="hidden" name="csrf_token" value="Ijg5OWQwYzlhYzNjNjBlZmI0MzkzZGY3ZjZhNDZiZmE2ZjNjZDkxZDYi.aw3[..]">
+                     <input type="hidden" name="csrf_token" value="Ijg5OWQwYzlhYzNjNjBlZmI0MzkzZGY3ZjZhNDZiZmE2ZjNjZDkxZDYi.aw4Amg.kf2nQmD43EJHnIeql_2lXAYB7Ms">
                      <button type="submit" class="nav-link nav-logout">
                          
  <svg class="nav-icon" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true" focusable="false">
  ⋮
```

### 366-edits-404

Arguments: `POST /api/history/nope/replay-edits`

at body, line 23, column 97, char 1402: expected "…jMjE3ZjA4NjIi.aw⟨3⟩", got "…jMjE3ZjA4NjIi.aw⟨4⟩Ang._3fal247KvXE…"

body:

```diff
  ⋮
      <link href="/static/css/hookwise-console.css?v=5eb33b94e179" rel="stylesheet">
      <meta name="hookwise-logo-url" content="/static/img/logo.png?v=6bac096cb166">
      <meta name="hookwise-ticket-url-template" content="http://127.0.0.1:38923/v4_6_release/services/system_io/Service/fv_sr100_request.rails?service_recid={ticket_id}">
-     <meta name="csrf-token" content="IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw3[..]">
+     <meta name="csrf-token" content="IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw4Ang._3fal247KvXE6xs-lYFEPXkJbX8">
      <meta name="hw-account" content="[..]">
      
      <meta name="hw-perms" content="audit:read dashboard:read endpoint:archive endpoint:read endpoint:test endpoint:write history:delete history:read history:retry secret:reveal secret:rotate settings:read settings:write tenantmap:read tenantmap:write user:manage user:read">
  ⋮
  </head>
  
  <body class="" hx-boost="true"
-     hx-headers='{"X-CSRFToken": "IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw3[..]"}'>
+     hx-headers='{"X-CSRFToken": "IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw4Ang._3fal247KvXE6xs-lYFEPXkJbX8"}'>
      
      
  <svg xmlns="http://www.w3.org/2000/svg" class="hw-sprite" aria-hidden="true" focusable="false">
  ⋮
                  </a>
                  
                  <form action="/logout" method="POST" hx-boost="false" style="display: contents">
-                     <input type="hidden" name="csrf_token" value="IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw3[..]">
+                     <input type="hidden" name="csrf_token" value="IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw4Ang._3fal247KvXE6xs-lYFEPXkJbX8">
                      <button type="submit" class="nav-link nav-logout">
                          
  <svg class="nav-icon" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true" focusable="false">
  ⋮
```

### 377-replay-404

Arguments: `POST /api/logs/nope/replay`

at body, line 23, column 97, char 1402: expected "…jMjE3ZjA4NjIi.aw⟨3⟩", got "…jMjE3ZjA4NjIi.aw⟨4⟩Aog.mZZGpoeuwlaP…"

body:

```diff
  ⋮
      <link href="/static/css/hookwise-console.css?v=5eb33b94e179" rel="stylesheet">
      <meta name="hookwise-logo-url" content="/static/img/logo.png?v=6bac096cb166">
      <meta name="hookwise-ticket-url-template" content="http://127.0.0.1:38923/v4_6_release/services/system_io/Service/fv_sr100_request.rails?service_recid={ticket_id}">
-     <meta name="csrf-token" content="IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw3[..]">
+     <meta name="csrf-token" content="IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw4Aog.mZZGpoeuwlaPOWDQxof3kfEKQmY">
      <meta name="hw-account" content="[..]">
      
      <meta name="hw-perms" content="audit:read dashboard:read endpoint:archive endpoint:read endpoint:test endpoint:write history:delete history:read history:retry secret:reveal secret:rotate settings:read settings:write tenantmap:read tenantmap:write user:manage user:read">
  ⋮
  </head>
  
  <body class="" hx-boost="true"
-     hx-headers='{"X-CSRFToken": "IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw3[..]"}'>
+     hx-headers='{"X-CSRFToken": "IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw4Aog.mZZGpoeuwlaPOWDQxof3kfEKQmY"}'>
      
      
  <svg xmlns="http://www.w3.org/2000/svg" class="hw-sprite" aria-hidden="true" focusable="false">
  ⋮
                  </a>
                  
                  <form action="/logout" method="POST" hx-boost="false" style="display: contents">
-                     <input type="hidden" name="csrf_token" value="IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw3[..]">
+                     <input type="hidden" name="csrf_token" value="IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw4Aog.mZZGpoeuwlaPOWDQxof3kfEKQmY">
                      <button type="submit" class="nav-link nav-logout">
                          
  <svg class="nav-icon" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true" focusable="false">
  ⋮
```

### 382-bulk-malformed

Arguments: `POST /history/bulk-delete`

at body, line 23, column 97, char 1402: expected "…jMjE3ZjA4NjIi.aw⟨3⟩", got "…jMjE3ZjA4NjIi.aw⟨4⟩ApA.c7oCHxxSL220…"

body:

```diff
  ⋮
      <link href="/static/css/hookwise-console.css?v=5eb33b94e179" rel="stylesheet">
      <meta name="hookwise-logo-url" content="/static/img/logo.png?v=6bac096cb166">
      <meta name="hookwise-ticket-url-template" content="http://127.0.0.1:38923/v4_6_release/services/system_io/Service/fv_sr100_request.rails?service_recid={ticket_id}">
-     <meta name="csrf-token" content="IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw3[..]">
+     <meta name="csrf-token" content="IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw4ApA.c7oCHxxSL220F4KM8hlH80XguiE">
      <meta name="hw-account" content="[..]">
      
      <meta name="hw-perms" content="audit:read dashboard:read endpoint:archive endpoint:read endpoint:test endpoint:write history:delete history:read history:retry secret:reveal secret:rotate settings:read settings:write tenantmap:read tenantmap:write user:manage user:read">
  ⋮
  </head>
  
  <body class="" hx-boost="true"
-     hx-headers='{"X-CSRFToken": "IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw3[..]"}'>
+     hx-headers='{"X-CSRFToken": "IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw4ApA.c7oCHxxSL220F4KM8hlH80XguiE"}'>
      
      
  <svg xmlns="http://www.w3.org/2000/svg" class="hw-sprite" aria-hidden="true" focusable="false">
  ⋮
                  </a>
                  
                  <form action="/logout" method="POST" hx-boost="false" style="display: contents">
-                     <input type="hidden" name="csrf_token" value="IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw3[..]">
+                     <input type="hidden" name="csrf_token" value="IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw4ApA.c7oCHxxSL220F4KM8hlH80XguiE">
                      <button type="submit" class="nav-link nav-logout">
                          
  <svg class="nav-icon" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true" focusable="false">
  ⋮
```

### 387-delete-404

Arguments: `POST /history/delete/nope`

at body, line 23, column 97, char 1402: expected "…jMjE3ZjA4NjIi.aw⟨3⟩", got "…jMjE3ZjA4NjIi.aw⟨4⟩Apg.mSPTQjbKmC1g…"

body:

```diff
  ⋮
      <link href="/static/css/hookwise-console.css?v=5eb33b94e179" rel="stylesheet">
      <meta name="hookwise-logo-url" content="/static/img/logo.png?v=6bac096cb166">
      <meta name="hookwise-ticket-url-template" content="http://127.0.0.1:38923/v4_6_release/services/system_io/Service/fv_sr100_request.rails?service_recid={ticket_id}">
-     <meta name="csrf-token" content="IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw3[..]">
+     <meta name="csrf-token" content="IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw4Apg.mSPTQjbKmC1gUGVFWSTbXG1pv48">
      <meta name="hw-account" content="[..]">
      
      <meta name="hw-perms" content="audit:read dashboard:read endpoint:archive endpoint:read endpoint:test endpoint:write history:delete history:read history:retry secret:reveal secret:rotate settings:read settings:write tenantmap:read tenantmap:write user:manage user:read">
  ⋮
  </head>
  
  <body class="" hx-boost="true"
-     hx-headers='{"X-CSRFToken": "IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw3[..]"}'>
+     hx-headers='{"X-CSRFToken": "IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw4Apg.mSPTQjbKmC1gUGVFWSTbXG1pv48"}'>
      
      
  <svg xmlns="http://www.w3.org/2000/svg" class="hw-sprite" aria-hidden="true" focusable="false">
  ⋮
                  </a>
                  
                  <form action="/logout" method="POST" hx-boost="false" style="display: contents">
-                     <input type="hidden" name="csrf_token" value="IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw3[..]">
+                     <input type="hidden" name="csrf_token" value="IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw4Apg.mSPTQjbKmC1gUGVFWSTbXG1pv48">
                      <button type="submit" class="nav-link nav-logout">
                          
  <svg class="nav-icon" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true" focusable="false">
  ⋮
```

### 391-delete-all-no-csrf

Arguments: `POST /history/delete-all`

at body, line 23, column 97, char 1402: expected "…jMjE3ZjA4NjIi.aw⟨3⟩", got "…jMjE3ZjA4NjIi.aw⟨4⟩AqA.aT1m29_-_6zC…"

body:

```diff
  ⋮
      <link href="/static/css/hookwise-console.css?v=5eb33b94e179" rel="stylesheet">
      <meta name="hookwise-logo-url" content="/static/img/logo.png?v=6bac096cb166">
      <meta name="hookwise-ticket-url-template" content="http://127.0.0.1:38923/v4_6_release/services/system_io/Service/fv_sr100_request.rails?service_recid={ticket_id}">
-     <meta name="csrf-token" content="IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw3[..]">
+     <meta name="csrf-token" content="IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw4AqA.aT1m29_-_6zCFWKhZjtAteXtR7s">
      <meta name="hw-account" content="[..]">
      
      <meta name="hw-perms" content="audit:read dashboard:read endpoint:archive endpoint:read endpoint:test endpoint:write history:delete history:read history:retry secret:reveal secret:rotate settings:read settings:write tenantmap:read tenantmap:write user:manage user:read">
  ⋮
  </head>
  
  <body class="" hx-boost="true"
-     hx-headers='{"X-CSRFToken": "IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw3[..]"}'>
+     hx-headers='{"X-CSRFToken": "IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw4AqA.aT1m29_-_6zCFWKhZjtAteXtR7s"}'>
      
      
  <svg xmlns="http://www.w3.org/2000/svg" class="hw-sprite" aria-hidden="true" focusable="false">
  ⋮
                  </a>
                  
                  <form action="/logout" method="POST" hx-boost="false" style="display: contents">
-                     <input type="hidden" name="csrf_token" value="IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw3[..]">
+                     <input type="hidden" name="csrf_token" value="IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw4AqA.aT1m29_-_6zCFWKhZjtAteXtR7s">
                      <button type="submit" class="nav-link nav-logout">
                          
  <svg class="nav-icon" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true" focusable="false">
  ⋮
```

### 399-history-empty

Arguments: `GET /history`

at body, line 23, column 97, char 1401: expected "…jMjE3ZjA4NjIi.aw⟨3⟩", got "…jMjE3ZjA4NjIi.aw⟨4⟩AqA.aT1m29_-_6zC…"

body:

```diff
  ⋮
      <link href="/static/css/hookwise-console.css?v=5eb33b94e179" rel="stylesheet">
      <meta name="hookwise-logo-url" content="/static/img/logo.png?v=6bac096cb166">
      <meta name="hookwise-ticket-url-template" content="http://127.0.0.1:38923/v4_6_release/services/system_io/Service/fv_sr100_request.rails?service_recid={ticket_id}">
-     <meta name="csrf-token" content="IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw3[..]">
+     <meta name="csrf-token" content="IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw4AqA.aT1m29_-_6zCFWKhZjtAteXtR7s">
      <meta name="hw-account" content="[..]">
      
      <meta name="hw-perms" content="audit:read dashboard:read endpoint:archive endpoint:read endpoint:test endpoint:write history:delete history:read history:retry secret:reveal secret:rotate settings:read settings:write tenantmap:read tenantmap:write user:manage user:read">
  ⋮
  </head>
  
  <body class="" hx-boost="true"
-     hx-headers='{"X-CSRFToken": "IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw3[..]"}'>
+     hx-headers='{"X-CSRFToken": "IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw4AqA.aT1m29_-_6zCFWKhZjtAteXtR7s"}'>
      
      
  <svg xmlns="http://www.w3.org/2000/svg" class="hw-sprite" aria-hidden="true" focusable="false">
  ⋮
                  </a>
                  
                  <form action="/logout" method="POST" hx-boost="false" style="display: contents">
-                     <input type="hidden" name="csrf_token" value="IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw3[..]">
+                     <input type="hidden" name="csrf_token" value="IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw4AqA.aT1m29_-_6zCFWKhZjtAteXtR7s">
                      <button type="submit" class="nav-link nav-logout">
                          
  <svg class="nav-icon" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true" focusable="false">
  ⋮
```

### 408-identity-admin

Arguments: `GET /settings/identity`

at body, line 23, column 97, char 1402: expected "…jMjE3ZjA4NjIi.aw⟨3⟩", got "…jMjE3ZjA4NjIi.aw⟨4⟩ArA.7PLl4A4Jgvo0…"

body:

```diff
  ⋮
      <link href="/static/css/hookwise-console.css?v=5eb33b94e179" rel="stylesheet">
      <meta name="hookwise-logo-url" content="/static/img/logo.png?v=6bac096cb166">
      <meta name="hookwise-ticket-url-template" content="http://127.0.0.1:38923/v4_6_release/services/system_io/Service/fv_sr100_request.rails?service_recid={ticket_id}">
-     <meta name="csrf-token" content="IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw3[..]">
+     <meta name="csrf-token" content="IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw4ArA.7PLl4A4Jgvo07G4GhYjuuPUnl60">
      <meta name="hw-account" content="[..]">
      
      <meta name="hw-perms" content="audit:read dashboard:read endpoint:archive endpoint:read endpoint:test endpoint:write history:delete history:read history:retry secret:reveal secret:rotate settings:read settings:write tenantmap:read tenantmap:write user:manage user:read">
  ⋮
  </head>
  
  <body class="" hx-boost="true"
-     hx-headers='{"X-CSRFToken": "IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw3[..]"}'>
+     hx-headers='{"X-CSRFToken": "IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw4ArA.7PLl4A4Jgvo07G4GhYjuuPUnl60"}'>
      
      
  <svg xmlns="http://www.w3.org/2000/svg" class="hw-sprite" aria-hidden="true" focusable="false">
  ⋮
                  </a>
                  
                  <form action="/logout" method="POST" hx-boost="false" style="display: contents">
-                     <input type="hidden" name="csrf_token" value="IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw3[..]">
+                     <input type="hidden" name="csrf_token" value="IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw4ArA.7PLl4A4Jgvo07G4GhYjuuPUnl60">
                      <button type="submit" class="nav-link nav-logout">
                          
  <svg class="nav-icon" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true" focusable="false">
  ⋮
```

### 409-identity-viewer

Arguments: `GET /settings/identity`

at body, line 23, column 97, char 1402: expected "…lMTI0ZTk4ZDEi.aw⟨3⟩", got "…lMTI0ZTk4ZDEi.aw⟨4⟩ArQ.6lwX6Zt-p83O…"

body:

```diff
  ⋮
      <link href="/static/css/hookwise-console.css?v=5eb33b94e179" rel="stylesheet">
      <meta name="hookwise-logo-url" content="/static/img/logo.png?v=6bac096cb166">
      <meta name="hookwise-ticket-url-template" content="http://127.0.0.1:38923/v4_6_release/services/system_io/Service/fv_sr100_request.rails?service_recid={ticket_id}">
-     <meta name="csrf-token" content="IjRjMTVkNjU1ZmVmYjQ0NGJkODYwZjlmMjU2OGY1YjRlMTI0ZTk4ZDEi.aw3[..]">
+     <meta name="csrf-token" content="IjRjMTVkNjU1ZmVmYjQ0NGJkODYwZjlmMjU2OGY1YjRlMTI0ZTk4ZDEi.aw4ArQ.6lwX6Zt-p83O5q9B_Nt5blm607g">
      <meta name="hw-account" content="[..]">
      
      <meta name="hw-perms" content="dashboard:read endpoint:read history:read settings:read tenantmap:read">
  ⋮
  </head>
  
  <body class="" hx-boost="true"
-     hx-headers='{"X-CSRFToken": "IjRjMTVkNjU1ZmVmYjQ0NGJkODYwZjlmMjU2OGY1YjRlMTI0ZTk4ZDEi.aw3[..]"}'>
+     hx-headers='{"X-CSRFToken": "IjRjMTVkNjU1ZmVmYjQ0NGJkODYwZjlmMjU2OGY1YjRlMTI0ZTk4ZDEi.aw4ArQ.6lwX6Zt-p83O5q9B_Nt5blm607g"}'>
      
      
  <svg xmlns="http://www.w3.org/2000/svg" class="hw-sprite" aria-hidden="true" focusable="false">
  ⋮
                  </a>
                  
                  <form action="/logout" method="POST" hx-boost="false" style="display: contents">
-                     <input type="hidden" name="csrf_token" value="IjRjMTVkNjU1ZmVmYjQ0NGJkODYwZjlmMjU2OGY1YjRlMTI0ZTk4ZDEi.aw3[..]">
+                     <input type="hidden" name="csrf_token" value="IjRjMTVkNjU1ZmVmYjQ0NGJkODYwZjlmMjU2OGY1YjRlMTI0ZTk4ZDEi.aw4ArQ.6lwX6Zt-p83O5q9B_Nt5blm607g">
                      <button type="submit" class="nav-link nav-logout">
                          
  <svg class="nav-icon" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true" focusable="false">
  ⋮
```

### 421-create-no-json

Arguments: `POST /api/users`

at header set-cookie, line 1, column 465, char 464: expected "…a-lOXH58KJc5U.aw⟨3⟩", got "…a-lOXH58KJc5U.aw⟨4⟩Asg.ADIU6SWkAnng…"

header set-cookie:

```diff
- session=.eJyVkU1OwzAQhe-SNUGx8-MkB0CiCFYgShGKpvGksUjsyJ60Koi744aGFlixsfw9vTeeGb8HMFJbOTPaGoMy6EwNXXAxqW9_5drZpiLzitqLLOINAwZrzvMIWJbkTErB0pQJf0Y1Z6KJ8oz73IC2d0H57OtKRaVFkF6V4Nq1AStnAbUcjNJUgq1btcVz6beF0NE576yiQ6BVjozdlxI7_CEcC5yQ7N6zw9pfPW5xGnFmQzDFHRIpvXFz_pvnBwk1aOphmB0nYbaMDm3Zg4bNN03el-NmKhxM3QZlPPOopF8wyrpIASCULIEwEU0WrqMYQp42SZw0QiRF5OtZ0x3-CGSv9NSgc8roaiqxulrcrYCHQ1HduIqeupRnoFm63MThMrvPNT6wx-tFvtjdnkUdgSWUFVBQMlFkkciLorhMuUii_GuA6j8dHgIa-lOXH58KJc5U.aw3[..]; HttpOnly; Path=/; SameSite=Lax
+ session=.eJyVkU1OwzAQhe-SNUGx8-MkB0CiCFYgShGKpvGksUjsyJ60Koi744aGFlixsfw9vTeeGb8HMFJbOTPaGoMy6EwNXXAxqW9_5drZpiLzitqLLOINAwZrzvMIWJbkTErB0pQJf0Y1Z6KJ8oz73IC2d0H57OtKRaVFkF6V4Nq1AStnAbUcjNJUgq1btcVz6beF0NE576yiQ6BVjozdlxI7_CEcC5yQ7N6zw9pfPW5xGnFmQzDFHRIpvXFz_pvnBwk1aOphmB0nYbaMDm3Zg4bNN03el-NmKhxM3QZlPPOopF8wyrpIASCULIEwEU0WrqMYQp42SZw0QiRF5OtZ0x3-CGSv9NSgc8roaiqxulrcrYCHQ1HduIqeupRnoFm63MThMrvPNT6wx-tFvtjdnkUdgSWUFVBQMlFkkciLorhMuUii_GuA6j8dHgIa-lOXH58KJc5U.aw4Asg.ADIU6SWkAnnggVizbsmImbx-2jE; HttpOnly; Path=/; SameSite=Lax
```

### 422-create-username-not-string

Arguments: `POST /api/users`

at header set-cookie, line 1, column 465, char 464: expected "…a-lOXH58KJc5U.aw⟨3⟩", got "…a-lOXH58KJc5U.aw⟨4⟩Asw.SHpi_g6rE4DM…"

header set-cookie:

```diff
- session=.eJyVkU1OwzAQhe-SNUGx8-MkB0CiCFYgShGKpvGksUjsyJ60Koi744aGFlixsfw9vTeeGb8HMFJbOTPaGoMy6EwNXXAxqW9_5drZpiLzitqLLOINAwZrzvMIWJbkTErB0pQJf0Y1Z6KJ8oz73IC2d0H57OtKRaVFkF6V4Nq1AStnAbUcjNJUgq1btcVz6beF0NE576yiQ6BVjozdlxI7_CEcC5yQ7N6zw9pfPW5xGnFmQzDFHRIpvXFz_pvnBwk1aOphmB0nYbaMDm3Zg4bNN03el-NmKhxM3QZlPPOopF8wyrpIASCULIEwEU0WrqMYQp42SZw0QiRF5OtZ0x3-CGSv9NSgc8roaiqxulrcrYCHQ1HduIqeupRnoFm63MThMrvPNT6wx-tFvtjdnkUdgSWUFVBQMlFkkciLorhMuUii_GuA6j8dHgIa-lOXH58KJc5U.aw3[..]; HttpOnly; Path=/; SameSite=Lax
+ session=.eJyVkU1OwzAQhe-SNUGx8-MkB0CiCFYgShGKpvGksUjsyJ60Koi744aGFlixsfw9vTeeGb8HMFJbOTPaGoMy6EwNXXAxqW9_5drZpiLzitqLLOINAwZrzvMIWJbkTErB0pQJf0Y1Z6KJ8oz73IC2d0H57OtKRaVFkF6V4Nq1AStnAbUcjNJUgq1btcVz6beF0NE576yiQ6BVjozdlxI7_CEcC5yQ7N6zw9pfPW5xGnFmQzDFHRIpvXFz_pvnBwk1aOphmB0nYbaMDm3Zg4bNN03el-NmKhxM3QZlPPOopF8wyrpIASCULIEwEU0WrqMYQp42SZw0QiRF5OtZ0x3-CGSv9NSgc8roaiqxulrcrYCHQ1HduIqeupRnoFm63MThMrvPNT6wx-tFvtjdnkUdgSWUFVBQMlFkkciLorhMuUii_GuA6j8dHgIa-lOXH58KJc5U.aw4Asw.SHpi_g6rE4DMUm4qnDa8MLatK4Y; HttpOnly; Path=/; SameSite=Lax
```

at body, line 23, column 97, char 1402: expected "…jMjE3ZjA4NjIi.aw⟨3⟩", got "…jMjE3ZjA4NjIi.aw⟨4⟩Asw.K_Fwa_jVk7B4…"

body:

```diff
  ⋮
      <link href="/static/css/hookwise-console.css?v=5eb33b94e179" rel="stylesheet">
      <meta name="hookwise-logo-url" content="/static/img/logo.png?v=6bac096cb166">
      <meta name="hookwise-ticket-url-template" content="http://127.0.0.1:38923/v4_6_release/services/system_io/Service/fv_sr100_request.rails?service_recid={ticket_id}">
-     <meta name="csrf-token" content="IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw3[..]">
+     <meta name="csrf-token" content="IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw4Asw.K_Fwa_jVk7B4fdmxM-f1XAOX3Dw">
      <meta name="hw-account" content="[..]">
      
      <meta name="hw-perms" content="audit:read dashboard:read endpoint:archive endpoint:read endpoint:test endpoint:write history:delete history:read history:retry secret:reveal secret:rotate settings:read settings:write tenantmap:read tenantmap:write user:manage user:read">
  ⋮
  </head>
  
  <body class="" hx-boost="true"
-     hx-headers='{"X-CSRFToken": "IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw3[..]"}'>
+     hx-headers='{"X-CSRFToken": "IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw4Asw.K_Fwa_jVk7B4fdmxM-f1XAOX3Dw"}'>
      
      
  <svg xmlns="http://www.w3.org/2000/svg" class="hw-sprite" aria-hidden="true" focusable="false">
  ⋮
                  </a>
                  
                  <form action="/logout" method="POST" hx-boost="false" style="display: contents">
-                     <input type="hidden" name="csrf_token" value="IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw3[..]">
+                     <input type="hidden" name="csrf_token" value="IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw4Asw.K_Fwa_jVk7B4fdmxM-f1XAOX3Dw">
                      <button type="submit" class="nav-link nav-logout">
                          
  <svg class="nav-icon" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true" focusable="false">
  ⋮
```

### 423-create-legacy-role

Arguments: `POST /api/users`

at header set-cookie, line 1, column 465, char 464: expected "…a-lOXH58KJc5U.aw⟨3⟩", got "…a-lOXH58KJc5U.aw⟨4⟩AtA.1A78rrRv_bwr…"

header set-cookie:

```diff
- session=.eJyVkU1OwzAQhe-SNUGx8-MkB0CiCFYgShGKpvGksUjsyJ60Koi744aGFlixsfw9vTeeGb8HMFJbOTPaGoMy6EwNXXAxqW9_5drZpiLzitqLLOINAwZrzvMIWJbkTErB0pQJf0Y1Z6KJ8oz73IC2d0H57OtKRaVFkF6V4Nq1AStnAbUcjNJUgq1btcVz6beF0NE576yiQ6BVjozdlxI7_CEcC5yQ7N6zw9pfPW5xGnFmQzDFHRIpvXFz_pvnBwk1aOphmB0nYbaMDm3Zg4bNN03el-NmKhxM3QZlPPOopF8wyrpIASCULIEwEU0WrqMYQp42SZw0QiRF5OtZ0x3-CGSv9NSgc8roaiqxulrcrYCHQ1HduIqeupRnoFm63MThMrvPNT6wx-tFvtjdnkUdgSWUFVBQMlFkkciLorhMuUii_GuA6j8dHgIa-lOXH58KJc5U.aw3[..]; HttpOnly; Path=/; SameSite=Lax
+ session=.eJyVkU1OwzAQhe-SNUGx8-MkB0CiCFYgShGKpvGksUjsyJ60Koi744aGFlixsfw9vTeeGb8HMFJbOTPaGoMy6EwNXXAxqW9_5drZpiLzitqLLOINAwZrzvMIWJbkTErB0pQJf0Y1Z6KJ8oz73IC2d0H57OtKRaVFkF6V4Nq1AStnAbUcjNJUgq1btcVz6beF0NE576yiQ6BVjozdlxI7_CEcC5yQ7N6zw9pfPW5xGnFmQzDFHRIpvXFz_pvnBwk1aOphmB0nYbaMDm3Zg4bNN03el-NmKhxM3QZlPPOopF8wyrpIASCULIEwEU0WrqMYQp42SZw0QiRF5OtZ0x3-CGSv9NSgc8roaiqxulrcrYCHQ1HduIqeupRnoFm63MThMrvPNT6wx-tFvtjdnkUdgSWUFVBQMlFkkciLorhMuUii_GuA6j8dHgIa-lOXH58KJc5U.aw4AtA.1A78rrRv_bwrZgi24yZHTRtwgCQ; HttpOnly; Path=/; SameSite=Lax
```

### 424-create-explicit-role

Arguments: `POST /api/users`

at header set-cookie, line 1, column 465, char 464: expected "…D_anLj08LD85V.aw⟨3⟩", got "…D_anLj08LD85V.aw⟨4⟩AtA.-HZ-5RWmrU84…"

header set-cookie:

```diff
- session=.eJyVkUFOwzAQRe-SNUGxm8RJDoBEEaxAlCJkTeNJY5HYkT1tVRB3xw0NLbBiY_l9_T-eGb9HsKFWertxNUZV1NkauuhiVN_-yrV3jST7iiaILOENAwYrzosEWJ4WTCnBsoyJcCY1Z6JJipyH3ICu91H1HOoqTZVDUEFV4NuVBacmAY0arDZUgatbvcVz6beF0NM575ymQ6DVnqzbVwo7_CEcC5yQ3D6wxzpcA25xHHFiSzDGPRJps_ZT_punBwkNGOphmBwnYbJsPLqqBwPrbxq9L8fNSBxs3UZVOvFGq7BgVHWZAUCsWApxKpo8XiUziHnWpLO0ESItk1DP2e7wR6B6bcYGvdfWyLHE8mp-twQeD6W88ZKeuoznYFi2WM_iRX5fGHxgj9fzYr67PYt6AkeoJFBUMVHmiSjKsrzMuEiT4msA-Z8ODwED_anLj08LD85V.aw3[..]; HttpOnly; Path=/; SameSite=Lax
+ session=.eJyVkUFOwzAQRe-SNUGxm8RJDoBEEaxAlCJkTeNJY5HYkT1tVRB3xw0NLbBiY_l9_T-eGb9HsKFWertxNUZV1NkauuhiVN_-yrV3jST7iiaILOENAwYrzosEWJ4WTCnBsoyJcCY1Z6JJipyH3ICu91H1HOoqTZVDUEFV4NuVBacmAY0arDZUgatbvcVz6beF0NM575ymQ6DVnqzbVwo7_CEcC5yQ3D6wxzpcA25xHHFiSzDGPRJps_ZT_punBwkNGOphmBwnYbJsPLqqBwPrbxq9L8fNSBxs3UZVOvFGq7BgVHWZAUCsWApxKpo8XiUziHnWpLO0ESItk1DP2e7wR6B6bcYGvdfWyLHE8mp-twQeD6W88ZKeuoznYFi2WM_iRX5fGHxgj9fzYr67PYt6AkeoJFBUMVHmiSjKsrzMuEiT4msA-Z8ODwED_anLj08LD85V.aw4AtA.-HZ-5RWmrU84RnZKoAphLZambqc; HttpOnly; Path=/; SameSite=Lax
```

### 427-create-list-body

Arguments: `POST /api/users`

at header set-cookie, line 1, column 465, char 464: expected "…D_anLj08L-c5W.aw⟨3⟩", got "…D_anLj08L-c5W.aw⟨4⟩Atg.w8diXyWRbJMW…"

header set-cookie:

```diff
- session=.eJyVkUFOwzAQRe-SNUGxm8RJDoBEEaxAlCJkTeNJY5HYkT1tVRB3xw0NLbBiY_l9_T-eGb9HsKFWertxNUZV1NkauuhiVN_-yrV3jST7iiaILOENAwYrzosEWJ4WTCnBsoyJcCY1Z6JJipyH3ICu91H1HOoqTZVDUEFV4NuVBacmAY0arDZUgatbvcVz6beF0NM575ymQ6DVnqzbVwo7_CEcC5yQ3D6wxzpcA25xHHFiSzDGPRJps_ZT_punBwkNGOphmBwnYbJsPLqqBwPrbxq9L8fNSBxs3UZVNvFGq7BgVHWZAUCsWApxKpo8XiUziHnWpLO0ESItk1DP2e7wR6B6bcYGvdfWyLHE8mp-twQeD6W88ZKeuoznYFi2WM_iRX5fGHxgj9fzYr67PYt6AkeoJFBUMVHmiSjKsrzMuEiT4msA-Z8ODwED_anLj08L-c5W.aw3[..]; HttpOnly; Path=/; SameSite=Lax
+ session=.eJyVkUFOwzAQRe-SNUGxm8RJDoBEEaxAlCJkTeNJY5HYkT1tVRB3xw0NLbBiY_l9_T-eGb9HsKFWertxNUZV1NkauuhiVN_-yrV3jST7iiaILOENAwYrzosEWJ4WTCnBsoyJcCY1Z6JJipyH3ICu91H1HOoqTZVDUEFV4NuVBacmAY0arDZUgatbvcVz6beF0NM575ymQ6DVnqzbVwo7_CEcC5yQ3D6wxzpcA25xHHFiSzDGPRJps_ZT_punBwkNGOphmBwnYbJsPLqqBwPrbxq9L8fNSBxs3UZVNvFGq7BgVHWZAUCsWApxKpo8XiUziHnWpLO0ESItk1DP2e7wR6B6bcYGvdfWyLHE8mp-twQeD6W88ZKeuoznYFi2WM_iRX5fGHxgj9fzYr67PYt6AkeoJFBUMVHmiSjKsrzMuEiT4msA-Z8ODwED_anLj08L-c5W.aw4Atg.w8diXyWRbJMW9Vbb18u1L7bsNX4; HttpOnly; Path=/; SameSite=Lax
```

at body, line 23, column 97, char 1402: expected "…jMjE3ZjA4NjIi.aw⟨3⟩", got "…jMjE3ZjA4NjIi.aw⟨4⟩Atg.ft5FpXtdJco1…"

body:

```diff
  ⋮
      <link href="/static/css/hookwise-console.css?v=5eb33b94e179" rel="stylesheet">
      <meta name="hookwise-logo-url" content="/static/img/logo.png?v=6bac096cb166">
      <meta name="hookwise-ticket-url-template" content="http://127.0.0.1:38923/v4_6_release/services/system_io/Service/fv_sr100_request.rails?service_recid={ticket_id}">
-     <meta name="csrf-token" content="IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw3[..]">
+     <meta name="csrf-token" content="IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw4Atg.ft5FpXtdJco1Yh3Aq2s5UzIZFuk">
      <meta name="hw-account" content="[..]">
      
      <meta name="hw-perms" content="audit:read dashboard:read endpoint:archive endpoint:read endpoint:test endpoint:write history:delete history:read history:retry secret:reveal secret:rotate settings:read settings:write tenantmap:read tenantmap:write user:manage user:read">
  ⋮
  </head>
  
  <body class="" hx-boost="true"
-     hx-headers='{"X-CSRFToken": "IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw3[..]"}'>
+     hx-headers='{"X-CSRFToken": "IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw4Atg.ft5FpXtdJco1Yh3Aq2s5UzIZFuk"}'>
      
      
  <svg xmlns="http://www.w3.org/2000/svg" class="hw-sprite" aria-hidden="true" focusable="false">
  ⋮
                  </a>
                  
                  <form action="/logout" method="POST" hx-boost="false" style="display: contents">
-                     <input type="hidden" name="csrf_token" value="IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw3[..]">
+                     <input type="hidden" name="csrf_token" value="IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw4Atg.ft5FpXtdJco1Yh3Aq2s5UzIZFuk">
                      <button type="submit" class="nav-link nav-logout">
                          
  <svg class="nav-icon" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true" focusable="false">
  ⋮
```

### 428-create-empty-list-body

Arguments: `POST /api/users`

at header set-cookie, line 1, column 465, char 464: expected "…D_anLj08L-c5W.aw⟨3⟩", got "…D_anLj08L-c5W.aw⟨4⟩Atg.w8diXyWRbJMW…"

header set-cookie:

```diff
- session=.eJyVkUFOwzAQRe-SNUGxm8RJDoBEEaxAlCJkTeNJY5HYkT1tVRB3xw0NLbBiY_l9_T-eGb9HsKFWertxNUZV1NkauuhiVN_-yrV3jST7iiaILOENAwYrzosEWJ4WTCnBsoyJcCY1Z6JJipyH3ICu91H1HOoqTZVDUEFV4NuVBacmAY0arDZUgatbvcVz6beF0NM575ymQ6DVnqzbVwo7_CEcC5yQ3D6wxzpcA25xHHFiSzDGPRJps_ZT_punBwkNGOphmBwnYbJsPLqqBwPrbxq9L8fNSBxs3UZVNvFGq7BgVHWZAUCsWApxKpo8XiUziHnWpLO0ESItk1DP2e7wR6B6bcYGvdfWyLHE8mp-twQeD6W88ZKeuoznYFi2WM_iRX5fGHxgj9fzYr67PYt6AkeoJFBUMVHmiSjKsrzMuEiT4msA-Z8ODwED_anLj08L-c5W.aw3[..]; HttpOnly; Path=/; SameSite=Lax
+ session=.eJyVkUFOwzAQRe-SNUGxm8RJDoBEEaxAlCJkTeNJY5HYkT1tVRB3xw0NLbBiY_l9_T-eGb9HsKFWertxNUZV1NkauuhiVN_-yrV3jST7iiaILOENAwYrzosEWJ4WTCnBsoyJcCY1Z6JJipyH3ICu91H1HOoqTZVDUEFV4NuVBacmAY0arDZUgatbvcVz6beF0NM575ymQ6DVnqzbVwo7_CEcC5yQ3D6wxzpcA25xHHFiSzDGPRJps_ZT_punBwkNGOphmBwnYbJsPLqqBwPrbxq9L8fNSBxs3UZVNvFGq7BgVHWZAUCsWApxKpo8XiUziHnWpLO0ESItk1DP2e7wR6B6bcYGvdfWyLHE8mp-twQeD6W88ZKeuoznYFi2WM_iRX5fGHxgj9fzYr67PYt6AkeoJFBUMVHmiSjKsrzMuEiT4msA-Z8ODwED_anLj08L-c5W.aw4Atg.w8diXyWRbJMW9Vbb18u1L7bsNX4; HttpOnly; Path=/; SameSite=Lax
```

### 430-update-missing

Arguments: `PATCH /api/users/40000000-0000-4000-8000-000000000999`

at header set-cookie, line 1, column 465, char 464: expected "…D_anLj08L-c5W.aw⟨3⟩", got "…D_anLj08L-c5W.aw⟨4⟩Atw.cbDp2xU6YPDO…"

header set-cookie:

```diff
- session=.eJyVkUFOwzAQRe-SNUGxm8RJDoBEEaxAlCJkTeNJY5HYkT1tVRB3xw0NLbBiY_l9_T-eGb9HsKFWertxNUZV1NkauuhiVN_-yrV3jST7iiaILOENAwYrzosEWJ4WTCnBsoyJcCY1Z6JJipyH3ICu91H1HOoqTZVDUEFV4NuVBacmAY0arDZUgatbvcVz6beF0NM575ymQ6DVnqzbVwo7_CEcC5yQ3D6wxzpcA25xHHFiSzDGPRJps_ZT_punBwkNGOphmBwnYbJsPLqqBwPrbxq9L8fNSBxs3UZVNvFGq7BgVHWZAUCsWApxKpo8XiUziHnWpLO0ESItk1DP2e7wR6B6bcYGvdfWyLHE8mp-twQeD6W88ZKeuoznYFi2WM_iRX5fGHxgj9fzYr67PYt6AkeoJFBUMVHmiSjKsrzMuEiT4msA-Z8ODwED_anLj08L-c5W.aw3[..]; HttpOnly; Path=/; SameSite=Lax
+ session=.eJyVkUFOwzAQRe-SNUGxm8RJDoBEEaxAlCJkTeNJY5HYkT1tVRB3xw0NLbBiY_l9_T-eGb9HsKFWertxNUZV1NkauuhiVN_-yrV3jST7iiaILOENAwYrzosEWJ4WTCnBsoyJcCY1Z6JJipyH3ICu91H1HOoqTZVDUEFV4NuVBacmAY0arDZUgatbvcVz6beF0NM575ymQ6DVnqzbVwo7_CEcC5yQ3D6wxzpcA25xHHFiSzDGPRJps_ZT_punBwkNGOphmBwnYbJsPLqqBwPrbxq9L8fNSBxs3UZVNvFGq7BgVHWZAUCsWApxKpo8XiUziHnWpLO0ESItk1DP2e7wR6B6bcYGvdfWyLHE8mp-twQeD6W88ZKeuoznYFi2WM_iRX5fGHxgj9fzYr67PYt6AkeoJFBUMVHmiSjKsrzMuEiT4msA-Z8ODwED_anLj08L-c5W.aw4Atw.cbDp2xU6YPDOIv1PkjOaDnRJIwo; HttpOnly; Path=/; SameSite=Lax
```

at body, line 23, column 97, char 1402: expected "…jMjE3ZjA4NjIi.aw⟨3⟩", got "…jMjE3ZjA4NjIi.aw⟨4⟩Atw.dDq8aRV_89Yf…"

body:

```diff
  ⋮
      <link href="/static/css/hookwise-console.css?v=5eb33b94e179" rel="stylesheet">
      <meta name="hookwise-logo-url" content="/static/img/logo.png?v=6bac096cb166">
      <meta name="hookwise-ticket-url-template" content="http://127.0.0.1:38923/v4_6_release/services/system_io/Service/fv_sr100_request.rails?service_recid={ticket_id}">
-     <meta name="csrf-token" content="IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw3[..]">
+     <meta name="csrf-token" content="IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw4Atw.dDq8aRV_89YfKhoM-AdFfcmh3ZA">
      <meta name="hw-account" content="[..]">
      
      <meta name="hw-perms" content="audit:read dashboard:read endpoint:archive endpoint:read endpoint:test endpoint:write history:delete history:read history:retry secret:reveal secret:rotate settings:read settings:write tenantmap:read tenantmap:write user:manage user:read">
  ⋮
  </head>
  
  <body class="" hx-boost="true"
-     hx-headers='{"X-CSRFToken": "IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw3[..]"}'>
+     hx-headers='{"X-CSRFToken": "IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw4Atw.dDq8aRV_89YfKhoM-AdFfcmh3ZA"}'>
      
      
  <svg xmlns="http://www.w3.org/2000/svg" class="hw-sprite" aria-hidden="true" focusable="false">
  ⋮
                  </a>
                  
                  <form action="/logout" method="POST" hx-boost="false" style="display: contents">
-                     <input type="hidden" name="csrf_token" value="IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw3[..]">
+                     <input type="hidden" name="csrf_token" value="IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw4Atw.dDq8aRV_89YfKhoM-AdFfcmh3ZA">
                      <button type="submit" class="nav-link nav-logout">
                          
  <svg class="nav-icon" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true" focusable="false">
  ⋮
```

### 431-update-empty-username

Arguments: `PATCH /api/users/40000000-0000-4000-8000-000000000001`

at header set-cookie, line 1, column 465, char 464: expected "…D_anLj08L-c5W.aw⟨3⟩", got "…D_anLj08L-c5W.aw⟨4⟩Atw.cbDp2xU6YPDO…"

header set-cookie:

```diff
- session=.eJyVkUFOwzAQRe-SNUGxm8RJDoBEEaxAlCJkTeNJY5HYkT1tVRB3xw0NLbBiY_l9_T-eGb9HsKFWertxNUZV1NkauuhiVN_-yrV3jST7iiaILOENAwYrzosEWJ4WTCnBsoyJcCY1Z6JJipyH3ICu91H1HOoqTZVDUEFV4NuVBacmAY0arDZUgatbvcVz6beF0NM575ymQ6DVnqzbVwo7_CEcC5yQ3D6wxzpcA25xHHFiSzDGPRJps_ZT_punBwkNGOphmBwnYbJsPLqqBwPrbxq9L8fNSBxs3UZVNvFGq7BgVHWZAUCsWApxKpo8XiUziHnWpLO0ESItk1DP2e7wR6B6bcYGvdfWyLHE8mp-twQeD6W88ZKeuoznYFi2WM_iRX5fGHxgj9fzYr67PYt6AkeoJFBUMVHmiSjKsrzMuEiT4msA-Z8ODwED_anLj08L-c5W.aw3[..]; HttpOnly; Path=/; SameSite=Lax
+ session=.eJyVkUFOwzAQRe-SNUGxm8RJDoBEEaxAlCJkTeNJY5HYkT1tVRB3xw0NLbBiY_l9_T-eGb9HsKFWertxNUZV1NkauuhiVN_-yrV3jST7iiaILOENAwYrzosEWJ4WTCnBsoyJcCY1Z6JJipyH3ICu91H1HOoqTZVDUEFV4NuVBacmAY0arDZUgatbvcVz6beF0NM575ymQ6DVnqzbVwo7_CEcC5yQ3D6wxzpcA25xHHFiSzDGPRJps_ZT_punBwkNGOphmBwnYbJsPLqqBwPrbxq9L8fNSBxs3UZVNvFGq7BgVHWZAUCsWApxKpo8XiUziHnWpLO0ESItk1DP2e7wR6B6bcYGvdfWyLHE8mp-twQeD6W88ZKeuoznYFi2WM_iRX5fGHxgj9fzYr67PYt6AkeoJFBUMVHmiSjKsrzMuEiT4msA-Z8ODwED_anLj08L-c5W.aw4Atw.cbDp2xU6YPDOIv1PkjOaDnRJIwo; HttpOnly; Path=/; SameSite=Lax
```

### 432-update-duplicate

Arguments: `PATCH /api/users/40000000-0000-4000-8000-000000000001`

at header set-cookie, line 1, column 465, char 464: expected "…D_anLj08L-c5W.aw⟨3⟩", got "…D_anLj08L-c5W.aw⟨4⟩Atw.cbDp2xU6YPDO…"

header set-cookie:

```diff
- session=.eJyVkUFOwzAQRe-SNUGxm8RJDoBEEaxAlCJkTeNJY5HYkT1tVRB3xw0NLbBiY_l9_T-eGb9HsKFWertxNUZV1NkauuhiVN_-yrV3jST7iiaILOENAwYrzosEWJ4WTCnBsoyJcCY1Z6JJipyH3ICu91H1HOoqTZVDUEFV4NuVBacmAY0arDZUgatbvcVz6beF0NM575ymQ6DVnqzbVwo7_CEcC5yQ3D6wxzpcA25xHHFiSzDGPRJps_ZT_punBwkNGOphmBwnYbJsPLqqBwPrbxq9L8fNSBxs3UZVNvFGq7BgVHWZAUCsWApxKpo8XiUziHnWpLO0ESItk1DP2e7wR6B6bcYGvdfWyLHE8mp-twQeD6W88ZKeuoznYFi2WM_iRX5fGHxgj9fzYr67PYt6AkeoJFBUMVHmiSjKsrzMuEiT4msA-Z8ODwED_anLj08L-c5W.aw3[..]; HttpOnly; Path=/; SameSite=Lax
+ session=.eJyVkUFOwzAQRe-SNUGxm8RJDoBEEaxAlCJkTeNJY5HYkT1tVRB3xw0NLbBiY_l9_T-eGb9HsKFWertxNUZV1NkauuhiVN_-yrV3jST7iiaILOENAwYrzosEWJ4WTCnBsoyJcCY1Z6JJipyH3ICu91H1HOoqTZVDUEFV4NuVBacmAY0arDZUgatbvcVz6beF0NM575ymQ6DVnqzbVwo7_CEcC5yQ3D6wxzpcA25xHHFiSzDGPRJps_ZT_punBwkNGOphmBwnYbJsPLqqBwPrbxq9L8fNSBxs3UZVNvFGq7BgVHWZAUCsWApxKpo8XiUziHnWpLO0ESItk1DP2e7wR6B6bcYGvdfWyLHE8mp-twQeD6W88ZKeuoznYFi2WM_iRX5fGHxgj9fzYr67PYt6AkeoJFBUMVHmiSjKsrzMuEiT4msA-Z8ODwED_anLj08L-c5W.aw4Atw.cbDp2xU6YPDOIv1PkjOaDnRJIwo; HttpOnly; Path=/; SameSite=Lax
```

### 433-update-upn-bound

Arguments: `PATCH /api/users/40000000-0000-4000-8000-000000000002`

at header set-cookie, line 1, column 465, char 464: expected "…D_anLj08L-c5W.aw⟨3⟩", got "…D_anLj08L-c5W.aw⟨4⟩AuA.ghbKvt1IKT6A…"

header set-cookie:

```diff
- session=.eJyVkUFOwzAQRe-SNUGxm8RJDoBEEaxAlCJkTeNJY5HYkT1tVRB3xw0NLbBiY_l9_T-eGb9HsKFWertxNUZV1NkauuhiVN_-yrV3jST7iiaILOENAwYrzosEWJ4WTCnBsoyJcCY1Z6JJipyH3ICu91H1HOoqTZVDUEFV4NuVBacmAY0arDZUgatbvcVz6beF0NM575ymQ6DVnqzbVwo7_CEcC5yQ3D6wxzpcA25xHHFiSzDGPRJps_ZT_punBwkNGOphmBwnYbJsPLqqBwPrbxq9L8fNSBxs3UZVNvFGq7BgVHWZAUCsWApxKpo8XiUziHnWpLO0ESItk1DP2e7wR6B6bcYGvdfWyLHE8mp-twQeD6W88ZKeuoznYFi2WM_iRX5fGHxgj9fzYr67PYt6AkeoJFBUMVHmiSjKsrzMuEiT4msA-Z8ODwED_anLj08L-c5W.aw3[..]; HttpOnly; Path=/; SameSite=Lax
+ session=.eJyVkUFOwzAQRe-SNUGxm8RJDoBEEaxAlCJkTeNJY5HYkT1tVRB3xw0NLbBiY_l9_T-eGb9HsKFWertxNUZV1NkauuhiVN_-yrV3jST7iiaILOENAwYrzosEWJ4WTCnBsoyJcCY1Z6JJipyH3ICu91H1HOoqTZVDUEFV4NuVBacmAY0arDZUgatbvcVz6beF0NM575ymQ6DVnqzbVwo7_CEcC5yQ3D6wxzpcA25xHHFiSzDGPRJps_ZT_punBwkNGOphmBwnYbJsPLqqBwPrbxq9L8fNSBxs3UZVNvFGq7BgVHWZAUCsWApxKpo8XiUziHnWpLO0ESItk1DP2e7wR6B6bcYGvdfWyLHE8mp-twQeD6W88ZKeuoznYFi2WM_iRX5fGHxgj9fzYr67PYt6AkeoJFBUMVHmiSjKsrzMuEiT4msA-Z8ODwED_anLj08L-c5W.aw4AuA.ghbKvt1IKT6AknfFlv0rR2qvzDk; HttpOnly; Path=/; SameSite=Lax
```

### 434-update-rename

Arguments: `PATCH /api/users/40000000-0000-4000-8000-000000000001`

at header set-cookie, line 1, column 465, char 464: expected "…D_anLj08L-c5W.aw⟨3⟩", got "…D_anLj08L-c5W.aw⟨4⟩AuA.ghbKvt1IKT6A…"

header set-cookie:

```diff
- session=.eJyVkUFOwzAQRe-SNUGxm8RJDoBEEaxAlCJkTeNJY5HYkT1tVRB3xw0NLbBiY_l9_T-eGb9HsKFWertxNUZV1NkauuhiVN_-yrV3jST7iiaILOENAwYrzosEWJ4WTCnBsoyJcCY1Z6JJipyH3ICu91H1HOoqTZVDUEFV4NuVBacmAY0arDZUgatbvcVz6beF0NM575ymQ6DVnqzbVwo7_CEcC5yQ3D6wxzpcA25xHHFiSzDGPRJps_ZT_punBwkNGOphmBwnYbJsPLqqBwPrbxq9L8fNSBxs3UZVNvFGq7BgVHWZAUCsWApxKpo8XiUziHnWpLO0ESItk1DP2e7wR6B6bcYGvdfWyLHE8mp-twQeD6W88ZKeuoznYFi2WM_iRX5fGHxgj9fzYr67PYt6AkeoJFBUMVHmiSjKsrzMuEiT4msA-Z8ODwED_anLj08L-c5W.aw3[..]; HttpOnly; Path=/; SameSite=Lax
+ session=.eJyVkUFOwzAQRe-SNUGxm8RJDoBEEaxAlCJkTeNJY5HYkT1tVRB3xw0NLbBiY_l9_T-eGb9HsKFWertxNUZV1NkauuhiVN_-yrV3jST7iiaILOENAwYrzosEWJ4WTCnBsoyJcCY1Z6JJipyH3ICu91H1HOoqTZVDUEFV4NuVBacmAY0arDZUgatbvcVz6beF0NM575ymQ6DVnqzbVwo7_CEcC5yQ3D6wxzpcA25xHHFiSzDGPRJps_ZT_punBwkNGOphmBwnYbJsPLqqBwPrbxq9L8fNSBxs3UZVNvFGq7BgVHWZAUCsWApxKpo8XiUziHnWpLO0ESItk1DP2e7wR6B6bcYGvdfWyLHE8mp-twQeD6W88ZKeuoznYFi2WM_iRX5fGHxgj9fzYr67PYt6AkeoJFBUMVHmiSjKsrzMuEiT4msA-Z8ODwED_anLj08L-c5W.aw4AuA.ghbKvt1IKT6AknfFlv0rR2qvzDk; HttpOnly; Path=/; SameSite=Lax
```

### 435-update-disable-last-admin

Arguments: `PATCH /api/users/edc95aaa-d14a-47f6-b03a-25f434f77490`

at header set-cookie, line 1, column 465, char 464: expected "…D_anLj08M485X.aw⟨3⟩", got "…D_anLj08M485X.aw⟨4⟩AuQ.42aIwoxHkCpV…"

header set-cookie:

```diff
- session=.eJyVkUFOwzAQRe-SNUGxm8RJDoBEEaxAlCJkTeNJY5HYkT1tVRB3xw0NLbBiY_l9_T-eGb9HsKFWertxNUZV1NkauuhiVN_-yrV3jST7iiaILOENAwYrzosEWJ4WTCnBsoyJcCY1Z6JJipyH3ICu91H1HOoqTZVDUEFV4NuVBacmAY0arDZUgatbvcVz6beF0NM575ymQ6DVnqzbVwo7_CEcC5yQ3D6wxzpcA25xHHFiSzDGPRJps_ZT_punBwkNGOphmBwnYbJsPLqqBwPrbxq9L8fNSBxs3UZVPvFGq7BgVHWZAUCsWApxKpo8XiUziHnWpLO0ESItk1DP2e7wR6B6bcYGvdfWyLHE8mp-twQeD6W88ZKeuoznYFi2WM_iRX5fGHxgj9fzYr67PYt6AkeoJFBUMVHmiSjKsrzMuEiT4msA-Z8ODwED_anLj08M485X.aw3[..]; HttpOnly; Path=/; SameSite=Lax
+ session=.eJyVkUFOwzAQRe-SNUGxm8RJDoBEEaxAlCJkTeNJY5HYkT1tVRB3xw0NLbBiY_l9_T-eGb9HsKFWertxNUZV1NkauuhiVN_-yrV3jST7iiaILOENAwYrzosEWJ4WTCnBsoyJcCY1Z6JJipyH3ICu91H1HOoqTZVDUEFV4NuVBacmAY0arDZUgatbvcVz6beF0NM575ymQ6DVnqzbVwo7_CEcC5yQ3D6wxzpcA25xHHFiSzDGPRJps_ZT_punBwkNGOphmBwnYbJsPLqqBwPrbxq9L8fNSBxs3UZVPvFGq7BgVHWZAUCsWApxKpo8XiUziHnWpLO0ESItk1DP2e7wR6B6bcYGvdfWyLHE8mp-twQeD6W88ZKeuoznYFi2WM_iRX5fGHxgj9fzYr67PYt6AkeoJFBUMVHmiSjKsrzMuEiT4msA-Z8ODwED_anLj08M485X.aw4AuQ.42aIwoxHkCpVV3ewzAR4226r7Uo; HttpOnly; Path=/; SameSite=Lax
```

### 436-update-operator-denied

Arguments: `PATCH /api/users/40000000-0000-4000-8000-000000000001`

at header set-cookie, line 1, column 451, char 450: expected "…ruq9_kFC7y8ng.aw⟨3⟩", got "…ruq9_kFC7y8ng.aw⟨4⟩AuQ.CU2g30VYfXiK…"

header set-cookie:

```diff
- session=.eJyVkU9PhDAQxb8L58WUAOXPzYOi8WKyuhtjDBnaqZBlKbYDm9X43S0oceOevPX9Mm_mzfTDg4Hq0urBCPRyr9UCWm810_dzLKxRJekddg6mWSaZyECEgjNUVRRmoVSJ4hDxSgFXoZBZILnz9Wj21sufXV_ZUG4QpKMSbF1pMHIB2MleNx3lYETdjHiK_pYQWjrVB9PQZKgbS9ocl_pfSebotEXhnk6OOG-0aE0w2y0SNd2rXfyEHXS0h_4cfE98-dmuxF6L2sv5oodGuiMxHkOgYunzNIz9iDH0MyaVX6m4CqNKBTKKXVej2-nOg0Uzh7C20V05dyhui_aw2z5gWvAb3Izm8mldPMHdutokj_dvbLymK59v4zixJ1ZLYAhlCeTlQZJxlrjvyi6SgKUxT1bzpPI_CSdDB_sppXYLgruq9_kFC7y8ng.aw3[..]; HttpOnly; Path=/; SameSite=Lax
+ session=.eJyVkU9PhDAQxb8L58WUAOXPzYOi8WKyuhtjDBnaqZBlKbYDm9X43S0oceOevPX9Mm_mzfTDg4Hq0urBCPRyr9UCWm810_dzLKxRJekddg6mWSaZyECEgjNUVRRmoVSJ4hDxSgFXoZBZILnz9Wj21sufXV_ZUG4QpKMSbF1pMHIB2MleNx3lYETdjHiK_pYQWjrVB9PQZKgbS9ocl_pfSebotEXhnk6OOG-0aE0w2y0SNd2rXfyEHXS0h_4cfE98-dmuxF6L2sv5oodGuiMxHkOgYunzNIz9iDH0MyaVX6m4CqNKBTKKXVej2-nOg0Uzh7C20V05dyhui_aw2z5gWvAb3Izm8mldPMHdutokj_dvbLymK59v4zixJ1ZLYAhlCeTlQZJxlrjvyi6SgKUxT1bzpPI_CSdDB_sppXYLgruq9_kFC7y8ng.aw4AuQ.CU2g30VYfXiKAUpZ2lKs64zNIm8; HttpOnly; Path=/; SameSite=Lax
```

### 437-update-disable-then-conflict

Arguments: `PATCH /api/users/40000000-0000-4000-8000-000000000005`

at header set-cookie, line 1, column 465, char 464: expected "…D_anLj08M485X.aw⟨3⟩", got "…D_anLj08M485X.aw⟨4⟩Aug.jkEZNfcMPFVM…"

header set-cookie:

```diff
- session=.eJyVkUFOwzAQRe-SNUGxm8RJDoBEEaxAlCJkTeNJY5HYkT1tVRB3xw0NLbBiY_l9_T-eGb9HsKFWertxNUZV1NkauuhiVN_-yrV3jST7iiaILOENAwYrzosEWJ4WTCnBsoyJcCY1Z6JJipyH3ICu91H1HOoqTZVDUEFV4NuVBacmAY0arDZUgatbvcVz6beF0NM575ymQ6DVnqzbVwo7_CEcC5yQ3D6wxzpcA25xHHFiSzDGPRJps_ZT_punBwkNGOphmBwnYbJsPLqqBwPrbxq9L8fNSBxs3UZVPvFGq7BgVHWZAUCsWApxKpo8XiUziHnWpLO0ESItk1DP2e7wR6B6bcYGvdfWyLHE8mp-twQeD6W88ZKeuoznYFi2WM_iRX5fGHxgj9fzYr67PYt6AkeoJFBUMVHmiSjKsrzMuEiT4msA-Z8ODwED_anLj08M485X.aw3[..]; HttpOnly; Path=/; SameSite=Lax
+ session=.eJyVkUFOwzAQRe-SNUGxm8RJDoBEEaxAlCJkTeNJY5HYkT1tVRB3xw0NLbBiY_l9_T-eGb9HsKFWertxNUZV1NkauuhiVN_-yrV3jST7iiaILOENAwYrzosEWJ4WTCnBsoyJcCY1Z6JJipyH3ICu91H1HOoqTZVDUEFV4NuVBacmAY0arDZUgatbvcVz6beF0NM575ymQ6DVnqzbVwo7_CEcC5yQ3D6wxzpcA25xHHFiSzDGPRJps_ZT_punBwkNGOphmBwnYbJsPLqqBwPrbxq9L8fNSBxs3UZVPvFGq7BgVHWZAUCsWApxKpo8XiUziHnWpLO0ESItk1DP2e7wR6B6bcYGvdfWyLHE8mp-twQeD6W88ZKeuoznYFi2WM_iRX5fGHxgj9fzYr67PYt6AkeoJFBUMVHmiSjKsrzMuEiT4msA-Z8ODwED_anLj08M485X.aw4Aug.jkEZNfcMPFVMQjyX5FqVDOAUjFY; HttpOnly; Path=/; SameSite=Lax
```

### 438-update-clear-upn

Arguments: `PATCH /api/users/40000000-0000-4000-8000-000000000001`

at header set-cookie, line 1, column 465, char 464: expected "…D_anLj08M485X.aw⟨3⟩", got "…D_anLj08M485X.aw⟨4⟩Aug.jkEZNfcMPFVM…"

header set-cookie:

```diff
- session=.eJyVkUFOwzAQRe-SNUGxm8RJDoBEEaxAlCJkTeNJY5HYkT1tVRB3xw0NLbBiY_l9_T-eGb9HsKFWertxNUZV1NkauuhiVN_-yrV3jST7iiaILOENAwYrzosEWJ4WTCnBsoyJcCY1Z6JJipyH3ICu91H1HOoqTZVDUEFV4NuVBacmAY0arDZUgatbvcVz6beF0NM575ymQ6DVnqzbVwo7_CEcC5yQ3D6wxzpcA25xHHFiSzDGPRJps_ZT_punBwkNGOphmBwnYbJsPLqqBwPrbxq9L8fNSBxs3UZVPvFGq7BgVHWZAUCsWApxKpo8XiUziHnWpLO0ESItk1DP2e7wR6B6bcYGvdfWyLHE8mp-twQeD6W88ZKeuoznYFi2WM_iRX5fGHxgj9fzYr67PYt6AkeoJFBUMVHmiSjKsrzMuEiT4msA-Z8ODwED_anLj08M485X.aw3[..]; HttpOnly; Path=/; SameSite=Lax
+ session=.eJyVkUFOwzAQRe-SNUGxm8RJDoBEEaxAlCJkTeNJY5HYkT1tVRB3xw0NLbBiY_l9_T-eGb9HsKFWertxNUZV1NkauuhiVN_-yrV3jST7iiaILOENAwYrzosEWJ4WTCnBsoyJcCY1Z6JJipyH3ICu91H1HOoqTZVDUEFV4NuVBacmAY0arDZUgatbvcVz6beF0NM575ymQ6DVnqzbVwo7_CEcC5yQ3D6wxzpcA25xHHFiSzDGPRJps_ZT_punBwkNGOphmBwnYbJsPLqqBwPrbxq9L8fNSBxs3UZVPvFGq7BgVHWZAUCsWApxKpo8XiUziHnWpLO0ESItk1DP2e7wR6B6bcYGvdfWyLHE8mp-twQeD6W88ZKeuoznYFi2WM_iRX5fGHxgj9fzYr67PYt6AkeoJFBUMVHmiSjKsrzMuEiT4msA-Z8ODwED_anLj08M485X.aw4Aug.jkEZNfcMPFVMQjyX5FqVDOAUjFY; HttpOnly; Path=/; SameSite=Lax
```

### 440-password-missing

Arguments: `POST /api/users/40000000-0000-4000-8000-000000000999/password`

at header set-cookie, line 1, column 465, char 464: expected "…B_tTlxycNzc5Y.aw⟨3⟩", got "…B_tTlxycNzc5Y.aw⟨4⟩Aug.79uVFyFNm0hO…"

header set-cookie:

```diff
- session=.eJyVkUFOwzAQRe-SNUGxm8RJDoBEEaxAlCJkTeNJY5HYkT1tVRB3xw0NLbBiY_l9_T-eGb9HsKFWertxNUZV1NkauuhiVN_-yrV3jST7iiaILOENAwYrzosEWJ4WTCnBsoyJcCY1Z6JJipyH3ICu91H1HOoqTZVDUEFV4NuVBacmAY0arDZUgatbvcVz6beF0NM575ymQ6DVnqzbVwo7_CEcC5yQ3D6wxzpcA25xHHFiSzDGPRJps_ZT_punBwkNGOphmBwnYbJsPLqqBwPrbxq9L8fNSBxs3UaVmHijVVgwqrrMACBWLIU4FU0er5IZxDxr0lnaCJGWSajnbHf4I1C9NmOD3mtr5FhieTW_WwKPh1LeeElPXcZzMCxbrGfxIr8vDD6wx-t5Md_dnkU9gSNUEiiqmCjzRBRlWV5mXKRJ8TWA_E-Hh4CB_tTlxycNzc5Y.aw3[..]; HttpOnly; Path=/; SameSite=Lax
+ session=.eJyVkUFOwzAQRe-SNUGxm8RJDoBEEaxAlCJkTeNJY5HYkT1tVRB3xw0NLbBiY_l9_T-eGb9HsKFWertxNUZV1NkauuhiVN_-yrV3jST7iiaILOENAwYrzosEWJ4WTCnBsoyJcCY1Z6JJipyH3ICu91H1HOoqTZVDUEFV4NuVBacmAY0arDZUgatbvcVz6beF0NM575ymQ6DVnqzbVwo7_CEcC5yQ3D6wxzpcA25xHHFiSzDGPRJps_ZT_punBwkNGOphmBwnYbJsPLqqBwPrbxq9L8fNSBxs3UaVmHijVVgwqrrMACBWLIU4FU0er5IZxDxr0lnaCJGWSajnbHf4I1C9NmOD3mtr5FhieTW_WwKPh1LeeElPXcZzMCxbrGfxIr8vDD6wx-t5Md_dnkU9gSNUEiiqmCjzRBRlWV5mXKRJ8TWA_E-Hh4CB_tTlxycNzc5Y.aw4Aug.79uVFyFNm0hOAFxSTt1VrNyf5eY; HttpOnly; Path=/; SameSite=Lax
```

at body, line 23, column 97, char 1402: expected "…jMjE3ZjA4NjIi.aw⟨3⟩", got "…jMjE3ZjA4NjIi.aw⟨4⟩Aug.7B6mizA6RIzD…"

body:

```diff
  ⋮
      <link href="/static/css/hookwise-console.css?v=5eb33b94e179" rel="stylesheet">
      <meta name="hookwise-logo-url" content="/static/img/logo.png?v=6bac096cb166">
      <meta name="hookwise-ticket-url-template" content="http://127.0.0.1:38923/v4_6_release/services/system_io/Service/fv_sr100_request.rails?service_recid={ticket_id}">
-     <meta name="csrf-token" content="IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw3[..]">
+     <meta name="csrf-token" content="IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw4Aug.7B6mizA6RIzDlaQYzc--PLbOQug">
      <meta name="hw-account" content="[..]">
      
      <meta name="hw-perms" content="audit:read dashboard:read endpoint:archive endpoint:read endpoint:test endpoint:write history:delete history:read history:retry secret:reveal secret:rotate settings:read settings:write tenantmap:read tenantmap:write user:manage user:read">
  ⋮
  </head>
  
  <body class="" hx-boost="true"
-     hx-headers='{"X-CSRFToken": "IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw3[..]"}'>
+     hx-headers='{"X-CSRFToken": "IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw4Aug.7B6mizA6RIzDlaQYzc--PLbOQug"}'>
      
      
  <svg xmlns="http://www.w3.org/2000/svg" class="hw-sprite" aria-hidden="true" focusable="false">
  ⋮
                  </a>
                  
                  <form action="/logout" method="POST" hx-boost="false" style="display: contents">
-                     <input type="hidden" name="csrf_token" value="IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw3[..]">
+                     <input type="hidden" name="csrf_token" value="IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw4Aug.7B6mizA6RIzDlaQYzc--PLbOQug">
                      <button type="submit" class="nav-link nav-logout">
                          
  <svg class="nav-icon" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true" focusable="false">
  ⋮
```

### 441-password-entra

Arguments: `POST /api/users/40000000-0000-4000-8000-000000000002/password`

at header set-cookie, line 1, column 465, char 464: expected "…B_tTlxycNzc5Y.aw⟨3⟩", got "…B_tTlxycNzc5Y.aw⟨4⟩Auw.H5-es8m6x3id…"

header set-cookie:

```diff
- session=.eJyVkUFOwzAQRe-SNUGxm8RJDoBEEaxAlCJkTeNJY5HYkT1tVRB3xw0NLbBiY_l9_T-eGb9HsKFWertxNUZV1NkauuhiVN_-yrV3jST7iiaILOENAwYrzosEWJ4WTCnBsoyJcCY1Z6JJipyH3ICu91H1HOoqTZVDUEFV4NuVBacmAY0arDZUgatbvcVz6beF0NM575ymQ6DVnqzbVwo7_CEcC5yQ3D6wxzpcA25xHHFiSzDGPRJps_ZT_punBwkNGOphmBwnYbJsPLqqBwPrbxq9L8fNSBxs3UaVmHijVVgwqrrMACBWLIU4FU0er5IZxDxr0lnaCJGWSajnbHf4I1C9NmOD3mtr5FhieTW_WwKPh1LeeElPXcZzMCxbrGfxIr8vDD6wx-t5Md_dnkU9gSNUEiiqmCjzRBRlWV5mXKRJ8TWA_E-Hh4CB_tTlxycNzc5Y.aw3[..]; HttpOnly; Path=/; SameSite=Lax
+ session=.eJyVkUFOwzAQRe-SNUGxm8RJDoBEEaxAlCJkTeNJY5HYkT1tVRB3xw0NLbBiY_l9_T-eGb9HsKFWertxNUZV1NkauuhiVN_-yrV3jST7iiaILOENAwYrzosEWJ4WTCnBsoyJcCY1Z6JJipyH3ICu91H1HOoqTZVDUEFV4NuVBacmAY0arDZUgatbvcVz6beF0NM575ymQ6DVnqzbVwo7_CEcC5yQ3D6wxzpcA25xHHFiSzDGPRJps_ZT_punBwkNGOphmBwnYbJsPLqqBwPrbxq9L8fNSBxs3UaVmHijVVgwqrrMACBWLIU4FU0er5IZxDxr0lnaCJGWSajnbHf4I1C9NmOD3mtr5FhieTW_WwKPh1LeeElPXcZzMCxbrGfxIr8vDD6wx-t5Md_dnkU9gSNUEiiqmCjzRBRlWV5mXKRJ8TWA_E-Hh4CB_tTlxycNzc5Y.aw4Auw.H5-es8m6x3idgmBTzR4gbFpUim4; HttpOnly; Path=/; SameSite=Lax
```

### 442-password-short

Arguments: `POST /api/users/40000000-0000-4000-8000-000000000001/password`

at header set-cookie, line 1, column 465, char 464: expected "…B_tTlxycNzc5Y.aw⟨3⟩", got "…B_tTlxycNzc5Y.aw⟨4⟩Auw.H5-es8m6x3id…"

header set-cookie:

```diff
- session=.eJyVkUFOwzAQRe-SNUGxm8RJDoBEEaxAlCJkTeNJY5HYkT1tVRB3xw0NLbBiY_l9_T-eGb9HsKFWertxNUZV1NkauuhiVN_-yrV3jST7iiaILOENAwYrzosEWJ4WTCnBsoyJcCY1Z6JJipyH3ICu91H1HOoqTZVDUEFV4NuVBacmAY0arDZUgatbvcVz6beF0NM575ymQ6DVnqzbVwo7_CEcC5yQ3D6wxzpcA25xHHFiSzDGPRJps_ZT_punBwkNGOphmBwnYbJsPLqqBwPrbxq9L8fNSBxs3UaVmHijVVgwqrrMACBWLIU4FU0er5IZxDxr0lnaCJGWSajnbHf4I1C9NmOD3mtr5FhieTW_WwKPh1LeeElPXcZzMCxbrGfxIr8vDD6wx-t5Md_dnkU9gSNUEiiqmCjzRBRlWV5mXKRJ8TWA_E-Hh4CB_tTlxycNzc5Y.aw3[..]; HttpOnly; Path=/; SameSite=Lax
+ session=.eJyVkUFOwzAQRe-SNUGxm8RJDoBEEaxAlCJkTeNJY5HYkT1tVRB3xw0NLbBiY_l9_T-eGb9HsKFWertxNUZV1NkauuhiVN_-yrV3jST7iiaILOENAwYrzosEWJ4WTCnBsoyJcCY1Z6JJipyH3ICu91H1HOoqTZVDUEFV4NuVBacmAY0arDZUgatbvcVz6beF0NM575ymQ6DVnqzbVwo7_CEcC5yQ3D6wxzpcA25xHHFiSzDGPRJps_ZT_punBwkNGOphmBwnYbJsPLqqBwPrbxq9L8fNSBxs3UaVmHijVVgwqrrMACBWLIU4FU0er5IZxDxr0lnaCJGWSajnbHf4I1C9NmOD3mtr5FhieTW_WwKPh1LeeElPXcZzMCxbrGfxIr8vDD6wx-t5Md_dnkU9gSNUEiiqmCjzRBRlWV5mXKRJ8TWA_E-Hh4CB_tTlxycNzc5Y.aw4Auw.H5-es8m6x3idgmBTzR4gbFpUim4; HttpOnly; Path=/; SameSite=Lax
```

### 443-password-set

Arguments: `POST /api/users/40000000-0000-4000-8000-000000000001/password`

at header set-cookie, line 1, column 465, char 464: expected "…B_tTlxycNzc5Y.aw⟨3⟩", got "…B_tTlxycNzc5Y.aw⟨4⟩AvA.Zoj6CUYi2a8c…"

header set-cookie:

```diff
- session=.eJyVkUFOwzAQRe-SNUGxm8RJDoBEEaxAlCJkTeNJY5HYkT1tVRB3xw0NLbBiY_l9_T-eGb9HsKFWertxNUZV1NkauuhiVN_-yrV3jST7iiaILOENAwYrzosEWJ4WTCnBsoyJcCY1Z6JJipyH3ICu91H1HOoqTZVDUEFV4NuVBacmAY0arDZUgatbvcVz6beF0NM575ymQ6DVnqzbVwo7_CEcC5yQ3D6wxzpcA25xHHFiSzDGPRJps_ZT_punBwkNGOphmBwnYbJsPLqqBwPrbxq9L8fNSBxs3UaVmHijVVgwqrrMACBWLIU4FU0er5IZxDxr0lnaCJGWSajnbHf4I1C9NmOD3mtr5FhieTW_WwKPh1LeeElPXcZzMCxbrGfxIr8vDD6wx-t5Md_dnkU9gSNUEiiqmCjzRBRlWV5mXKRJ8TWA_E-Hh4CB_tTlxycNzc5Y.aw3[..]; HttpOnly; Path=/; SameSite=Lax
+ session=.eJyVkUFOwzAQRe-SNUGxm8RJDoBEEaxAlCJkTeNJY5HYkT1tVRB3xw0NLbBiY_l9_T-eGb9HsKFWertxNUZV1NkauuhiVN_-yrV3jST7iiaILOENAwYrzosEWJ4WTCnBsoyJcCY1Z6JJipyH3ICu91H1HOoqTZVDUEFV4NuVBacmAY0arDZUgatbvcVz6beF0NM575ymQ6DVnqzbVwo7_CEcC5yQ3D6wxzpcA25xHHFiSzDGPRJps_ZT_punBwkNGOphmBwnYbJsPLqqBwPrbxq9L8fNSBxs3UaVmHijVVgwqrrMACBWLIU4FU0er5IZxDxr0lnaCJGWSajnbHf4I1C9NmOD3mtr5FhieTW_WwKPh1LeeElPXcZzMCxbrGfxIr8vDD6wx-t5Md_dnkU9gSNUEiiqmCjzRBRlWV5mXKRJ8TWA_E-Hh4CB_tTlxycNzc5Y.aw4AvA.Zoj6CUYi2a8c7jF1w-XCO47eeh0; HttpOnly; Path=/; SameSite=Lax
```

### 444-password-viewer-denied

Arguments: `POST /api/users/40000000-0000-4000-8000-000000000001/password`

at header set-cookie, line 1, column 387, char 386: expected "…PbXzs8vXyCMww.aw⟨3⟩", got "…PbXzs8vXyCMww.aw⟨4⟩AvA.MPqlewU_1G9B…"

header set-cookie:

```diff
- session=.eJyVj0FPwyAYhv8L59WUjlLoTY03M3WJejCGUPhYiR0woE5n_O920yYmnjw-D3lf3u8DyTH3IvkxKkAtGrySA1qc7OGvVikakf0LuEkShWtN69qA6QghnWa0NNxUNWWm7gjgigBnGk-5AHGbUPuEtEx952XUbQSppxdwOnjr8sy9TdnH9xkT5GzdJs2cwUmXtzJ8i-efagHBqx61zcyj1dNCVtVSsWVVSENpQcqGFJ3GutCUlSWpSIcNnUqjH45HvlrYQzx9mpL1Tpw61g_3ePcW1qK42Nw8Lld6uB53V_L8klNnw2q1V_7uFh-ICftf0ZRlzKCFzKjFDadlwzjnZ6xpCKFkgcYEUfxn4zHg5PbXzs8vXyCMww.aw3[..]; HttpOnly; Path=/; SameSite=Lax
+ session=.eJyVj0FPwyAYhv8L59WUjlLoTY03M3WJejCGUPhYiR0woE5n_O920yYmnjw-D3lf3u8DyTH3IvkxKkAtGrySA1qc7OGvVikakf0LuEkShWtN69qA6QghnWa0NNxUNWWm7gjgigBnGk-5AHGbUPuEtEx952XUbQSppxdwOnjr8sy9TdnH9xkT5GzdJs2cwUmXtzJ8i-efagHBqx61zcyj1dNCVtVSsWVVSENpQcqGFJ3GutCUlSWpSIcNnUqjH45HvlrYQzx9mpL1Tpw61g_3ePcW1qK42Nw8Lld6uB53V_L8klNnw2q1V_7uFh-ICftf0ZRlzKCFzKjFDadlwzjnZ6xpCKFkgcYEUfxn4zHg5PbXzs8vXyCMww.aw4AvA.MPqlewU_1G9BjCj7iHMiT-wIf1o; HttpOnly; Path=/; SameSite=Lax
```

### 445-mfa-missing

Arguments: `DELETE /api/users/40000000-0000-4000-8000-000000000999/mfa`

at header set-cookie, line 1, column 465, char 464: expected "…B_tTlxycNzc5Y.aw⟨3⟩", got "…B_tTlxycNzc5Y.aw⟨4⟩AvQ.eJL2_34Aq22E…"

header set-cookie:

```diff
- session=.eJyVkUFOwzAQRe-SNUGxm8RJDoBEEaxAlCJkTeNJY5HYkT1tVRB3xw0NLbBiY_l9_T-eGb9HsKFWertxNUZV1NkauuhiVN_-yrV3jST7iiaILOENAwYrzosEWJ4WTCnBsoyJcCY1Z6JJipyH3ICu91H1HOoqTZVDUEFV4NuVBacmAY0arDZUgatbvcVz6beF0NM575ymQ6DVnqzbVwo7_CEcC5yQ3D6wxzpcA25xHHFiSzDGPRJps_ZT_punBwkNGOphmBwnYbJsPLqqBwPrbxq9L8fNSBxs3UaVmHijVVgwqrrMACBWLIU4FU0er5IZxDxr0lnaCJGWSajnbHf4I1C9NmOD3mtr5FhieTW_WwKPh1LeeElPXcZzMCxbrGfxIr8vDD6wx-t5Md_dnkU9gSNUEiiqmCjzRBRlWV5mXKRJ8TWA_E-Hh4CB_tTlxycNzc5Y.aw3[..]; HttpOnly; Path=/; SameSite=Lax
+ session=.eJyVkUFOwzAQRe-SNUGxm8RJDoBEEaxAlCJkTeNJY5HYkT1tVRB3xw0NLbBiY_l9_T-eGb9HsKFWertxNUZV1NkauuhiVN_-yrV3jST7iiaILOENAwYrzosEWJ4WTCnBsoyJcCY1Z6JJipyH3ICu91H1HOoqTZVDUEFV4NuVBacmAY0arDZUgatbvcVz6beF0NM575ymQ6DVnqzbVwo7_CEcC5yQ3D6wxzpcA25xHHFiSzDGPRJps_ZT_punBwkNGOphmBwnYbJsPLqqBwPrbxq9L8fNSBxs3UaVmHijVVgwqrrMACBWLIU4FU0er5IZxDxr0lnaCJGWSajnbHf4I1C9NmOD3mtr5FhieTW_WwKPh1LeeElPXcZzMCxbrGfxIr8vDD6wx-t5Md_dnkU9gSNUEiiqmCjzRBRlWV5mXKRJ8TWA_E-Hh4CB_tTlxycNzc5Y.aw4AvQ.eJL2_34Aq22E1E7dfDjH-5f4esg; HttpOnly; Path=/; SameSite=Lax
```

at body, line 23, column 97, char 1402: expected "…jMjE3ZjA4NjIi.aw⟨3⟩", got "…jMjE3ZjA4NjIi.aw⟨4⟩AvQ.qgVVqGqYccy0…"

body:

```diff
  ⋮
      <link href="/static/css/hookwise-console.css?v=5eb33b94e179" rel="stylesheet">
      <meta name="hookwise-logo-url" content="/static/img/logo.png?v=6bac096cb166">
      <meta name="hookwise-ticket-url-template" content="http://127.0.0.1:38923/v4_6_release/services/system_io/Service/fv_sr100_request.rails?service_recid={ticket_id}">
-     <meta name="csrf-token" content="IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw3[..]">
+     <meta name="csrf-token" content="IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw4AvQ.qgVVqGqYccy0ObXX1F9yFSTK_4M">
      <meta name="hw-account" content="[..]">
      
      <meta name="hw-perms" content="audit:read dashboard:read endpoint:archive endpoint:read endpoint:test endpoint:write history:delete history:read history:retry secret:reveal secret:rotate settings:read settings:write tenantmap:read tenantmap:write user:manage user:read">
  ⋮
  </head>
  
  <body class="" hx-boost="true"
-     hx-headers='{"X-CSRFToken": "IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw3[..]"}'>
+     hx-headers='{"X-CSRFToken": "IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw4AvQ.qgVVqGqYccy0ObXX1F9yFSTK_4M"}'>
      
      
  <svg xmlns="http://www.w3.org/2000/svg" class="hw-sprite" aria-hidden="true" focusable="false">
  ⋮
                  </a>
                  
                  <form action="/logout" method="POST" hx-boost="false" style="display: contents">
-                     <input type="hidden" name="csrf_token" value="IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw3[..]">
+                     <input type="hidden" name="csrf_token" value="IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw4AvQ.qgVVqGqYccy0ObXX1F9yFSTK_4M">
                      <button type="submit" class="nav-link nav-logout">
                          
  <svg class="nav-icon" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true" focusable="false">
  ⋮
```

### 446-mfa-entra

Arguments: `DELETE /api/users/40000000-0000-4000-8000-000000000002/mfa`

at header set-cookie, line 1, column 465, char 464: expected "…B_tTlxycNzc5Y.aw⟨3⟩", got "…B_tTlxycNzc5Y.aw⟨4⟩AvQ.eJL2_34Aq22E…"

header set-cookie:

```diff
- session=.eJyVkUFOwzAQRe-SNUGxm8RJDoBEEaxAlCJkTeNJY5HYkT1tVRB3xw0NLbBiY_l9_T-eGb9HsKFWertxNUZV1NkauuhiVN_-yrV3jST7iiaILOENAwYrzosEWJ4WTCnBsoyJcCY1Z6JJipyH3ICu91H1HOoqTZVDUEFV4NuVBacmAY0arDZUgatbvcVz6beF0NM575ymQ6DVnqzbVwo7_CEcC5yQ3D6wxzpcA25xHHFiSzDGPRJps_ZT_punBwkNGOphmBwnYbJsPLqqBwPrbxq9L8fNSBxs3UaVmHijVVgwqrrMACBWLIU4FU0er5IZxDxr0lnaCJGWSajnbHf4I1C9NmOD3mtr5FhieTW_WwKPh1LeeElPXcZzMCxbrGfxIr8vDD6wx-t5Md_dnkU9gSNUEiiqmCjzRBRlWV5mXKRJ8TWA_E-Hh4CB_tTlxycNzc5Y.aw3[..]; HttpOnly; Path=/; SameSite=Lax
+ session=.eJyVkUFOwzAQRe-SNUGxm8RJDoBEEaxAlCJkTeNJY5HYkT1tVRB3xw0NLbBiY_l9_T-eGb9HsKFWertxNUZV1NkauuhiVN_-yrV3jST7iiaILOENAwYrzosEWJ4WTCnBsoyJcCY1Z6JJipyH3ICu91H1HOoqTZVDUEFV4NuVBacmAY0arDZUgatbvcVz6beF0NM575ymQ6DVnqzbVwo7_CEcC5yQ3D6wxzpcA25xHHFiSzDGPRJps_ZT_punBwkNGOphmBwnYbJsPLqqBwPrbxq9L8fNSBxs3UaVmHijVVgwqrrMACBWLIU4FU0er5IZxDxr0lnaCJGWSajnbHf4I1C9NmOD3mtr5FhieTW_WwKPh1LeeElPXcZzMCxbrGfxIr8vDD6wx-t5Md_dnkU9gSNUEiiqmCjzRBRlWV5mXKRJ8TWA_E-Hh4CB_tTlxycNzc5Y.aw4AvQ.eJL2_34Aq22E1E7dfDjH-5f4esg; HttpOnly; Path=/; SameSite=Lax
```

### 447-mfa-none

Arguments: `DELETE /api/users/40000000-0000-4000-8000-000000000005/mfa`

at header set-cookie, line 1, column 465, char 464: expected "…B_tTlxycNzc5Y.aw⟨3⟩", got "…B_tTlxycNzc5Y.aw⟨4⟩AvQ.eJL2_34Aq22E…"

header set-cookie:

```diff
- session=.eJyVkUFOwzAQRe-SNUGxm8RJDoBEEaxAlCJkTeNJY5HYkT1tVRB3xw0NLbBiY_l9_T-eGb9HsKFWertxNUZV1NkauuhiVN_-yrV3jST7iiaILOENAwYrzosEWJ4WTCnBsoyJcCY1Z6JJipyH3ICu91H1HOoqTZVDUEFV4NuVBacmAY0arDZUgatbvcVz6beF0NM575ymQ6DVnqzbVwo7_CEcC5yQ3D6wxzpcA25xHHFiSzDGPRJps_ZT_punBwkNGOphmBwnYbJsPLqqBwPrbxq9L8fNSBxs3UaVmHijVVgwqrrMACBWLIU4FU0er5IZxDxr0lnaCJGWSajnbHf4I1C9NmOD3mtr5FhieTW_WwKPh1LeeElPXcZzMCxbrGfxIr8vDD6wx-t5Md_dnkU9gSNUEiiqmCjzRBRlWV5mXKRJ8TWA_E-Hh4CB_tTlxycNzc5Y.aw3[..]; HttpOnly; Path=/; SameSite=Lax
+ session=.eJyVkUFOwzAQRe-SNUGxm8RJDoBEEaxAlCJkTeNJY5HYkT1tVRB3xw0NLbBiY_l9_T-eGb9HsKFWertxNUZV1NkauuhiVN_-yrV3jST7iiaILOENAwYrzosEWJ4WTCnBsoyJcCY1Z6JJipyH3ICu91H1HOoqTZVDUEFV4NuVBacmAY0arDZUgatbvcVz6beF0NM575ymQ6DVnqzbVwo7_CEcC5yQ3D6wxzpcA25xHHFiSzDGPRJps_ZT_punBwkNGOphmBwnYbJsPLqqBwPrbxq9L8fNSBxs3UaVmHijVVgwqrrMACBWLIU4FU0er5IZxDxr0lnaCJGWSajnbHf4I1C9NmOD3mtr5FhieTW_WwKPh1LeeElPXcZzMCxbrGfxIr8vDD6wx-t5Md_dnkU9gSNUEiiqmCjzRBRlWV5mXKRJ8TWA_E-Hh4CB_tTlxycNzc5Y.aw4AvQ.eJL2_34Aq22E1E7dfDjH-5f4esg; HttpOnly; Path=/; SameSite=Lax
```

### 448-mfa-reset

Arguments: `DELETE /api/users/40000000-0000-4000-8000-000000000001/mfa`

at header set-cookie, line 1, column 465, char 464: expected "…B_tTlxycNzc5Y.aw⟨3⟩", got "…B_tTlxycNzc5Y.aw⟨4⟩Avg.wfAVWBYOX28D…"

header set-cookie:

```diff
- session=.eJyVkUFOwzAQRe-SNUGxm8RJDoBEEaxAlCJkTeNJY5HYkT1tVRB3xw0NLbBiY_l9_T-eGb9HsKFWertxNUZV1NkauuhiVN_-yrV3jST7iiaILOENAwYrzosEWJ4WTCnBsoyJcCY1Z6JJipyH3ICu91H1HOoqTZVDUEFV4NuVBacmAY0arDZUgatbvcVz6beF0NM575ymQ6DVnqzbVwo7_CEcC5yQ3D6wxzpcA25xHHFiSzDGPRJps_ZT_punBwkNGOphmBwnYbJsPLqqBwPrbxq9L8fNSBxs3UaVmHijVVgwqrrMACBWLIU4FU0er5IZxDxr0lnaCJGWSajnbHf4I1C9NmOD3mtr5FhieTW_WwKPh1LeeElPXcZzMCxbrGfxIr8vDD6wx-t5Md_dnkU9gSNUEiiqmCjzRBRlWV5mXKRJ8TWA_E-Hh4CB_tTlxycNzc5Y.aw3[..]; HttpOnly; Path=/; SameSite=Lax
+ session=.eJyVkUFOwzAQRe-SNUGxm8RJDoBEEaxAlCJkTeNJY5HYkT1tVRB3xw0NLbBiY_l9_T-eGb9HsKFWertxNUZV1NkauuhiVN_-yrV3jST7iiaILOENAwYrzosEWJ4WTCnBsoyJcCY1Z6JJipyH3ICu91H1HOoqTZVDUEFV4NuVBacmAY0arDZUgatbvcVz6beF0NM575ymQ6DVnqzbVwo7_CEcC5yQ3D6wxzpcA25xHHFiSzDGPRJps_ZT_punBwkNGOphmBwnYbJsPLqqBwPrbxq9L8fNSBxs3UaVmHijVVgwqrrMACBWLIU4FU0er5IZxDxr0lnaCJGWSajnbHf4I1C9NmOD3mtr5FhieTW_WwKPh1LeeElPXcZzMCxbrGfxIr8vDD6wx-t5Md_dnkU9gSNUEiiqmCjzRBRlWV5mXKRJ8TWA_E-Hh4CB_tTlxycNzc5Y.aw4Avg.wfAVWBYOX28DxVQa-ApzosMcQtE; HttpOnly; Path=/; SameSite=Lax
```

### 450-roles-unknown

Arguments: `PUT /api/users/40000000-0000-4000-8000-000000000001/roles`

at header set-cookie, line 1, column 465, char 464: expected "…B_tTlxycNzc5Y.aw⟨3⟩", got "…B_tTlxycNzc5Y.aw⟨4⟩Avg.wfAVWBYOX28D…"

header set-cookie:

```diff
- session=.eJyVkUFOwzAQRe-SNUGxm8RJDoBEEaxAlCJkTeNJY5HYkT1tVRB3xw0NLbBiY_l9_T-eGb9HsKFWertxNUZV1NkauuhiVN_-yrV3jST7iiaILOENAwYrzosEWJ4WTCnBsoyJcCY1Z6JJipyH3ICu91H1HOoqTZVDUEFV4NuVBacmAY0arDZUgatbvcVz6beF0NM575ymQ6DVnqzbVwo7_CEcC5yQ3D6wxzpcA25xHHFiSzDGPRJps_ZT_punBwkNGOphmBwnYbJsPLqqBwPrbxq9L8fNSBxs3UaVmHijVVgwqrrMACBWLIU4FU0er5IZxDxr0lnaCJGWSajnbHf4I1C9NmOD3mtr5FhieTW_WwKPh1LeeElPXcZzMCxbrGfxIr8vDD6wx-t5Md_dnkU9gSNUEiiqmCjzRBRlWV5mXKRJ8TWA_E-Hh4CB_tTlxycNzc5Y.aw3[..]; HttpOnly; Path=/; SameSite=Lax
+ session=.eJyVkUFOwzAQRe-SNUGxm8RJDoBEEaxAlCJkTeNJY5HYkT1tVRB3xw0NLbBiY_l9_T-eGb9HsKFWertxNUZV1NkauuhiVN_-yrV3jST7iiaILOENAwYrzosEWJ4WTCnBsoyJcCY1Z6JJipyH3ICu91H1HOoqTZVDUEFV4NuVBacmAY0arDZUgatbvcVz6beF0NM575ymQ6DVnqzbVwo7_CEcC5yQ3D6wxzpcA25xHHFiSzDGPRJps_ZT_punBwkNGOphmBwnYbJsPLqqBwPrbxq9L8fNSBxs3UaVmHijVVgwqrrMACBWLIU4FU0er5IZxDxr0lnaCJGWSajnbHf4I1C9NmOD3mtr5FhieTW_WwKPh1LeeElPXcZzMCxbrGfxIr8vDD6wx-t5Md_dnkU9gSNUEiiqmCjzRBRlWV5mXKRJ8TWA_E-Hh4CB_tTlxycNzc5Y.aw4Avg.wfAVWBYOX28DxVQa-ApzosMcQtE; HttpOnly; Path=/; SameSite=Lax
```

### 451-roles-last-admin

Arguments: `PUT /api/users/edc95aaa-d14a-47f6-b03a-25f434f77490/roles`

at header set-cookie, line 1, column 465, char 464: expected "…B_tTlxycNzc5Y.aw⟨3⟩", got "…B_tTlxycNzc5Y.aw⟨4⟩Avw.Vcx6yobfJNFG…"

header set-cookie:

```diff
- session=.eJyVkUFOwzAQRe-SNUGxm8RJDoBEEaxAlCJkTeNJY5HYkT1tVRB3xw0NLbBiY_l9_T-eGb9HsKFWertxNUZV1NkauuhiVN_-yrV3jST7iiaILOENAwYrzosEWJ4WTCnBsoyJcCY1Z6JJipyH3ICu91H1HOoqTZVDUEFV4NuVBacmAY0arDZUgatbvcVz6beF0NM575ymQ6DVnqzbVwo7_CEcC5yQ3D6wxzpcA25xHHFiSzDGPRJps_ZT_punBwkNGOphmBwnYbJsPLqqBwPrbxq9L8fNSBxs3UaVmHijVVgwqrrMACBWLIU4FU0er5IZxDxr0lnaCJGWSajnbHf4I1C9NmOD3mtr5FhieTW_WwKPh1LeeElPXcZzMCxbrGfxIr8vDD6wx-t5Md_dnkU9gSNUEiiqmCjzRBRlWV5mXKRJ8TWA_E-Hh4CB_tTlxycNzc5Y.aw3[..]; HttpOnly; Path=/; SameSite=Lax
+ session=.eJyVkUFOwzAQRe-SNUGxm8RJDoBEEaxAlCJkTeNJY5HYkT1tVRB3xw0NLbBiY_l9_T-eGb9HsKFWertxNUZV1NkauuhiVN_-yrV3jST7iiaILOENAwYrzosEWJ4WTCnBsoyJcCY1Z6JJipyH3ICu91H1HOoqTZVDUEFV4NuVBacmAY0arDZUgatbvcVz6beF0NM575ymQ6DVnqzbVwo7_CEcC5yQ3D6wxzpcA25xHHFiSzDGPRJps_ZT_punBwkNGOphmBwnYbJsPLqqBwPrbxq9L8fNSBxs3UaVmHijVVgwqrrMACBWLIU4FU0er5IZxDxr0lnaCJGWSajnbHf4I1C9NmOD3mtr5FhieTW_WwKPh1LeeElPXcZzMCxbrGfxIr8vDD6wx-t5Md_dnkU9gSNUEiiqmCjzRBRlWV5mXKRJ8TWA_E-Hh4CB_tTlxycNzc5Y.aw4Avw.Vcx6yobfJNFGr6ViHaYoLB4fHuo; HttpOnly; Path=/; SameSite=Lax
```

### 452-roles-set

Arguments: `PUT /api/users/40000000-0000-4000-8000-000000000001/roles`

at header set-cookie, line 1, column 465, char 464: expected "…B_tTlxycNzc5Y.aw⟨3⟩", got "…B_tTlxycNzc5Y.aw⟨4⟩Avw.Vcx6yobfJNFG…"

header set-cookie:

```diff
- session=.eJyVkUFOwzAQRe-SNUGxm8RJDoBEEaxAlCJkTeNJY5HYkT1tVRB3xw0NLbBiY_l9_T-eGb9HsKFWertxNUZV1NkauuhiVN_-yrV3jST7iiaILOENAwYrzosEWJ4WTCnBsoyJcCY1Z6JJipyH3ICu91H1HOoqTZVDUEFV4NuVBacmAY0arDZUgatbvcVz6beF0NM575ymQ6DVnqzbVwo7_CEcC5yQ3D6wxzpcA25xHHFiSzDGPRJps_ZT_punBwkNGOphmBwnYbJsPLqqBwPrbxq9L8fNSBxs3UaVmHijVVgwqrrMACBWLIU4FU0er5IZxDxr0lnaCJGWSajnbHf4I1C9NmOD3mtr5FhieTW_WwKPh1LeeElPXcZzMCxbrGfxIr8vDD6wx-t5Md_dnkU9gSNUEiiqmCjzRBRlWV5mXKRJ8TWA_E-Hh4CB_tTlxycNzc5Y.aw3[..]; HttpOnly; Path=/; SameSite=Lax
+ session=.eJyVkUFOwzAQRe-SNUGxm8RJDoBEEaxAlCJkTeNJY5HYkT1tVRB3xw0NLbBiY_l9_T-eGb9HsKFWertxNUZV1NkauuhiVN_-yrV3jST7iiaILOENAwYrzosEWJ4WTCnBsoyJcCY1Z6JJipyH3ICu91H1HOoqTZVDUEFV4NuVBacmAY0arDZUgatbvcVz6beF0NM575ymQ6DVnqzbVwo7_CEcC5yQ3D6wxzpcA25xHHFiSzDGPRJps_ZT_punBwkNGOphmBwnYbJsPLqqBwPrbxq9L8fNSBxs3UaVmHijVVgwqrrMACBWLIU4FU0er5IZxDxr0lnaCJGWSajnbHf4I1C9NmOD3mtr5FhieTW_WwKPh1LeeElPXcZzMCxbrGfxIr8vDD6wx-t5Md_dnkU9gSNUEiiqmCjzRBRlWV5mXKRJ8TWA_E-Hh4CB_tTlxycNzc5Y.aw4Avw.Vcx6yobfJNFGr6ViHaYoLB4fHuo; HttpOnly; Path=/; SameSite=Lax
```

### 453-roles-clear

Arguments: `PUT /api/users/40000000-0000-4000-8000-000000000005/roles`

at header set-cookie, line 1, column 465, char 464: expected "…D_anLj08Ot85Z.aw⟨3⟩", got "…D_anLj08Ot85Z.aw⟨4⟩Avw.5OdynuRTmO2h…"

header set-cookie:

```diff
- session=.eJyVkUFOwzAQRe-SNUGxm8RJDoBEEaxAlCJkTeNJY5HYkT1tVRB3xw0NLbBiY_l9_T-eGb9HsKFWertxNUZV1NkauuhiVN_-yrV3jST7iiaILOENAwYrzosEWJ4WTCnBsoyJcCY1Z6JJipyH3ICu91H1HOoqTZVDUEFV4NuVBacmAY0arDZUgatbvcVz6beF0NM575ymQ6DVnqzbVwo7_CEcC5yQ3D6wxzpcA25xHHFiSzDGPRJps_ZT_punBwkNGOphmBwnYbJsPLqqBwPrbxq9L8fNSBxs3UZVMfFGq7BgVHWZAUCsWApxKpo8XiUziHnWpLO0ESItk1DP2e7wR6B6bcYGvdfWyLHE8mp-twQeD6W88ZKeuoznYFi2WM_iRX5fGHxgj9fzYr67PYt6AkeoJFBUMVHmiSjKsrzMuEiT4msA-Z8ODwED_anLj08Ot85Z.aw3[..]; HttpOnly; Path=/; SameSite=Lax
+ session=.eJyVkUFOwzAQRe-SNUGxm8RJDoBEEaxAlCJkTeNJY5HYkT1tVRB3xw0NLbBiY_l9_T-eGb9HsKFWertxNUZV1NkauuhiVN_-yrV3jST7iiaILOENAwYrzosEWJ4WTCnBsoyJcCY1Z6JJipyH3ICu91H1HOoqTZVDUEFV4NuVBacmAY0arDZUgatbvcVz6beF0NM575ymQ6DVnqzbVwo7_CEcC5yQ3D6wxzpcA25xHHFiSzDGPRJps_ZT_punBwkNGOphmBwnYbJsPLqqBwPrbxq9L8fNSBxs3UZVMfFGq7BgVHWZAUCsWApxKpo8XiUziHnWpLO0ESItk1DP2e7wR6B6bcYGvdfWyLHE8mp-twQeD6W88ZKeuoznYFi2WM_iRX5fGHxgj9fzYr67PYt6AkeoJFBUMVHmiSjKsrzMuEiT4msA-Z8ODwED_anLj08Ot85Z.aw4Avw.5OdynuRTmO2haulk-xjnnLVNJx8; HttpOnly; Path=/; SameSite=Lax
```

### 454-roles-missing

Arguments: `PUT /api/users/40000000-0000-4000-8000-000000000999/roles`

at header set-cookie, line 1, column 465, char 464: expected "…D_anLj08Poc5a.aw⟨3⟩", got "…D_anLj08Poc5a.aw⟨4⟩AwA._vIHVHKL8l2W…"

header set-cookie:

```diff
- session=.eJyVkUFOwzAQRe-SNUGxm8RJDoBEEaxAlCJkTeNJY5HYkT1tVRB3xw0NLbBiY_l9_T-eGb9HsKFWertxNUZV1NkauuhiVN_-yrV3jST7iiaILOENAwYrzosEWJ4WTCnBsoyJcCY1Z6JJipyH3ICu91H1HOoqTZVDUEFV4NuVBacmAY0arDZUgatbvcVz6beF0NM575ymQ6DVnqzbVwo7_CEcC5yQ3D6wxzpcA25xHHFiSzDGPRJps_ZT_punBwkNGOphmBwnYbJsPLqqBwPrbxq9L8fNSBxs3UZVOfFGq7BgVHWZAUCsWApxKpo8XiUziHnWpLO0ESItk1DP2e7wR6B6bcYGvdfWyLHE8mp-twQeD6W88ZKeuoznYFi2WM_iRX5fGHxgj9fzYr67PYt6AkeoJFBUMVHmiSjKsrzMuEiT4msA-Z8ODwED_anLj08Poc5a.aw3[..]; HttpOnly; Path=/; SameSite=Lax
+ session=.eJyVkUFOwzAQRe-SNUGxm8RJDoBEEaxAlCJkTeNJY5HYkT1tVRB3xw0NLbBiY_l9_T-eGb9HsKFWertxNUZV1NkauuhiVN_-yrV3jST7iiaILOENAwYrzosEWJ4WTCnBsoyJcCY1Z6JJipyH3ICu91H1HOoqTZVDUEFV4NuVBacmAY0arDZUgatbvcVz6beF0NM575ymQ6DVnqzbVwo7_CEcC5yQ3D6wxzpcA25xHHFiSzDGPRJps_ZT_punBwkNGOphmBwnYbJsPLqqBwPrbxq9L8fNSBxs3UZVOfFGq7BgVHWZAUCsWApxKpo8XiUziHnWpLO0ESItk1DP2e7wR6B6bcYGvdfWyLHE8mp-twQeD6W88ZKeuoznYFi2WM_iRX5fGHxgj9fzYr67PYt6AkeoJFBUMVHmiSjKsrzMuEiT4msA-Z8ODwED_anLj08Poc5a.aw4AwA._vIHVHKL8l2WsbVjDJTaLd2Ny_w; HttpOnly; Path=/; SameSite=Lax
```

at body, line 23, column 97, char 1402: expected "…jMjE3ZjA4NjIi.aw⟨3⟩", got "…jMjE3ZjA4NjIi.aw⟨4⟩AwA.wI2Bn8hceonN…"

body:

```diff
  ⋮
      <link href="/static/css/hookwise-console.css?v=5eb33b94e179" rel="stylesheet">
      <meta name="hookwise-logo-url" content="/static/img/logo.png?v=6bac096cb166">
      <meta name="hookwise-ticket-url-template" content="http://127.0.0.1:38923/v4_6_release/services/system_io/Service/fv_sr100_request.rails?service_recid={ticket_id}">
-     <meta name="csrf-token" content="IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw3[..]">
+     <meta name="csrf-token" content="IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw4AwA.wI2Bn8hceonNfjHlDeORSRoQi8Q">
      <meta name="hw-account" content="[..]">
      
      <meta name="hw-perms" content="audit:read dashboard:read endpoint:archive endpoint:read endpoint:test endpoint:write history:delete history:read history:retry secret:reveal secret:rotate settings:read settings:write tenantmap:read tenantmap:write user:manage user:read">
  ⋮
  </head>
  
  <body class="" hx-boost="true"
-     hx-headers='{"X-CSRFToken": "IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw3[..]"}'>
+     hx-headers='{"X-CSRFToken": "IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw4AwA.wI2Bn8hceonNfjHlDeORSRoQi8Q"}'>
      
      
  <svg xmlns="http://www.w3.org/2000/svg" class="hw-sprite" aria-hidden="true" focusable="false">
  ⋮
                  </a>
                  
                  <form action="/logout" method="POST" hx-boost="false" style="display: contents">
-                     <input type="hidden" name="csrf_token" value="IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw3[..]">
+                     <input type="hidden" name="csrf_token" value="IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw4AwA.wI2Bn8hceonNfjHlDeORSRoQi8Q">
                      <button type="submit" class="nav-link nav-logout">
                          
  <svg class="nav-icon" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true" focusable="false">
  ⋮
```

### 455-roles-duplicates

Arguments: `PUT /api/users/40000000-0000-4000-8000-000000000005/roles`

at header set-cookie, line 1, column 465, char 464: expected "…D_anLj08Poc5a.aw⟨3⟩", got "…D_anLj08Poc5a.aw⟨4⟩AwA._vIHVHKL8l2W…"

header set-cookie:

```diff
- session=.eJyVkUFOwzAQRe-SNUGxm8RJDoBEEaxAlCJkTeNJY5HYkT1tVRB3xw0NLbBiY_l9_T-eGb9HsKFWertxNUZV1NkauuhiVN_-yrV3jST7iiaILOENAwYrzosEWJ4WTCnBsoyJcCY1Z6JJipyH3ICu91H1HOoqTZVDUEFV4NuVBacmAY0arDZUgatbvcVz6beF0NM575ymQ6DVnqzbVwo7_CEcC5yQ3D6wxzpcA25xHHFiSzDGPRJps_ZT_punBwkNGOphmBwnYbJsPLqqBwPrbxq9L8fNSBxs3UZVOfFGq7BgVHWZAUCsWApxKpo8XiUziHnWpLO0ESItk1DP2e7wR6B6bcYGvdfWyLHE8mp-twQeD6W88ZKeuoznYFi2WM_iRX5fGHxgj9fzYr67PYt6AkeoJFBUMVHmiSjKsrzMuEiT4msA-Z8ODwED_anLj08Poc5a.aw3[..]; HttpOnly; Path=/; SameSite=Lax
+ session=.eJyVkUFOwzAQRe-SNUGxm8RJDoBEEaxAlCJkTeNJY5HYkT1tVRB3xw0NLbBiY_l9_T-eGb9HsKFWertxNUZV1NkauuhiVN_-yrV3jST7iiaILOENAwYrzosEWJ4WTCnBsoyJcCY1Z6JJipyH3ICu91H1HOoqTZVDUEFV4NuVBacmAY0arDZUgatbvcVz6beF0NM575ymQ6DVnqzbVwo7_CEcC5yQ3D6wxzpcA25xHHFiSzDGPRJps_ZT_punBwkNGOphmBwnYbJsPLqqBwPrbxq9L8fNSBxs3UZVOfFGq7BgVHWZAUCsWApxKpo8XiUziHnWpLO0ESItk1DP2e7wR6B6bcYGvdfWyLHE8mp-twQeD6W88ZKeuoznYFi2WM_iRX5fGHxgj9fzYr67PYt6AkeoJFBUMVHmiSjKsrzMuEiT4msA-Z8ODwED_anLj08Poc5a.aw4AwA._vIHVHKL8l2WsbVjDJTaLd2Ny_w; HttpOnly; Path=/; SameSite=Lax
```

### 456-roles-admin-keeps-manage

Arguments: `PUT /api/users/edc95aaa-d14a-47f6-b03a-25f434f77490/roles`

at header set-cookie, line 1, column 467, char 466: expected "…E8pPz4BvRLOgg.aw⟨3⟩", got "…E8pPz4BvRLOgg.aw⟨4⟩AwQ.hILztEOpk9BQ…"

header set-cookie:

```diff
- session=.eJyVkUFOwzAQRe-SNUG2m8RJDoBEEaxAlCIUTeNJY5HYkT1tVRB3xw0NLbBiY_k_zR__Gb9HsKG28nbjaozKqLM1dNHFSN_-4tq7piL7iiZAzkTDgcNKiJwBz5KcKyV5mnIZTlYLLhuWZyL4BnS9j8rn0FdpKh2CClSBb1cWnJoAGjVYbagEV7d6i-fodwmhp3O9c5oOhlZ7sm5fKuzwBzg2OEly-6A91uEa5BbHESdtCUa7RyJt1n7yf-vpQUIDhnoYpooTmEo2Hl3Zg4H1txprX46bqXCwdRuVnE1go1XYMKq6SAEgVjyBOJFNFq_YDGKRNsksaaRMChYaOtsdPglUr82Y0HttTTW2WF7N75Yg4qGobnxFT10qMjA8Xaxn8SK7zw0-8MfreT7f3Z5ZPYEjVBVQCCWLjMm8KIrLVMiE5V8TVP9JeDAY6E8pPz4BvRLOgg.aw3[..]; HttpOnly; Path=/; SameSite=Lax
+ session=.eJyVkUFOwzAQRe-SNUG2m8RJDoBEEaxAlCIUTeNJY5HYkT1tVRB3xw0NLbBiY_k_zR__Gb9HsKG28nbjaozKqLM1dNHFSN_-4tq7piL7iiZAzkTDgcNKiJwBz5KcKyV5mnIZTlYLLhuWZyL4BnS9j8rn0FdpKh2CClSBb1cWnJoAGjVYbagEV7d6i-fodwmhp3O9c5oOhlZ7sm5fKuzwBzg2OEly-6A91uEa5BbHESdtCUa7RyJt1n7yf-vpQUIDhnoYpooTmEo2Hl3Zg4H1txprX46bqXCwdRuVnE1go1XYMKq6SAEgVjyBOJFNFq_YDGKRNsksaaRMChYaOtsdPglUr82Y0HttTTW2WF7N75Yg4qGobnxFT10qMjA8Xaxn8SK7zw0-8MfreT7f3Z5ZPYEjVBVQCCWLjMm8KIrLVMiE5V8TVP9JeDAY6E8pPz4BvRLOgg.aw4AwQ.hILztEOpk9BQwQhqdd4PLU0KC0c; HttpOnly; Path=/; SameSite=Lax
```

### 460-override-local

Arguments: `PUT /api/users/40000000-0000-4000-8000-000000000001/authorization-override`

at header set-cookie, line 1, column 467, char 466: expected "…E8pPz4BvfzOgw.aw⟨3⟩", got "…E8pPz4BvfzOgw.aw⟨4⟩AwQ.xN7hnYY8It2o…"

header set-cookie:

```diff
- session=.eJyVkUFOwzAQRe-SNUGxm8RJDoBEEaxAlCJkTeNJY5HYkT1tVRB3xw0NLbBiY_k_zR__Gb9HsKFWertxNUZV1NkauuhipG9_ce1dI8m-ogmQJbxhwGDFeZEAy9OCKSVYljERzqTmTDRJkfPgG9D1PqqeQ1-lqXIIKlAFvl1ZcGoCaNRgtaEKXN3qLZ6j3yWEns71zmk6GFrtybp9pbDDH-DY4CTJ7YP2WIdrkFscR5y0JRjtHom0WfvJ_62nBwkNGOphmCpOYCrZeHRVDwbW32qsfTluRuJg6zaqGJvARquwYVR1mQFArFgKcSqaPF4lM4h51qSztBEiLZPQ0Nnu8Emgem3GhN5ra-TYYnk1v1sCj4dS3nhJT13GczAsW6xn8SK_Lww-sMfreTHf3Z5ZPYEjVBIohBJlnoiiLMvLjIs0Kb4mkP9JeDAY6E8pPz4BvfzOgw.aw3[..]; HttpOnly; Path=/; SameSite=Lax
+ session=.eJyVkUFOwzAQRe-SNUGxm8RJDoBEEaxAlCJkTeNJY5HYkT1tVRB3xw0NLbBiY_k_zR__Gb9HsKFWertxNUZV1NkauuhipG9_ce1dI8m-ogmQJbxhwGDFeZEAy9OCKSVYljERzqTmTDRJkfPgG9D1PqqeQ1-lqXIIKlAFvl1ZcGoCaNRgtaEKXN3qLZ6j3yWEns71zmk6GFrtybp9pbDDH-DY4CTJ7YP2WIdrkFscR5y0JRjtHom0WfvJ_62nBwkNGOphmCpOYCrZeHRVDwbW32qsfTluRuJg6zaqGJvARquwYVR1mQFArFgKcSqaPF4lM4h51qSztBEiLZPQ0Nnu8Emgem3GhN5ra-TYYnk1v1sCj4dS3nhJT13GczAsW6xn8SK_Lww-sMfreTHf3Z5ZPYEjVBIohBJlnoiiLMvLjIs0Kb4mkP9JeDAY6E8pPz4BvfzOgw.aw4AwQ.xN7hnYY8It2oSbyknMpJB0IpeqA; HttpOnly; Path=/; SameSite=Lax
```

### 461-override-not-bool

Arguments: `PUT /api/users/40000000-0000-4000-8000-000000000002/authorization-override`

at header set-cookie, line 1, column 467, char 466: expected "…E8pPz4BvfzOgw.aw⟨3⟩", got "…E8pPz4BvfzOgw.aw⟨4⟩Awg.j0JhUf4FdmgM…"

header set-cookie:

```diff
- session=.eJyVkUFOwzAQRe-SNUGxm8RJDoBEEaxAlCJkTeNJY5HYkT1tVRB3xw0NLbBiY_k_zR__Gb9HsKFWertxNUZV1NkauuhipG9_ce1dI8m-ogmQJbxhwGDFeZEAy9OCKSVYljERzqTmTDRJkfPgG9D1PqqeQ1-lqXIIKlAFvl1ZcGoCaNRgtaEKXN3qLZ6j3yWEns71zmk6GFrtybp9pbDDH-DY4CTJ7YP2WIdrkFscR5y0JRjtHom0WfvJ_62nBwkNGOphmCpOYCrZeHRVDwbW32qsfTluRuJg6zaqGJvARquwYVR1mQFArFgKcSqaPF4lM4h51qSztBEiLZPQ0Nnu8Emgem3GhN5ra-TYYnk1v1sCj4dS3nhJT13GczAsW6xn8SK_Lww-sMfreTHf3Z5ZPYEjVBIohBJlnoiiLMvLjIs0Kb4mkP9JeDAY6E8pPz4BvfzOgw.aw3[..]; HttpOnly; Path=/; SameSite=Lax
+ session=.eJyVkUFOwzAQRe-SNUGxm8RJDoBEEaxAlCJkTeNJY5HYkT1tVRB3xw0NLbBiY_k_zR__Gb9HsKFWertxNUZV1NkauuhipG9_ce1dI8m-ogmQJbxhwGDFeZEAy9OCKSVYljERzqTmTDRJkfPgG9D1PqqeQ1-lqXIIKlAFvl1ZcGoCaNRgtaEKXN3qLZ6j3yWEns71zmk6GFrtybp9pbDDH-DY4CTJ7YP2WIdrkFscR5y0JRjtHom0WfvJ_62nBwkNGOphmCpOYCrZeHRVDwbW32qsfTluRuJg6zaqGJvARquwYVR1mQFArFgKcSqaPF4lM4h51qSztBEiLZPQ0Nnu8Emgem3GhN5ra-TYYnk1v1sCj4dS3nhJT13GczAsW6xn8SK_Lww-sMfreTHf3Z5ZPYEjVBIohBJlnoiiLMvLjIs0Kb4mkP9JeDAY6E8pPz4BvfzOgw.aw4Awg.j0JhUf4FdmgMqhV-KGOApm7sMoA; HttpOnly; Path=/; SameSite=Lax
```

### 462-override-bad-role

Arguments: `PUT /api/users/40000000-0000-4000-8000-000000000002/authorization-override`

at header set-cookie, line 1, column 467, char 466: expected "…E8pPz4BvfzOgw.aw⟨3⟩", got "…E8pPz4BvfzOgw.aw⟨4⟩Awg.j0JhUf4FdmgM…"

header set-cookie:

```diff
- session=.eJyVkUFOwzAQRe-SNUGxm8RJDoBEEaxAlCJkTeNJY5HYkT1tVRB3xw0NLbBiY_k_zR__Gb9HsKFWertxNUZV1NkauuhipG9_ce1dI8m-ogmQJbxhwGDFeZEAy9OCKSVYljERzqTmTDRJkfPgG9D1PqqeQ1-lqXIIKlAFvl1ZcGoCaNRgtaEKXN3qLZ6j3yWEns71zmk6GFrtybp9pbDDH-DY4CTJ7YP2WIdrkFscR5y0JRjtHom0WfvJ_62nBwkNGOphmCpOYCrZeHRVDwbW32qsfTluRuJg6zaqGJvARquwYVR1mQFArFgKcSqaPF4lM4h51qSztBEiLZPQ0Nnu8Emgem3GhN5ra-TYYnk1v1sCj4dS3nhJT13GczAsW6xn8SK_Lww-sMfreTHf3Z5ZPYEjVBIohBJlnoiiLMvLjIs0Kb4mkP9JeDAY6E8pPz4BvfzOgw.aw3[..]; HttpOnly; Path=/; SameSite=Lax
+ session=.eJyVkUFOwzAQRe-SNUGxm8RJDoBEEaxAlCJkTeNJY5HYkT1tVRB3xw0NLbBiY_k_zR__Gb9HsKFWertxNUZV1NkauuhipG9_ce1dI8m-ogmQJbxhwGDFeZEAy9OCKSVYljERzqTmTDRJkfPgG9D1PqqeQ1-lqXIIKlAFvl1ZcGoCaNRgtaEKXN3qLZ6j3yWEns71zmk6GFrtybp9pbDDH-DY4CTJ7YP2WIdrkFscR5y0JRjtHom0WfvJ_62nBwkNGOphmCpOYCrZeHRVDwbW32qsfTluRuJg6zaqGJvARquwYVR1mQFArFgKcSqaPF4lM4h51qSztBEiLZPQ0Nnu8Emgem3GhN5ra-TYYnk1v1sCj4dS3nhJT13GczAsW6xn8SK_Lww-sMfreTHf3Z5ZPYEjVBIohBJlnoiiLMvLjIs0Kb4mkP9JeDAY6E8pPz4BvfzOgw.aw4Awg.j0JhUf4FdmgMqhV-KGOApm7sMoA; HttpOnly; Path=/; SameSite=Lax
```

### 463-override-unknown-inactive

Arguments: `PUT /api/users/40000000-0000-4000-8000-000000000002/authorization-override`

at header set-cookie, line 1, column 467, char 466: expected "…E8pPz4BvfzOgw.aw⟨3⟩", got "…E8pPz4BvfzOgw.aw⟨4⟩Aww.V8jOD6bnBUyq…"

header set-cookie:

```diff
- session=.eJyVkUFOwzAQRe-SNUGxm8RJDoBEEaxAlCJkTeNJY5HYkT1tVRB3xw0NLbBiY_k_zR__Gb9HsKFWertxNUZV1NkauuhipG9_ce1dI8m-ogmQJbxhwGDFeZEAy9OCKSVYljERzqTmTDRJkfPgG9D1PqqeQ1-lqXIIKlAFvl1ZcGoCaNRgtaEKXN3qLZ6j3yWEns71zmk6GFrtybp9pbDDH-DY4CTJ7YP2WIdrkFscR5y0JRjtHom0WfvJ_62nBwkNGOphmCpOYCrZeHRVDwbW32qsfTluRuJg6zaqGJvARquwYVR1mQFArFgKcSqaPF4lM4h51qSztBEiLZPQ0Nnu8Emgem3GhN5ra-TYYnk1v1sCj4dS3nhJT13GczAsW6xn8SK_Lww-sMfreTHf3Z5ZPYEjVBIohBJlnoiiLMvLjIs0Kb4mkP9JeDAY6E8pPz4BvfzOgw.aw3[..]; HttpOnly; Path=/; SameSite=Lax
+ session=.eJyVkUFOwzAQRe-SNUGxm8RJDoBEEaxAlCJkTeNJY5HYkT1tVRB3xw0NLbBiY_k_zR__Gb9HsKFWertxNUZV1NkauuhipG9_ce1dI8m-ogmQJbxhwGDFeZEAy9OCKSVYljERzqTmTDRJkfPgG9D1PqqeQ1-lqXIIKlAFvl1ZcGoCaNRgtaEKXN3qLZ6j3yWEns71zmk6GFrtybp9pbDDH-DY4CTJ7YP2WIdrkFscR5y0JRjtHom0WfvJ_62nBwkNGOphmCpOYCrZeHRVDwbW32qsfTluRuJg6zaqGJvARquwYVR1mQFArFgKcSqaPF4lM4h51qSztBEiLZPQ0Nnu8Emgem3GhN5ra-TYYnk1v1sCj4dS3nhJT13GczAsW6xn8SK_Lww-sMfreTHf3Z5ZPYEjVBIohBJlnoiiLMvLjIs0Kb4mkP9JeDAY6E8pPz4BvfzOgw.aw4Aww.V8jOD6bnBUyqZnC-uEGpnqLa9qI; HttpOnly; Path=/; SameSite=Lax
```

### 464-override-on

Arguments: `PUT /api/users/40000000-0000-4000-8000-000000000002/authorization-override`

at header set-cookie, line 1, column 467, char 466: expected "…E8pPz4BvfzOgw.aw⟨3⟩", got "…E8pPz4BvfzOgw.aw⟨4⟩Aww.V8jOD6bnBUyq…"

header set-cookie:

```diff
- session=.eJyVkUFOwzAQRe-SNUGxm8RJDoBEEaxAlCJkTeNJY5HYkT1tVRB3xw0NLbBiY_k_zR__Gb9HsKFWertxNUZV1NkauuhipG9_ce1dI8m-ogmQJbxhwGDFeZEAy9OCKSVYljERzqTmTDRJkfPgG9D1PqqeQ1-lqXIIKlAFvl1ZcGoCaNRgtaEKXN3qLZ6j3yWEns71zmk6GFrtybp9pbDDH-DY4CTJ7YP2WIdrkFscR5y0JRjtHom0WfvJ_62nBwkNGOphmCpOYCrZeHRVDwbW32qsfTluRuJg6zaqGJvARquwYVR1mQFArFgKcSqaPF4lM4h51qSztBEiLZPQ0Nnu8Emgem3GhN5ra-TYYnk1v1sCj4dS3nhJT13GczAsW6xn8SK_Lww-sMfreTHf3Z5ZPYEjVBIohBJlnoiiLMvLjIs0Kb4mkP9JeDAY6E8pPz4BvfzOgw.aw3[..]; HttpOnly; Path=/; SameSite=Lax
+ session=.eJyVkUFOwzAQRe-SNUGxm8RJDoBEEaxAlCJkTeNJY5HYkT1tVRB3xw0NLbBiY_k_zR__Gb9HsKFWertxNUZV1NkauuhipG9_ce1dI8m-ogmQJbxhwGDFeZEAy9OCKSVYljERzqTmTDRJkfPgG9D1PqqeQ1-lqXIIKlAFvl1ZcGoCaNRgtaEKXN3qLZ6j3yWEns71zmk6GFrtybp9pbDDH-DY4CTJ7YP2WIdrkFscR5y0JRjtHom0WfvJ_62nBwkNGOphmCpOYCrZeHRVDwbW32qsfTluRuJg6zaqGJvARquwYVR1mQFArFgKcSqaPF4lM4h51qSztBEiLZPQ0Nnu8Emgem3GhN5ra-TYYnk1v1sCj4dS3nhJT13GczAsW6xn8SK_Lww-sMfreTHf3Z5ZPYEjVBIohBJlnoiiLMvLjIs0Kb4mkP9JeDAY6E8pPz4BvfzOgw.aw4Aww.V8jOD6bnBUyqZnC-uEGpnqLa9qI; HttpOnly; Path=/; SameSite=Lax
```

### 465-override-off

Arguments: `PUT /api/users/40000000-0000-4000-8000-000000000002/authorization-override`

at header set-cookie, line 1, column 467, char 466: expected "…E8pPz4BvubOhA.aw⟨3⟩", got "…E8pPz4BvubOhA.aw⟨4⟩Aww.A9yv2f83HeIe…"

header set-cookie:

```diff
- session=.eJyVkUFOwzAQRe-SNUGxm8RJDoBEEaxAlCJkTeNJY5HYkT1tVRB3xw0NLbBiY_k_zR__Gb9HsKFWertxNUZV1NkauuhipG9_ce1dI8m-ogmQJbxhwGDFeZEAy9OCKSVYljERzqTmTDRJkfPgG9D1PqqeQ1-lqXIIKlAFvl1ZcGoCaNRgtaEKXN3qLZ6j3yWEns71zmk6GFrtybp9pbDDH-DY4CTJ7YP2WIdrkFscR5y0JRjtHom0WfvJ_62nBwkNGOphmCpOYCrZeHRVDwbW32qsfTluRuJg6zaqGJ_ARquwYVR1mQFArFgKcSqaPF4lM4h51qSztBEiLZPQ0Nnu8Emgem3GhN5ra-TYYnk1v1sCj4dS3nhJT13GczAsW6xn8SK_Lww-sMfreTHf3Z5ZPYEjVBIohBJlnoiiLMvLjIs0Kb4mkP9JeDAY6E8pPz4BvubOhA.aw3[..]; HttpOnly; Path=/; SameSite=Lax
+ session=.eJyVkUFOwzAQRe-SNUGxm8RJDoBEEaxAlCJkTeNJY5HYkT1tVRB3xw0NLbBiY_k_zR__Gb9HsKFWertxNUZV1NkauuhipG9_ce1dI8m-ogmQJbxhwGDFeZEAy9OCKSVYljERzqTmTDRJkfPgG9D1PqqeQ1-lqXIIKlAFvl1ZcGoCaNRgtaEKXN3qLZ6j3yWEns71zmk6GFrtybp9pbDDH-DY4CTJ7YP2WIdrkFscR5y0JRjtHom0WfvJ_62nBwkNGOphmCpOYCrZeHRVDwbW32qsfTluRuJg6zaqGJ_ARquwYVR1mQFArFgKcSqaPF4lM4h51qSztBEiLZPQ0Nnu8Emgem3GhN5ra-TYYnk1v1sCj4dS3nhJT13GczAsW6xn8SK_Lww-sMfreTHf3Z5ZPYEjVBIohBJlnoiiLMvLjIs0Kb4mkP9JeDAY6E8pPz4BvubOhA.aw4Aww.A9yv2f83HeIe2e5aMmYPJW511Ms; HttpOnly; Path=/; SameSite=Lax
```

### 466-users-list-after-override

Arguments: `GET /api/users`

at header set-cookie, line 1, column 467, char 466: expected "…T-l_PgEv9DOhQ.aw⟨3⟩", got "…T-l_PgEv9DOhQ.aw⟨4⟩AxA.DTtxweRBlooV…"

header set-cookie:

```diff
- session=.eJyVkU1OwzAQhe-SNUGx8-MkB0CiCFYgShGKpvGksUjsyJ60Koi744aGFlixsfw-zRu_Gb8HMFJbOTPaGoMy6EwNXXAx0be_uHa2qci8ovaQRbxhwGDNeR4By5KcSSlYmjLhz6jmTDRRnnHvG9D2LiiffV-pqLQI0lMJrl0bsHIGqOVglKYSbN2qLZ6j3yWEjs71zio6GFrlyNh9KbHDH-DY4CTJ7r12WPurl1ucRpy1IZjsDomU3rjZ_63nBwk1aOphmCtOYC4ZHdqyBw2bbzXVvhw3U-Fg6jYoWTyDUUm_YZR1kQJAKFkCYSKaLFxHMYQ8bZI4aYRIisg3tKY7fBLIXukpoXPK6Gpqsbpa3K2Ah0NR3biKnrqUZ6BZutzE4TK7zzU-sMfrRb7Y3Z5ZHYEllBWQDyWKLBJ5URSXKRdJlH9NUP0n4cGgoT-l_PgEv9DOhQ.aw3[..]; HttpOnly; Path=/; SameSite=Lax
+ session=.eJyVkU1OwzAQhe-SNUGx8-MkB0CiCFYgShGKpvGksUjsyJ60Koi744aGFlixsfw-zRu_Gb8HMFJbOTPaGoMy6EwNXXAx0be_uHa2qci8ovaQRbxhwGDNeR4By5KcSSlYmjLhz6jmTDRRnnHvG9D2LiiffV-pqLQI0lMJrl0bsHIGqOVglKYSbN2qLZ6j3yWEjs71zio6GFrlyNh9KbHDH-DY4CTJ7r12WPurl1ucRpy1IZjsDomU3rjZ_63nBwk1aOphmCtOYC4ZHdqyBw2bbzXVvhw3U-Fg6jYoWTyDUUm_YZR1kQJAKFkCYSKaLFxHMYQ8bZI4aYRIisg3tKY7fBLIXukpoXPK6Gpqsbpa3K2Ah0NR3biKnrqUZ6BZutzE4TK7zzU-sMfrRb7Y3Z5ZHYEllBWQDyWKLBJ5URSXKRdJlH9NUP0n4cGgoT-l_PgEv9DOhQ.aw4AxA.DTtxweRBlooVNUfr2QQytOJC5Lw; HttpOnly; Path=/; SameSite=Lax
```

### 467-override-missing

Arguments: `PUT /api/users/40000000-0000-4000-8000-000000000999/authorization-override`

at header set-cookie, line 1, column 467, char 466: expected "…T-l_PgEv9DOhQ.aw⟨3⟩", got "…T-l_PgEv9DOhQ.aw⟨4⟩AxA.DTtxweRBlooV…"

header set-cookie:

```diff
- session=.eJyVkU1OwzAQhe-SNUGx8-MkB0CiCFYgShGKpvGksUjsyJ60Koi744aGFlixsfw-zRu_Gb8HMFJbOTPaGoMy6EwNXXAx0be_uHa2qci8ovaQRbxhwGDNeR4By5KcSSlYmjLhz6jmTDRRnnHvG9D2LiiffV-pqLQI0lMJrl0bsHIGqOVglKYSbN2qLZ6j3yWEjs71zio6GFrlyNh9KbHDH-DY4CTJ7r12WPurl1ucRpy1IZjsDomU3rjZ_63nBwk1aOphmCtOYC4ZHdqyBw2bbzXVvhw3U-Fg6jYoWTyDUUm_YZR1kQJAKFkCYSKaLFxHMYQ8bZI4aYRIisg3tKY7fBLIXukpoXPK6Gpqsbpa3K2Ah0NR3biKnrqUZ6BZutzE4TK7zzU-sMfrRb7Y3Z5ZHYEllBWQDyWKLBJ5URSXKRdJlH9NUP0n4cGgoT-l_PgEv9DOhQ.aw3[..]; HttpOnly; Path=/; SameSite=Lax
+ session=.eJyVkU1OwzAQhe-SNUGx8-MkB0CiCFYgShGKpvGksUjsyJ60Koi744aGFlixsfw-zRu_Gb8HMFJbOTPaGoMy6EwNXXAx0be_uHa2qci8ovaQRbxhwGDNeR4By5KcSSlYmjLhz6jmTDRRnnHvG9D2LiiffV-pqLQI0lMJrl0bsHIGqOVglKYSbN2qLZ6j3yWEjs71zio6GFrlyNh9KbHDH-DY4CTJ7r12WPurl1ucRpy1IZjsDomU3rjZ_63nBwk1aOphmCtOYC4ZHdqyBw2bbzXVvhw3U-Fg6jYoWTyDUUm_YZR1kQJAKFkCYSKaLFxHMYQ8bZI4aYRIisg3tKY7fBLIXukpoXPK6Gpqsbpa3K2Ah0NR3biKnrqUZ6BZutzE4TK7zzU-sMfrRb7Y3Z5ZHYEllBWQDyWKLBJ5URSXKRdJlH9NUP0n4cGgoT-l_PgEv9DOhQ.aw4AxA.DTtxweRBlooVNUfr2QQytOJC5Lw; HttpOnly; Path=/; SameSite=Lax
```

at body, line 23, column 97, char 1402: expected "…jMjE3ZjA4NjIi.aw⟨3⟩", got "…jMjE3ZjA4NjIi.aw⟨4⟩AxA.9eS8Bfqv6YeR…"

body:

```diff
  ⋮
      <link href="/static/css/hookwise-console.css?v=5eb33b94e179" rel="stylesheet">
      <meta name="hookwise-logo-url" content="/static/img/logo.png?v=6bac096cb166">
      <meta name="hookwise-ticket-url-template" content="http://127.0.0.1:38923/v4_6_release/services/system_io/Service/fv_sr100_request.rails?service_recid={ticket_id}">
-     <meta name="csrf-token" content="IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw3[..]">
+     <meta name="csrf-token" content="IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw4AxA.9eS8Bfqv6YeRihJYAQUwZBdLA-U">
      <meta name="hw-account" content="[..]">
      
      <meta name="hw-perms" content="audit:read dashboard:read endpoint:archive endpoint:read endpoint:test endpoint:write history:delete history:read history:retry secret:reveal secret:rotate settings:read settings:write tenantmap:read tenantmap:write user:manage user:read">
  ⋮
  </head>
  
  <body class="" hx-boost="true"
-     hx-headers='{"X-CSRFToken": "IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw3[..]"}'>
+     hx-headers='{"X-CSRFToken": "IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw4AxA.9eS8Bfqv6YeRihJYAQUwZBdLA-U"}'>
      
      
  <svg xmlns="http://www.w3.org/2000/svg" class="hw-sprite" aria-hidden="true" focusable="false">
  ⋮
                  </a>
                  
                  <form action="/logout" method="POST" hx-boost="false" style="display: contents">
-                     <input type="hidden" name="csrf_token" value="IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw3[..]">
+                     <input type="hidden" name="csrf_token" value="IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw4AxA.9eS8Bfqv6YeRihJYAQUwZBdLA-U">
                      <button type="submit" class="nav-link nav-logout">
                          
  <svg class="nav-icon" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true" focusable="false">
  ⋮
```

### 468-entra-binding-reset

Arguments: `DELETE /api/users/40000000-0000-4000-8000-000000000002/entra-binding`

at header set-cookie, line 1, column 467, char 466: expected "…T-l_PgEv9DOhQ.aw⟨3⟩", got "…T-l_PgEv9DOhQ.aw⟨4⟩AxQ.fU6UdO9ycHhQ…"

header set-cookie:

```diff
- session=.eJyVkU1OwzAQhe-SNUGx8-MkB0CiCFYgShGKpvGksUjsyJ60Koi744aGFlixsfw-zRu_Gb8HMFJbOTPaGoMy6EwNXXAx0be_uHa2qci8ovaQRbxhwGDNeR4By5KcSSlYmjLhz6jmTDRRnnHvG9D2LiiffV-pqLQI0lMJrl0bsHIGqOVglKYSbN2qLZ6j3yWEjs71zio6GFrlyNh9KbHDH-DY4CTJ7r12WPurl1ucRpy1IZjsDomU3rjZ_63nBwk1aOphmCtOYC4ZHdqyBw2bbzXVvhw3U-Fg6jYoWTyDUUm_YZR1kQJAKFkCYSKaLFxHMYQ8bZI4aYRIisg3tKY7fBLIXukpoXPK6Gpqsbpa3K2Ah0NR3biKnrqUZ6BZutzE4TK7zzU-sMfrRb7Y3Z5ZHYEllBWQDyWKLBJ5URSXKRdJlH9NUP0n4cGgoT-l_PgEv9DOhQ.aw3[..]; HttpOnly; Path=/; SameSite=Lax
+ session=.eJyVkU1OwzAQhe-SNUGx8-MkB0CiCFYgShGKpvGksUjsyJ60Koi744aGFlixsfw-zRu_Gb8HMFJbOTPaGoMy6EwNXXAx0be_uHa2qci8ovaQRbxhwGDNeR4By5KcSSlYmjLhz6jmTDRRnnHvG9D2LiiffV-pqLQI0lMJrl0bsHIGqOVglKYSbN2qLZ6j3yWEjs71zio6GFrlyNh9KbHDH-DY4CTJ7r12WPurl1ucRpy1IZjsDomU3rjZ_63nBwk1aOphmCtOYC4ZHdqyBw2bbzXVvhw3U-Fg6jYoWTyDUUm_YZR1kQJAKFkCYSKaLFxHMYQ8bZI4aYRIisg3tKY7fBLIXukpoXPK6Gpqsbpa3K2Ah0NR3biKnrqUZ6BZutzE4TK7zzU-sMfrRb7Y3Z5ZHYEllBWQDyWKLBJ5URSXKRdJlH9NUP0n4cGgoT-l_PgEv9DOhQ.aw4AxQ.fU6UdO9ycHhQbRnzlLW79t3sBpE; HttpOnly; Path=/; SameSite=Lax
```

### 469-entra-binding-missing

Arguments: `DELETE /api/users/40000000-0000-4000-8000-000000000999/entra-binding`

at header set-cookie, line 1, column 467, char 466: expected "…J9SfnwCwLrOhg.aw⟨3⟩", got "…J9SfnwCwLrOhg.aw⟨4⟩AxQ.nNT-pOpEs5hz…"

header set-cookie:

```diff
- session=.eJyVkUFOwzAQRe-SNUGxm8RJDoBEEaxAlCJkTeNJY5HYkT1tVRB3xw0NLbBiY_k_zR__Gb9HsKFWertxNUZV1NkauuhipG9_ce1dI8m-ogmQJbxhwGDFeZEAy9OCKSVYljERzqTmTDRJkfPgG9D1PqqeQ1-lqXIIKlAFvl1ZcGoCaNRgtaEKXN3qLZ6j3yWEns71zmk6GFrtybp9pbDDH-DY4CTJ7YP2WIdrkFscR5y0JRjtHom0WfvJ_62nBwkNGOphmCpOYCrZeHRVDwbW32qsfTluRuJg6zaqWDqBjVZhw6jqMgOAWLEU4lQ0ebxKZhDzrElnaSNEWiahobPd4ZNA9dqMCb3X1sixxfJqfrcEHg-lvPGSnrqM52BYtljP4kV-Xxh8YI_X82K-uz2zegJHqCRQCCXKPBFFWZaXGRdpUnxNIP-T8GAw0J9SfnwCwLrOhg.aw3[..]; HttpOnly; Path=/; SameSite=Lax
+ session=.eJyVkUFOwzAQRe-SNUGxm8RJDoBEEaxAlCJkTeNJY5HYkT1tVRB3xw0NLbBiY_k_zR__Gb9HsKFWertxNUZV1NkauuhipG9_ce1dI8m-ogmQJbxhwGDFeZEAy9OCKSVYljERzqTmTDRJkfPgG9D1PqqeQ1-lqXIIKlAFvl1ZcGoCaNRgtaEKXN3qLZ6j3yWEns71zmk6GFrtybp9pbDDH-DY4CTJ7YP2WIdrkFscR5y0JRjtHom0WfvJ_62nBwkNGOphmCpOYCrZeHRVDwbW32qsfTluRuJg6zaqWDqBjVZhw6jqMgOAWLEU4lQ0ebxKZhDzrElnaSNEWiahobPd4ZNA9dqMCb3X1sixxfJqfrcEHg-lvPGSnrqM52BYtljP4kV-Xxh8YI_X82K-uz2zegJHqCRQCCXKPBFFWZaXGRdpUnxNIP-T8GAw0J9SfnwCwLrOhg.aw4AxQ.nNT-pOpEs5hz-G0oZT7VQyHUm7E; HttpOnly; Path=/; SameSite=Lax
```

at body, line 23, column 97, char 1402: expected "…jMjE3ZjA4NjIi.aw⟨3⟩", got "…jMjE3ZjA4NjIi.aw⟨4⟩AxQ.x-Rv8-nKVy-6…"

body:

```diff
  ⋮
      <link href="/static/css/hookwise-console.css?v=5eb33b94e179" rel="stylesheet">
      <meta name="hookwise-logo-url" content="/static/img/logo.png?v=6bac096cb166">
      <meta name="hookwise-ticket-url-template" content="http://127.0.0.1:38923/v4_6_release/services/system_io/Service/fv_sr100_request.rails?service_recid={ticket_id}">
-     <meta name="csrf-token" content="IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw3[..]">
+     <meta name="csrf-token" content="IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw4AxQ.x-Rv8-nKVy-6TS065aoPIuHD6j0">
      <meta name="hw-account" content="[..]">
      
      <meta name="hw-perms" content="audit:read dashboard:read endpoint:archive endpoint:read endpoint:test endpoint:write history:delete history:read history:retry secret:reveal secret:rotate settings:read settings:write tenantmap:read tenantmap:write user:manage user:read">
  ⋮
  </head>
  
  <body class="" hx-boost="true"
-     hx-headers='{"X-CSRFToken": "IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw3[..]"}'>
+     hx-headers='{"X-CSRFToken": "IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw4AxQ.x-Rv8-nKVy-6TS065aoPIuHD6j0"}'>
      
      
  <svg xmlns="http://www.w3.org/2000/svg" class="hw-sprite" aria-hidden="true" focusable="false">
  ⋮
                  </a>
                  
                  <form action="/logout" method="POST" hx-boost="false" style="display: contents">
-                     <input type="hidden" name="csrf_token" value="IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw3[..]">
+                     <input type="hidden" name="csrf_token" value="IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw4AxQ.x-Rv8-nKVy-6TS065aoPIuHD6j0">
                      <button type="submit" class="nav-link nav-logout">
                          
  <svg class="nav-icon" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true" focusable="false">
  ⋮
```

### 470-role-create-no-key

Arguments: `POST /api/roles`

at header set-cookie, line 1, column 467, char 466: expected "…J9SfnwCwLrOhg.aw⟨3⟩", got "…J9SfnwCwLrOhg.aw⟨4⟩AxQ.nNT-pOpEs5hz…"

header set-cookie:

```diff
- session=.eJyVkUFOwzAQRe-SNUGxm8RJDoBEEaxAlCJkTeNJY5HYkT1tVRB3xw0NLbBiY_k_zR__Gb9HsKFWertxNUZV1NkauuhipG9_ce1dI8m-ogmQJbxhwGDFeZEAy9OCKSVYljERzqTmTDRJkfPgG9D1PqqeQ1-lqXIIKlAFvl1ZcGoCaNRgtaEKXN3qLZ6j3yWEns71zmk6GFrtybp9pbDDH-DY4CTJ7YP2WIdrkFscR5y0JRjtHom0WfvJ_62nBwkNGOphmCpOYCrZeHRVDwbW32qsfTluRuJg6zaqWDqBjVZhw6jqMgOAWLEU4lQ0ebxKZhDzrElnaSNEWiahobPd4ZNA9dqMCb3X1sixxfJqfrcEHg-lvPGSnrqM52BYtljP4kV-Xxh8YI_X82K-uz2zegJHqCRQCCXKPBFFWZaXGRdpUnxNIP-T8GAw0J9SfnwCwLrOhg.aw3[..]; HttpOnly; Path=/; SameSite=Lax
+ session=.eJyVkUFOwzAQRe-SNUGxm8RJDoBEEaxAlCJkTeNJY5HYkT1tVRB3xw0NLbBiY_k_zR__Gb9HsKFWertxNUZV1NkauuhipG9_ce1dI8m-ogmQJbxhwGDFeZEAy9OCKSVYljERzqTmTDRJkfPgG9D1PqqeQ1-lqXIIKlAFvl1ZcGoCaNRgtaEKXN3qLZ6j3yWEns71zmk6GFrtybp9pbDDH-DY4CTJ7YP2WIdrkFscR5y0JRjtHom0WfvJ_62nBwkNGOphmCpOYCrZeHRVDwbW32qsfTluRuJg6zaqWDqBjVZhw6jqMgOAWLEU4lQ0ebxKZhDzrElnaSNEWiahobPd4ZNA9dqMCb3X1sixxfJqfrcEHg-lvPGSnrqM52BYtljP4kV-Xxh8YI_X82K-uz2zegJHqCRQCCXKPBFFWZaXGRdpUnxNIP-T8GAw0J9SfnwCwLrOhg.aw4AxQ.nNT-pOpEs5hz-G0oZT7VQyHUm7E; HttpOnly; Path=/; SameSite=Lax
```

### 471-role-create-duplicate

Arguments: `POST /api/roles`

at header set-cookie, line 1, column 467, char 466: expected "…J9SfnwCwLrOhg.aw⟨3⟩", got "…J9SfnwCwLrOhg.aw⟨4⟩Axg.uleDAZPaa0gj…"

header set-cookie:

```diff
- session=.eJyVkUFOwzAQRe-SNUGxm8RJDoBEEaxAlCJkTeNJY5HYkT1tVRB3xw0NLbBiY_k_zR__Gb9HsKFWertxNUZV1NkauuhipG9_ce1dI8m-ogmQJbxhwGDFeZEAy9OCKSVYljERzqTmTDRJkfPgG9D1PqqeQ1-lqXIIKlAFvl1ZcGoCaNRgtaEKXN3qLZ6j3yWEns71zmk6GFrtybp9pbDDH-DY4CTJ7YP2WIdrkFscR5y0JRjtHom0WfvJ_62nBwkNGOphmCpOYCrZeHRVDwbW32qsfTluRuJg6zaqWDqBjVZhw6jqMgOAWLEU4lQ0ebxKZhDzrElnaSNEWiahobPd4ZNA9dqMCb3X1sixxfJqfrcEHg-lvPGSnrqM52BYtljP4kV-Xxh8YI_X82K-uz2zegJHqCRQCCXKPBFFWZaXGRdpUnxNIP-T8GAw0J9SfnwCwLrOhg.aw3[..]; HttpOnly; Path=/; SameSite=Lax
+ session=.eJyVkUFOwzAQRe-SNUGxm8RJDoBEEaxAlCJkTeNJY5HYkT1tVRB3xw0NLbBiY_k_zR__Gb9HsKFWertxNUZV1NkauuhipG9_ce1dI8m-ogmQJbxhwGDFeZEAy9OCKSVYljERzqTmTDRJkfPgG9D1PqqeQ1-lqXIIKlAFvl1ZcGoCaNRgtaEKXN3qLZ6j3yWEns71zmk6GFrtybp9pbDDH-DY4CTJ7YP2WIdrkFscR5y0JRjtHom0WfvJ_62nBwkNGOphmCpOYCrZeHRVDwbW32qsfTluRuJg6zaqWDqBjVZhw6jqMgOAWLEU4lQ0ebxKZhDzrElnaSNEWiahobPd4ZNA9dqMCb3X1sixxfJqfrcEHg-lvPGSnrqM52BYtljP4kV-Xxh8YI_X82K-uz2zegJHqCRQCCXKPBFFWZaXGRdpUnxNIP-T8GAw0J9SfnwCwLrOhg.aw4Axg.uleDAZPaa0gjtUrBGlmp6jU-rc0; HttpOnly; Path=/; SameSite=Lax
```

### 472-role-create-unknown-perm

Arguments: `POST /api/roles`

at header set-cookie, line 1, column 467, char 466: expected "…J9SfnwCwLrOhg.aw⟨3⟩", got "…J9SfnwCwLrOhg.aw⟨4⟩Axg.uleDAZPaa0gj…"

header set-cookie:

```diff
- session=.eJyVkUFOwzAQRe-SNUGxm8RJDoBEEaxAlCJkTeNJY5HYkT1tVRB3xw0NLbBiY_k_zR__Gb9HsKFWertxNUZV1NkauuhipG9_ce1dI8m-ogmQJbxhwGDFeZEAy9OCKSVYljERzqTmTDRJkfPgG9D1PqqeQ1-lqXIIKlAFvl1ZcGoCaNRgtaEKXN3qLZ6j3yWEns71zmk6GFrtybp9pbDDH-DY4CTJ7YP2WIdrkFscR5y0JRjtHom0WfvJ_62nBwkNGOphmCpOYCrZeHRVDwbW32qsfTluRuJg6zaqWDqBjVZhw6jqMgOAWLEU4lQ0ebxKZhDzrElnaSNEWiahobPd4ZNA9dqMCb3X1sixxfJqfrcEHg-lvPGSnrqM52BYtljP4kV-Xxh8YI_X82K-uz2zegJHqCRQCCXKPBFFWZaXGRdpUnxNIP-T8GAw0J9SfnwCwLrOhg.aw3[..]; HttpOnly; Path=/; SameSite=Lax
+ session=.eJyVkUFOwzAQRe-SNUGxm8RJDoBEEaxAlCJkTeNJY5HYkT1tVRB3xw0NLbBiY_k_zR__Gb9HsKFWertxNUZV1NkauuhipG9_ce1dI8m-ogmQJbxhwGDFeZEAy9OCKSVYljERzqTmTDRJkfPgG9D1PqqeQ1-lqXIIKlAFvl1ZcGoCaNRgtaEKXN3qLZ6j3yWEns71zmk6GFrtybp9pbDDH-DY4CTJ7YP2WIdrkFscR5y0JRjtHom0WfvJ_62nBwkNGOphmCpOYCrZeHRVDwbW32qsfTluRuJg6zaqWDqBjVZhw6jqMgOAWLEU4lQ0ebxKZhDzrElnaSNEWiahobPd4ZNA9dqMCb3X1sixxfJqfrcEHg-lvPGSnrqM52BYtljP4kV-Xxh8YI_X82K-uz2zegJHqCRQCCXKPBFFWZaXGRdpUnxNIP-T8GAw0J9SfnwCwLrOhg.aw4Axg.uleDAZPaa0gjtUrBGlmp6jU-rc0; HttpOnly; Path=/; SameSite=Lax
```

### 473-role-create

Arguments: `POST /api/roles`

at header set-cookie, line 1, column 467, char 466: expected "…J9SfnwCwLrOhg.aw⟨3⟩", got "…J9SfnwCwLrOhg.aw⟨4⟩Axg.uleDAZPaa0gj…"

header set-cookie:

```diff
- session=.eJyVkUFOwzAQRe-SNUGxm8RJDoBEEaxAlCJkTeNJY5HYkT1tVRB3xw0NLbBiY_k_zR__Gb9HsKFWertxNUZV1NkauuhipG9_ce1dI8m-ogmQJbxhwGDFeZEAy9OCKSVYljERzqTmTDRJkfPgG9D1PqqeQ1-lqXIIKlAFvl1ZcGoCaNRgtaEKXN3qLZ6j3yWEns71zmk6GFrtybp9pbDDH-DY4CTJ7YP2WIdrkFscR5y0JRjtHom0WfvJ_62nBwkNGOphmCpOYCrZeHRVDwbW32qsfTluRuJg6zaqWDqBjVZhw6jqMgOAWLEU4lQ0ebxKZhDzrElnaSNEWiahobPd4ZNA9dqMCb3X1sixxfJqfrcEHg-lvPGSnrqM52BYtljP4kV-Xxh8YI_X82K-uz2zegJHqCRQCCXKPBFFWZaXGRdpUnxNIP-T8GAw0J9SfnwCwLrOhg.aw3[..]; HttpOnly; Path=/; SameSite=Lax
+ session=.eJyVkUFOwzAQRe-SNUGxm8RJDoBEEaxAlCJkTeNJY5HYkT1tVRB3xw0NLbBiY_k_zR__Gb9HsKFWertxNUZV1NkauuhipG9_ce1dI8m-ogmQJbxhwGDFeZEAy9OCKSVYljERzqTmTDRJkfPgG9D1PqqeQ1-lqXIIKlAFvl1ZcGoCaNRgtaEKXN3qLZ6j3yWEns71zmk6GFrtybp9pbDDH-DY4CTJ7YP2WIdrkFscR5y0JRjtHom0WfvJ_62nBwkNGOphmCpOYCrZeHRVDwbW32qsfTluRuJg6zaqWDqBjVZhw6jqMgOAWLEU4lQ0ebxKZhDzrElnaSNEWiahobPd4ZNA9dqMCb3X1sixxfJqfrcEHg-lvPGSnrqM52BYtljP4kV-Xxh8YI_X82K-uz2zegJHqCRQCCXKPBFFWZaXGRdpUnxNIP-T8GAw0J9SfnwCwLrOhg.aw4Axg.uleDAZPaa0gjtUrBGlmp6jU-rc0; HttpOnly; Path=/; SameSite=Lax
```

### 474-role-create-viewer-denied

Arguments: `POST /api/roles`

at header set-cookie, line 1, column 388, char 387: expected "…r-8vz8AtBEjPI.aw⟨3⟩", got "…r-8vz8AtBEjPI.aw⟨4⟩Axw.L2bo5tMY5tK8…"

header set-cookie:

```diff
- session=.eJyVj0FPwyAYhv8L59WUDij0psabmbpEPRhDaPlYiR0woE5n_O920yYmnjy-D3lfnu8DqTH3MvkxdoAaNPhODWhxooe_uEvRyOxfwE2QdJhqRqkB0xJCWs1ZaYSpKOOGtgRwRUBwjadegLhNqHlCWqW-9SrqJoLS0ws4Hbx1ec69TdnH9zkmyNm6TZpzBqdc3qrwDZ5_piUE3_WowXQGo9WTIq-o6viyKpRhrCBlTYpWY11oxsuSVKTFhk2r0Q_HK18t7CGefk3JeidPG-uHe7x7C2tZXGxuHpcrPVyPuyt1fimYs2G12nf-7hYfiAn7X9WUVcygpcqTVS1YWXMhxBmva0IYWaAxQZT_cTwWnNr-8vz8AtBEjPI.aw3[..]; HttpOnly; Path=/; SameSite=Lax
+ session=.eJyVj0FPwyAYhv8L59WUDij0psabmbpEPRhDaPlYiR0woE5n_O920yYmnjy-D3lfnu8DqTH3MvkxdoAaNPhODWhxooe_uEvRyOxfwE2QdJhqRqkB0xJCWs1ZaYSpKOOGtgRwRUBwjadegLhNqHlCWqW-9SrqJoLS0ws4Hbx1ec69TdnH9zkmyNm6TZpzBqdc3qrwDZ5_piUE3_WowXQGo9WTIq-o6viyKpRhrCBlTYpWY11oxsuSVKTFhk2r0Q_HK18t7CGefk3JeidPG-uHe7x7C2tZXGxuHpcrPVyPuyt1fimYs2G12nf-7hYfiAn7X9WUVcygpcqTVS1YWXMhxBmva0IYWaAxQZT_cTwWnNr-8vz8AtBEjPI.aw4Axw.L2bo5tMY5tK8ewBPaPW2PizZmw4; HttpOnly; Path=/; SameSite=Lax
```

### 475-role-update-builtin

Arguments: `PATCH /api/roles/d9851037-b0e3-4542-b5df-4188b66b829c`

at header set-cookie, line 1, column 467, char 466: expected "…J9SfnwCwaTOhw.aw⟨3⟩", got "…J9SfnwCwaTOhw.aw⟨4⟩Axw.aLFvg5B6Ocsn…"

header set-cookie:

```diff
- session=.eJyVkUFOwzAQRe-SNUGxm8RJDoBEEaxAlCJkTeNJY5HYkT1tVRB3xw0NLbBiY_k_zR__Gb9HsKFWertxNUZV1NkauuhipG9_ce1dI8m-ogmQJbxhwGDFeZEAy9OCKSVYljERzqTmTDRJkfPgG9D1PqqeQ1-lqXIIKlAFvl1ZcGoCaNRgtaEKXN3qLZ6j3yWEns71zmk6GFrtybp9pbDDH-DY4CTJ7YP2WIdrkFscR5y0JRjtHom0WfvJ_62nBwkNGOphmCpOYCrZeHRVDwbW32qsfTluRuJg6zaqWDaBjVZhw6jqMgOAWLEU4lQ0ebxKZhDzrElnaSNEWiahobPd4ZNA9dqMCb3X1sixxfJqfrcEHg-lvPGSnrqM52BYtljP4kV-Xxh8YI_X82K-uz2zegJHqCRQCCXKPBFFWZaXGRdpUnxNIP-T8GAw0J9SfnwCwaTOhw.aw3[..]; HttpOnly; Path=/; SameSite=Lax
+ session=.eJyVkUFOwzAQRe-SNUGxm8RJDoBEEaxAlCJkTeNJY5HYkT1tVRB3xw0NLbBiY_k_zR__Gb9HsKFWertxNUZV1NkauuhipG9_ce1dI8m-ogmQJbxhwGDFeZEAy9OCKSVYljERzqTmTDRJkfPgG9D1PqqeQ1-lqXIIKlAFvl1ZcGoCaNRgtaEKXN3qLZ6j3yWEns71zmk6GFrtybp9pbDDH-DY4CTJ7YP2WIdrkFscR5y0JRjtHom0WfvJ_62nBwkNGOphmCpOYCrZeHRVDwbW32qsfTluRuJg6zaqWDaBjVZhw6jqMgOAWLEU4lQ0ebxKZhDzrElnaSNEWiahobPd4ZNA9dqMCb3X1sixxfJqfrcEHg-lvPGSnrqM52BYtljP4kV-Xxh8YI_X82K-uz2zegJHqCRQCCXKPBFFWZaXGRdpUnxNIP-T8GAw0J9SfnwCwaTOhw.aw4Axw.aLFvg5B6Ocsnu8LW8ROZqWSgNY0; HttpOnly; Path=/; SameSite=Lax
```

### 476-role-update-missing

Arguments: `PATCH /api/roles/40000000-0000-4000-8000-000000000999`

at header set-cookie, line 1, column 467, char 466: expected "…J9SfnwCwaTOhw.aw⟨3⟩", got "…J9SfnwCwaTOhw.aw⟨4⟩AyA.MUf1YEPI8BkX…"

header set-cookie:

```diff
- session=.eJyVkUFOwzAQRe-SNUGxm8RJDoBEEaxAlCJkTeNJY5HYkT1tVRB3xw0NLbBiY_k_zR__Gb9HsKFWertxNUZV1NkauuhipG9_ce1dI8m-ogmQJbxhwGDFeZEAy9OCKSVYljERzqTmTDRJkfPgG9D1PqqeQ1-lqXIIKlAFvl1ZcGoCaNRgtaEKXN3qLZ6j3yWEns71zmk6GFrtybp9pbDDH-DY4CTJ7YP2WIdrkFscR5y0JRjtHom0WfvJ_62nBwkNGOphmCpOYCrZeHRVDwbW32qsfTluRuJg6zaqWDaBjVZhw6jqMgOAWLEU4lQ0ebxKZhDzrElnaSNEWiahobPd4ZNA9dqMCb3X1sixxfJqfrcEHg-lvPGSnrqM52BYtljP4kV-Xxh8YI_X82K-uz2zegJHqCRQCCXKPBFFWZaXGRdpUnxNIP-T8GAw0J9SfnwCwaTOhw.aw3[..]; HttpOnly; Path=/; SameSite=Lax
+ session=.eJyVkUFOwzAQRe-SNUGxm8RJDoBEEaxAlCJkTeNJY5HYkT1tVRB3xw0NLbBiY_k_zR__Gb9HsKFWertxNUZV1NkauuhipG9_ce1dI8m-ogmQJbxhwGDFeZEAy9OCKSVYljERzqTmTDRJkfPgG9D1PqqeQ1-lqXIIKlAFvl1ZcGoCaNRgtaEKXN3qLZ6j3yWEns71zmk6GFrtybp9pbDDH-DY4CTJ7YP2WIdrkFscR5y0JRjtHom0WfvJ_62nBwkNGOphmCpOYCrZeHRVDwbW32qsfTluRuJg6zaqWDaBjVZhw6jqMgOAWLEU4lQ0ebxKZhDzrElnaSNEWiahobPd4ZNA9dqMCb3X1sixxfJqfrcEHg-lvPGSnrqM52BYtljP4kV-Xxh8YI_X82K-uz2zegJHqCRQCCXKPBFFWZaXGRdpUnxNIP-T8GAw0J9SfnwCwaTOhw.aw4AyA.MUf1YEPI8BkX59iXn53BLFxN8qQ; HttpOnly; Path=/; SameSite=Lax
```

at body, line 23, column 97, char 1402: expected "…jMjE3ZjA4NjIi.aw⟨3⟩", got "…jMjE3ZjA4NjIi.aw⟨4⟩AyA.Y0Lndv0R9mLL…"

body:

```diff
  ⋮
      <link href="/static/css/hookwise-console.css?v=5eb33b94e179" rel="stylesheet">
      <meta name="hookwise-logo-url" content="/static/img/logo.png?v=6bac096cb166">
      <meta name="hookwise-ticket-url-template" content="http://127.0.0.1:38923/v4_6_release/services/system_io/Service/fv_sr100_request.rails?service_recid={ticket_id}">
-     <meta name="csrf-token" content="IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw3[..]">
+     <meta name="csrf-token" content="IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw4AyA.Y0Lndv0R9mLLBCu9s_mF1QoEeOQ">
      <meta name="hw-account" content="[..]">
      
      <meta name="hw-perms" content="audit:read dashboard:read endpoint:archive endpoint:read endpoint:test endpoint:write history:delete history:read history:retry secret:reveal secret:rotate settings:read settings:write tenantmap:read tenantmap:write user:manage user:read">
  ⋮
  </head>
  
  <body class="" hx-boost="true"
-     hx-headers='{"X-CSRFToken": "IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw3[..]"}'>
+     hx-headers='{"X-CSRFToken": "IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw4AyA.Y0Lndv0R9mLLBCu9s_mF1QoEeOQ"}'>
      
      
  <svg xmlns="http://www.w3.org/2000/svg" class="hw-sprite" aria-hidden="true" focusable="false">
  ⋮
                  </a>
                  
                  <form action="/logout" method="POST" hx-boost="false" style="display: contents">
-                     <input type="hidden" name="csrf_token" value="IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw3[..]">
+                     <input type="hidden" name="csrf_token" value="IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw4AyA.Y0Lndv0R9mLLBCu9s_mF1QoEeOQ">
                      <button type="submit" class="nav-link nav-logout">
                          
  <svg class="nav-icon" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true" focusable="false">
  ⋮
```

### 477-role-update-unknown-perm

Arguments: `PATCH /api/roles/40000000-0000-4000-8000-000000000101`

at header set-cookie, line 1, column 467, char 466: expected "…J9SfnwCwaTOhw.aw⟨3⟩", got "…J9SfnwCwaTOhw.aw⟨4⟩AyA.MUf1YEPI8BkX…"

header set-cookie:

```diff
- session=.eJyVkUFOwzAQRe-SNUGxm8RJDoBEEaxAlCJkTeNJY5HYkT1tVRB3xw0NLbBiY_k_zR__Gb9HsKFWertxNUZV1NkauuhipG9_ce1dI8m-ogmQJbxhwGDFeZEAy9OCKSVYljERzqTmTDRJkfPgG9D1PqqeQ1-lqXIIKlAFvl1ZcGoCaNRgtaEKXN3qLZ6j3yWEns71zmk6GFrtybp9pbDDH-DY4CTJ7YP2WIdrkFscR5y0JRjtHom0WfvJ_62nBwkNGOphmCpOYCrZeHRVDwbW32qsfTluRuJg6zaqWDaBjVZhw6jqMgOAWLEU4lQ0ebxKZhDzrElnaSNEWiahobPd4ZNA9dqMCb3X1sixxfJqfrcEHg-lvPGSnrqM52BYtljP4kV-Xxh8YI_X82K-uz2zegJHqCRQCCXKPBFFWZaXGRdpUnxNIP-T8GAw0J9SfnwCwaTOhw.aw3[..]; HttpOnly; Path=/; SameSite=Lax
+ session=.eJyVkUFOwzAQRe-SNUGxm8RJDoBEEaxAlCJkTeNJY5HYkT1tVRB3xw0NLbBiY_k_zR__Gb9HsKFWertxNUZV1NkauuhipG9_ce1dI8m-ogmQJbxhwGDFeZEAy9OCKSVYljERzqTmTDRJkfPgG9D1PqqeQ1-lqXIIKlAFvl1ZcGoCaNRgtaEKXN3qLZ6j3yWEns71zmk6GFrtybp9pbDDH-DY4CTJ7YP2WIdrkFscR5y0JRjtHom0WfvJ_62nBwkNGOphmCpOYCrZeHRVDwbW32qsfTluRuJg6zaqWDaBjVZhw6jqMgOAWLEU4lQ0ebxKZhDzrElnaSNEWiahobPd4ZNA9dqMCb3X1sixxfJqfrcEHg-lvPGSnrqM52BYtljP4kV-Xxh8YI_X82K-uz2zegJHqCRQCCXKPBFFWZaXGRdpUnxNIP-T8GAw0J9SfnwCwaTOhw.aw4AyA.MUf1YEPI8BkX59iXn53BLFxN8qQ; HttpOnly; Path=/; SameSite=Lax
```

### 478-role-update

Arguments: `PATCH /api/roles/40000000-0000-4000-8000-000000000101`

at header set-cookie, line 1, column 467, char 466: expected "…J9SfnwCwaTOhw.aw⟨3⟩", got "…J9SfnwCwaTOhw.aw⟨4⟩AyQ.0icqCJ9KgEtV…"

header set-cookie:

```diff
- session=.eJyVkUFOwzAQRe-SNUGxm8RJDoBEEaxAlCJkTeNJY5HYkT1tVRB3xw0NLbBiY_k_zR__Gb9HsKFWertxNUZV1NkauuhipG9_ce1dI8m-ogmQJbxhwGDFeZEAy9OCKSVYljERzqTmTDRJkfPgG9D1PqqeQ1-lqXIIKlAFvl1ZcGoCaNRgtaEKXN3qLZ6j3yWEns71zmk6GFrtybp9pbDDH-DY4CTJ7YP2WIdrkFscR5y0JRjtHom0WfvJ_62nBwkNGOphmCpOYCrZeHRVDwbW32qsfTluRuJg6zaqWDaBjVZhw6jqMgOAWLEU4lQ0ebxKZhDzrElnaSNEWiahobPd4ZNA9dqMCb3X1sixxfJqfrcEHg-lvPGSnrqM52BYtljP4kV-Xxh8YI_X82K-uz2zegJHqCRQCCXKPBFFWZaXGRdpUnxNIP-T8GAw0J9SfnwCwaTOhw.aw3[..]; HttpOnly; Path=/; SameSite=Lax
+ session=.eJyVkUFOwzAQRe-SNUGxm8RJDoBEEaxAlCJkTeNJY5HYkT1tVRB3xw0NLbBiY_k_zR__Gb9HsKFWertxNUZV1NkauuhipG9_ce1dI8m-ogmQJbxhwGDFeZEAy9OCKSVYljERzqTmTDRJkfPgG9D1PqqeQ1-lqXIIKlAFvl1ZcGoCaNRgtaEKXN3qLZ6j3yWEns71zmk6GFrtybp9pbDDH-DY4CTJ7YP2WIdrkFscR5y0JRjtHom0WfvJ_62nBwkNGOphmCpOYCrZeHRVDwbW32qsfTluRuJg6zaqWDaBjVZhw6jqMgOAWLEU4lQ0ebxKZhDzrElnaSNEWiahobPd4ZNA9dqMCb3X1sixxfJqfrcEHg-lvPGSnrqM52BYtljP4kV-Xxh8YI_X82K-uz2zegJHqCRQCCXKPBFFWZaXGRdpUnxNIP-T8GAw0J9SfnwCwaTOhw.aw4AyQ.0icqCJ9KgEtVeVBU8na6gzHkvTs; HttpOnly; Path=/; SameSite=Lax
```

### 479-role-update-last-manager

Arguments: `PATCH /api/roles/40000000-0000-4000-8000-000000000103`

at header set-cookie, line 1, column 467, char 466: expected "…J9SfnwCwo7OiA.aw⟨3⟩", got "…J9SfnwCwo7OiA.aw⟨4⟩AyQ.LnI8xoemz_rN…"

header set-cookie:

```diff
- session=.eJyVkUFOwzAQRe-SNUGxm8RJDoBEEaxAlCJkTeNJY5HYkT1tVRB3xw0NLbBiY_k_zR__Gb9HsKFWertxNUZV1NkauuhipG9_ce1dI8m-ogmQJbxhwGDFeZEAy9OCKSVYljERzqTmTDRJkfPgG9D1PqqeQ1-lqXIIKlAFvl1ZcGoCaNRgtaEKXN3qLZ6j3yWEns71zmk6GFrtybp9pbDDH-DY4CTJ7YP2WIdrkFscR5y0JRjtHom0WfvJ_62nBwkNGOphmCpOYCrZeHRVDwbW32qsfTluRuJg6zaqWD6BjVZhw6jqMgOAWLEU4lQ0ebxKZhDzrElnaSNEWiahobPd4ZNA9dqMCb3X1sixxfJqfrcEHg-lvPGSnrqM52BYtljP4kV-Xxh8YI_X82K-uz2zegJHqCRQCCXKPBFFWZaXGRdpUnxNIP-T8GAw0J9SfnwCwo7OiA.aw3[..]; HttpOnly; Path=/; SameSite=Lax
+ session=.eJyVkUFOwzAQRe-SNUGxm8RJDoBEEaxAlCJkTeNJY5HYkT1tVRB3xw0NLbBiY_k_zR__Gb9HsKFWertxNUZV1NkauuhipG9_ce1dI8m-ogmQJbxhwGDFeZEAy9OCKSVYljERzqTmTDRJkfPgG9D1PqqeQ1-lqXIIKlAFvl1ZcGoCaNRgtaEKXN3qLZ6j3yWEns71zmk6GFrtybp9pbDDH-DY4CTJ7YP2WIdrkFscR5y0JRjtHom0WfvJ_62nBwkNGOphmCpOYCrZeHRVDwbW32qsfTluRuJg6zaqWD6BjVZhw6jqMgOAWLEU4lQ0ebxKZhDzrElnaSNEWiahobPd4ZNA9dqMCb3X1sixxfJqfrcEHg-lvPGSnrqM52BYtljP4kV-Xxh8YI_X82K-uz2zegJHqCRQCCXKPBFFWZaXGRdpUnxNIP-T8GAw0J9SfnwCwo7OiA.aw4AyQ.LnI8xoemz_rNIQjVW6bHWOvdnxw; HttpOnly; Path=/; SameSite=Lax
```

### 480-role-delete-builtin

Arguments: `DELETE /api/roles/542d9b59-3a99-41b4-b3c4-6fb2018c67d4`

at header set-cookie, line 1, column 467, char 466: expected "…J9SfnwCwo7OiA.aw⟨3⟩", got "…J9SfnwCwo7OiA.aw⟨4⟩AyQ.LnI8xoemz_rN…"

header set-cookie:

```diff
- session=.eJyVkUFOwzAQRe-SNUGxm8RJDoBEEaxAlCJkTeNJY5HYkT1tVRB3xw0NLbBiY_k_zR__Gb9HsKFWertxNUZV1NkauuhipG9_ce1dI8m-ogmQJbxhwGDFeZEAy9OCKSVYljERzqTmTDRJkfPgG9D1PqqeQ1-lqXIIKlAFvl1ZcGoCaNRgtaEKXN3qLZ6j3yWEns71zmk6GFrtybp9pbDDH-DY4CTJ7YP2WIdrkFscR5y0JRjtHom0WfvJ_62nBwkNGOphmCpOYCrZeHRVDwbW32qsfTluRuJg6zaqWD6BjVZhw6jqMgOAWLEU4lQ0ebxKZhDzrElnaSNEWiahobPd4ZNA9dqMCb3X1sixxfJqfrcEHg-lvPGSnrqM52BYtljP4kV-Xxh8YI_X82K-uz2zegJHqCRQCCXKPBFFWZaXGRdpUnxNIP-T8GAw0J9SfnwCwo7OiA.aw3[..]; HttpOnly; Path=/; SameSite=Lax
+ session=.eJyVkUFOwzAQRe-SNUGxm8RJDoBEEaxAlCJkTeNJY5HYkT1tVRB3xw0NLbBiY_k_zR__Gb9HsKFWertxNUZV1NkauuhipG9_ce1dI8m-ogmQJbxhwGDFeZEAy9OCKSVYljERzqTmTDRJkfPgG9D1PqqeQ1-lqXIIKlAFvl1ZcGoCaNRgtaEKXN3qLZ6j3yWEns71zmk6GFrtybp9pbDDH-DY4CTJ7YP2WIdrkFscR5y0JRjtHom0WfvJ_62nBwkNGOphmCpOYCrZeHRVDwbW32qsfTluRuJg6zaqWD6BjVZhw6jqMgOAWLEU4lQ0ebxKZhDzrElnaSNEWiahobPd4ZNA9dqMCb3X1sixxfJqfrcEHg-lvPGSnrqM52BYtljP4kV-Xxh8YI_X82K-uz2zegJHqCRQCCXKPBFFWZaXGRdpUnxNIP-T8GAw0J9SfnwCwo7OiA.aw4AyQ.LnI8xoemz_rNIQjVW6bHWOvdnxw; HttpOnly; Path=/; SameSite=Lax
```

### 481-role-delete-held

Arguments: `DELETE /api/roles/40000000-0000-4000-8000-000000000102`

at header set-cookie, line 1, column 467, char 466: expected "…J9SfnwCwo7OiA.aw⟨3⟩", got "…J9SfnwCwo7OiA.aw⟨4⟩Ayg.BOFlRFmgkBLV…"

header set-cookie:

```diff
- session=.eJyVkUFOwzAQRe-SNUGxm8RJDoBEEaxAlCJkTeNJY5HYkT1tVRB3xw0NLbBiY_k_zR__Gb9HsKFWertxNUZV1NkauuhipG9_ce1dI8m-ogmQJbxhwGDFeZEAy9OCKSVYljERzqTmTDRJkfPgG9D1PqqeQ1-lqXIIKlAFvl1ZcGoCaNRgtaEKXN3qLZ6j3yWEns71zmk6GFrtybp9pbDDH-DY4CTJ7YP2WIdrkFscR5y0JRjtHom0WfvJ_62nBwkNGOphmCpOYCrZeHRVDwbW32qsfTluRuJg6zaqWD6BjVZhw6jqMgOAWLEU4lQ0ebxKZhDzrElnaSNEWiahobPd4ZNA9dqMCb3X1sixxfJqfrcEHg-lvPGSnrqM52BYtljP4kV-Xxh8YI_X82K-uz2zegJHqCRQCCXKPBFFWZaXGRdpUnxNIP-T8GAw0J9SfnwCwo7OiA.aw3[..]; HttpOnly; Path=/; SameSite=Lax
+ session=.eJyVkUFOwzAQRe-SNUGxm8RJDoBEEaxAlCJkTeNJY5HYkT1tVRB3xw0NLbBiY_k_zR__Gb9HsKFWertxNUZV1NkauuhipG9_ce1dI8m-ogmQJbxhwGDFeZEAy9OCKSVYljERzqTmTDRJkfPgG9D1PqqeQ1-lqXIIKlAFvl1ZcGoCaNRgtaEKXN3qLZ6j3yWEns71zmk6GFrtybp9pbDDH-DY4CTJ7YP2WIdrkFscR5y0JRjtHom0WfvJ_62nBwkNGOphmCpOYCrZeHRVDwbW32qsfTluRuJg6zaqWD6BjVZhw6jqMgOAWLEU4lQ0ebxKZhDzrElnaSNEWiahobPd4ZNA9dqMCb3X1sixxfJqfrcEHg-lvPGSnrqM52BYtljP4kV-Xxh8YI_X82K-uz2zegJHqCRQCCXKPBFFWZaXGRdpUnxNIP-T8GAw0J9SfnwCwo7OiA.aw4Ayg.BOFlRFmgkBLVpQNaA44ilvMEZQc; HttpOnly; Path=/; SameSite=Lax
```

### 482-role-delete

Arguments: `DELETE /api/roles/40000000-0000-4000-8000-000000000101`

at header set-cookie, line 1, column 465, char 464: expected "…Dd0r58QnDeM6J.aw⟨3⟩", got "…Dd0r58QnDeM6J.aw⟨4⟩Ayg.FG35JhxkQK7C…"

header set-cookie:

```diff
- session=.eJyVkdFOgzAUht-FazG0Awo8gIkzeqVxzhhyRg-jEVrSHrZM47tbcLipV940_b-c__Q_p-8BDNSUzgy2wqAIWlNBG1xM9O0vrpytSzKvqD1kEa8ZMNhwnkXA0jhjUgqWJEz4M6o4E3WUpdz7erSdC4pn31cqKiyC9FSCazYGrJwBatkbpakAWzVqh-fodwmho3O9t4pGQ6McGXsoJLb4AxwbnCTZg9cOK3_1cofTiLM2BJPdIZHSWzf7v_X8IKEGTR30c8UJzCWDQ1t0oGH7rabal-NmSuxN1QQFEzMYlPQbRlnlCQCEksUQxqJOw020gJAndbyIayHiPPINrWnHTwLZKT0ldE4ZXU4t1lfLuzXwsM_LG1fSU5vwFDRLVttFuErvM40P7PF6mS33t2dWR2AJZQk0hsrTSGR5nl8mXMRR9jVB-Z-Eo0FDd0r58QnDeM6J.aw3[..]; HttpOnly; Path=/; SameSite=Lax
+ session=.eJyVkdFOgzAUht-FazG0Awo8gIkzeqVxzhhyRg-jEVrSHrZM47tbcLipV940_b-c__Q_p-8BDNSUzgy2wqAIWlNBG1xM9O0vrpytSzKvqD1kEa8ZMNhwnkXA0jhjUgqWJEz4M6o4E3WUpdz7erSdC4pn31cqKiyC9FSCazYGrJwBatkbpakAWzVqh-fodwmho3O9t4pGQ6McGXsoJLb4AxwbnCTZg9cOK3_1cofTiLM2BJPdIZHSWzf7v_X8IKEGTR30c8UJzCWDQ1t0oGH7rabal-NmSuxN1QQFEzMYlPQbRlnlCQCEksUQxqJOw020gJAndbyIayHiPPINrWnHTwLZKT0ldE4ZXU4t1lfLuzXwsM_LG1fSU5vwFDRLVttFuErvM40P7PF6mS33t2dWR2AJZQk0hsrTSGR5nl8mXMRR9jVB-Z-Eo0FDd0r58QnDeM6J.aw4Ayg.FG35JhxkQK7CqMi3SFDWlBD9W3g; HttpOnly; Path=/; SameSite=Lax
```

### 483-role-delete-missing

Arguments: `DELETE /api/roles/40000000-0000-4000-8000-000000000999`

at header set-cookie, line 1, column 467, char 466: expected "…J9SfnwCxGLOig.aw⟨3⟩", got "…J9SfnwCxGLOig.aw⟨4⟩Ayw.I2iu1vJ_4rUo…"

header set-cookie:

```diff
- session=.eJyVkUFOwzAQRe-SNUGxm8RJDoBEEaxAlCJkTeNJY5HYkT1tVRB3xw0NLbBiY_k_zR__Gb9HsKFWertxNUZV1NkauuhipG9_ce1dI8m-ogmQJbxhwGDFeZEAy9OCKSVYljERzqTmTDRJkfPgG9D1PqqeQ1-lqXIIKlAFvl1ZcGoCaNRgtaEKXN3qLZ6j3yWEns71zmk6GFrtybp9pbDDH-DY4CTJ7YP2WIdrkFscR5y0JRjtHom0WfvJ_62nBwkNGOphmCpOYCrZeHRVDwbW32qsfTluRuJg6zaqWDGBjVZhw6jqMgOAWLEU4lQ0ebxKZhDzrElnaSNEWiahobPd4ZNA9dqMCb3X1sixxfJqfrcEHg-lvPGSnrqM52BYtljP4kV-Xxh8YI_X82K-uz2zegJHqCRQCCXKPBFFWZaXGRdpUnxNIP-T8GAw0J9SfnwCxGLOig.aw3[..]; HttpOnly; Path=/; SameSite=Lax
+ session=.eJyVkUFOwzAQRe-SNUGxm8RJDoBEEaxAlCJkTeNJY5HYkT1tVRB3xw0NLbBiY_k_zR__Gb9HsKFWertxNUZV1NkauuhipG9_ce1dI8m-ogmQJbxhwGDFeZEAy9OCKSVYljERzqTmTDRJkfPgG9D1PqqeQ1-lqXIIKlAFvl1ZcGoCaNRgtaEKXN3qLZ6j3yWEns71zmk6GFrtybp9pbDDH-DY4CTJ7YP2WIdrkFscR5y0JRjtHom0WfvJ_62nBwkNGOphmCpOYCrZeHRVDwbW32qsfTluRuJg6zaqWDGBjVZhw6jqMgOAWLEU4lQ0ebxKZhDzrElnaSNEWiahobPd4ZNA9dqMCb3X1sixxfJqfrcEHg-lvPGSnrqM52BYtljP4kV-Xxh8YI_X82K-uz2zegJHqCRQCCXKPBFFWZaXGRdpUnxNIP-T8GAw0J9SfnwCxGLOig.aw4Ayw.I2iu1vJ_4rUoaL42mFnKLZ_sNBE; HttpOnly; Path=/; SameSite=Lax
```

at body, line 23, column 97, char 1402: expected "…jMjE3ZjA4NjIi.aw⟨3⟩", got "…jMjE3ZjA4NjIi.aw⟨4⟩Ayw.YI8r_PN2uS72…"

body:

```diff
  ⋮
      <link href="/static/css/hookwise-console.css?v=5eb33b94e179" rel="stylesheet">
      <meta name="hookwise-logo-url" content="/static/img/logo.png?v=6bac096cb166">
      <meta name="hookwise-ticket-url-template" content="http://127.0.0.1:38923/v4_6_release/services/system_io/Service/fv_sr100_request.rails?service_recid={ticket_id}">
-     <meta name="csrf-token" content="IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw3[..]">
+     <meta name="csrf-token" content="IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw4Ayw.YI8r_PN2uS72XFN_XgC9MfWVWOw">
      <meta name="hw-account" content="[..]">
      
      <meta name="hw-perms" content="audit:read dashboard:read endpoint:archive endpoint:read endpoint:test endpoint:write history:delete history:read history:retry secret:reveal secret:rotate settings:read settings:write tenantmap:read tenantmap:write user:manage user:read">
  ⋮
  </head>
  
  <body class="" hx-boost="true"
-     hx-headers='{"X-CSRFToken": "IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw3[..]"}'>
+     hx-headers='{"X-CSRFToken": "IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw4Ayw.YI8r_PN2uS72XFN_XgC9MfWVWOw"}'>
      
      
  <svg xmlns="http://www.w3.org/2000/svg" class="hw-sprite" aria-hidden="true" focusable="false">
  ⋮
                  </a>
                  
                  <form action="/logout" method="POST" hx-boost="false" style="display: contents">
-                     <input type="hidden" name="csrf_token" value="IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw3[..]">
+                     <input type="hidden" name="csrf_token" value="IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw4Ayw.YI8r_PN2uS72XFN_XgC9MfWVWOw">
                      <button type="submit" class="nav-link nav-logout">
                          
  <svg class="nav-icon" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true" focusable="false">
  ⋮
```

### 484-roles-list-after

Arguments: `GET /api/roles`

at header set-cookie, line 1, column 467, char 466: expected "…J9SfnwCxGLOig.aw⟨3⟩", got "…J9SfnwCxGLOig.aw⟨4⟩Ayw.I2iu1vJ_4rUo…"

header set-cookie:

```diff
- session=.eJyVkUFOwzAQRe-SNUGxm8RJDoBEEaxAlCJkTeNJY5HYkT1tVRB3xw0NLbBiY_k_zR__Gb9HsKFWertxNUZV1NkauuhipG9_ce1dI8m-ogmQJbxhwGDFeZEAy9OCKSVYljERzqTmTDRJkfPgG9D1PqqeQ1-lqXIIKlAFvl1ZcGoCaNRgtaEKXN3qLZ6j3yWEns71zmk6GFrtybp9pbDDH-DY4CTJ7YP2WIdrkFscR5y0JRjtHom0WfvJ_62nBwkNGOphmCpOYCrZeHRVDwbW32qsfTluRuJg6zaqWDGBjVZhw6jqMgOAWLEU4lQ0ebxKZhDzrElnaSNEWiahobPd4ZNA9dqMCb3X1sixxfJqfrcEHg-lvPGSnrqM52BYtljP4kV-Xxh8YI_X82K-uz2zegJHqCRQCCXKPBFFWZaXGRdpUnxNIP-T8GAw0J9SfnwCxGLOig.aw3[..]; HttpOnly; Path=/; SameSite=Lax
+ session=.eJyVkUFOwzAQRe-SNUGxm8RJDoBEEaxAlCJkTeNJY5HYkT1tVRB3xw0NLbBiY_k_zR__Gb9HsKFWertxNUZV1NkauuhipG9_ce1dI8m-ogmQJbxhwGDFeZEAy9OCKSVYljERzqTmTDRJkfPgG9D1PqqeQ1-lqXIIKlAFvl1ZcGoCaNRgtaEKXN3qLZ6j3yWEns71zmk6GFrtybp9pbDDH-DY4CTJ7YP2WIdrkFscR5y0JRjtHom0WfvJ_62nBwkNGOphmCpOYCrZeHRVDwbW32qsfTluRuJg6zaqWDGBjVZhw6jqMgOAWLEU4lQ0ebxKZhDzrElnaSNEWiahobPd4ZNA9dqMCb3X1sixxfJqfrcEHg-lvPGSnrqM52BYtljP4kV-Xxh8YI_X82K-uz2zegJHqCRQCCXKPBFFWZaXGRdpUnxNIP-T8GAw0J9SfnwCxGLOig.aw4Ayw.I2iu1vJ_4rUoaL42mFnKLZ_sNBE; HttpOnly; Path=/; SameSite=Lax
```

### 485-entra-settings-missing

Arguments: `POST /api/entra/settings`

at header set-cookie, line 1, column 467, char 466: expected "…J9SfnwCxGLOig.aw⟨3⟩", got "…J9SfnwCxGLOig.aw⟨4⟩Ayw.I2iu1vJ_4rUo…"

header set-cookie:

```diff
- session=.eJyVkUFOwzAQRe-SNUGxm8RJDoBEEaxAlCJkTeNJY5HYkT1tVRB3xw0NLbBiY_k_zR__Gb9HsKFWertxNUZV1NkauuhipG9_ce1dI8m-ogmQJbxhwGDFeZEAy9OCKSVYljERzqTmTDRJkfPgG9D1PqqeQ1-lqXIIKlAFvl1ZcGoCaNRgtaEKXN3qLZ6j3yWEns71zmk6GFrtybp9pbDDH-DY4CTJ7YP2WIdrkFscR5y0JRjtHom0WfvJ_62nBwkNGOphmCpOYCrZeHRVDwbW32qsfTluRuJg6zaqWDGBjVZhw6jqMgOAWLEU4lQ0ebxKZhDzrElnaSNEWiahobPd4ZNA9dqMCb3X1sixxfJqfrcEHg-lvPGSnrqM52BYtljP4kV-Xxh8YI_X82K-uz2zegJHqCRQCCXKPBFFWZaXGRdpUnxNIP-T8GAw0J9SfnwCxGLOig.aw3[..]; HttpOnly; Path=/; SameSite=Lax
+ session=.eJyVkUFOwzAQRe-SNUGxm8RJDoBEEaxAlCJkTeNJY5HYkT1tVRB3xw0NLbBiY_k_zR__Gb9HsKFWertxNUZV1NkauuhipG9_ce1dI8m-ogmQJbxhwGDFeZEAy9OCKSVYljERzqTmTDRJkfPgG9D1PqqeQ1-lqXIIKlAFvl1ZcGoCaNRgtaEKXN3qLZ6j3yWEns71zmk6GFrtybp9pbDDH-DY4CTJ7YP2WIdrkFscR5y0JRjtHom0WfvJ_62nBwkNGOphmCpOYCrZeHRVDwbW32qsfTluRuJg6zaqWDGBjVZhw6jqMgOAWLEU4lQ0ebxKZhDzrElnaSNEWiahobPd4ZNA9dqMCb3X1sixxfJqfrcEHg-lvPGSnrqM52BYtljP4kV-Xxh8YI_X82K-uz2zegJHqCRQCCXKPBFFWZaXGRdpUnxNIP-T8GAw0J9SfnwCxGLOig.aw4Ayw.I2iu1vJ_4rUoaL42mFnKLZ_sNBE; HttpOnly; Path=/; SameSite=Lax
```

### 486-entra-settings-same

Arguments: `POST /api/entra/settings`

at header set-cookie, line 1, column 467, char 466: expected "…J9SfnwCxGLOig.aw⟨3⟩", got "…J9SfnwCxGLOig.aw⟨4⟩AzA.5A4HyrMIK-RS…"

header set-cookie:

```diff
- session=.eJyVkUFOwzAQRe-SNUGxm8RJDoBEEaxAlCJkTeNJY5HYkT1tVRB3xw0NLbBiY_k_zR__Gb9HsKFWertxNUZV1NkauuhipG9_ce1dI8m-ogmQJbxhwGDFeZEAy9OCKSVYljERzqTmTDRJkfPgG9D1PqqeQ1-lqXIIKlAFvl1ZcGoCaNRgtaEKXN3qLZ6j3yWEns71zmk6GFrtybp9pbDDH-DY4CTJ7YP2WIdrkFscR5y0JRjtHom0WfvJ_62nBwkNGOphmCpOYCrZeHRVDwbW32qsfTluRuJg6zaqWDGBjVZhw6jqMgOAWLEU4lQ0ebxKZhDzrElnaSNEWiahobPd4ZNA9dqMCb3X1sixxfJqfrcEHg-lvPGSnrqM52BYtljP4kV-Xxh8YI_X82K-uz2zegJHqCRQCCXKPBFFWZaXGRdpUnxNIP-T8GAw0J9SfnwCxGLOig.aw3[..]; HttpOnly; Path=/; SameSite=Lax
+ session=.eJyVkUFOwzAQRe-SNUGxm8RJDoBEEaxAlCJkTeNJY5HYkT1tVRB3xw0NLbBiY_k_zR__Gb9HsKFWertxNUZV1NkauuhipG9_ce1dI8m-ogmQJbxhwGDFeZEAy9OCKSVYljERzqTmTDRJkfPgG9D1PqqeQ1-lqXIIKlAFvl1ZcGoCaNRgtaEKXN3qLZ6j3yWEns71zmk6GFrtybp9pbDDH-DY4CTJ7YP2WIdrkFscR5y0JRjtHom0WfvJ_62nBwkNGOphmCpOYCrZeHRVDwbW32qsfTluRuJg6zaqWDGBjVZhw6jqMgOAWLEU4lQ0ebxKZhDzrElnaSNEWiahobPd4ZNA9dqMCb3X1sixxfJqfrcEHg-lvPGSnrqM52BYtljP4kV-Xxh8YI_X82K-uz2zegJHqCRQCCXKPBFFWZaXGRdpUnxNIP-T8GAw0J9SfnwCxGLOig.aw4AzA.5A4HyrMIK-RSTsfjhW9epR2qW6o; HttpOnly; Path=/; SameSite=Lax
```

### 487-entra-settings

Arguments: `POST /api/entra/settings`

at header set-cookie, line 1, column 467, char 466: expected "…J9SfnwCxGLOig.aw⟨3⟩", got "…J9SfnwCxGLOig.aw⟨4⟩AzA.5A4HyrMIK-RS…"

header set-cookie:

```diff
- session=.eJyVkUFOwzAQRe-SNUGxm8RJDoBEEaxAlCJkTeNJY5HYkT1tVRB3xw0NLbBiY_k_zR__Gb9HsKFWertxNUZV1NkauuhipG9_ce1dI8m-ogmQJbxhwGDFeZEAy9OCKSVYljERzqTmTDRJkfPgG9D1PqqeQ1-lqXIIKlAFvl1ZcGoCaNRgtaEKXN3qLZ6j3yWEns71zmk6GFrtybp9pbDDH-DY4CTJ7YP2WIdrkFscR5y0JRjtHom0WfvJ_62nBwkNGOphmCpOYCrZeHRVDwbW32qsfTluRuJg6zaqWDGBjVZhw6jqMgOAWLEU4lQ0ebxKZhDzrElnaSNEWiahobPd4ZNA9dqMCb3X1sixxfJqfrcEHg-lvPGSnrqM52BYtljP4kV-Xxh8YI_X82K-uz2zegJHqCRQCCXKPBFFWZaXGRdpUnxNIP-T8GAw0J9SfnwCxGLOig.aw3[..]; HttpOnly; Path=/; SameSite=Lax
+ session=.eJyVkUFOwzAQRe-SNUGxm8RJDoBEEaxAlCJkTeNJY5HYkT1tVRB3xw0NLbBiY_k_zR__Gb9HsKFWertxNUZV1NkauuhipG9_ce1dI8m-ogmQJbxhwGDFeZEAy9OCKSVYljERzqTmTDRJkfPgG9D1PqqeQ1-lqXIIKlAFvl1ZcGoCaNRgtaEKXN3qLZ6j3yWEns71zmk6GFrtybp9pbDDH-DY4CTJ7YP2WIdrkFscR5y0JRjtHom0WfvJ_62nBwkNGOphmCpOYCrZeHRVDwbW32qsfTluRuJg6zaqWDGBjVZhw6jqMgOAWLEU4lQ0ebxKZhDzrElnaSNEWiahobPd4ZNA9dqMCb3X1sixxfJqfrcEHg-lvPGSnrqM52BYtljP4kV-Xxh8YI_X82K-uz2zegJHqCRQCCXKPBFFWZaXGRdpUnxNIP-T8GAw0J9SfnwCxGLOig.aw4AzA.5A4HyrMIK-RSTsfjhW9epR2qW6o; HttpOnly; Path=/; SameSite=Lax
```

### 488-identity-after-settings

Arguments: `GET /settings/identity`

at header set-cookie, line 1, column 467, char 466: expected "…J9SfnwCxGLOig.aw⟨3⟩", got "…J9SfnwCxGLOig.aw⟨4⟩AzA.5A4HyrMIK-RS…"

header set-cookie:

```diff
- session=.eJyVkUFOwzAQRe-SNUGxm8RJDoBEEaxAlCJkTeNJY5HYkT1tVRB3xw0NLbBiY_k_zR__Gb9HsKFWertxNUZV1NkauuhipG9_ce1dI8m-ogmQJbxhwGDFeZEAy9OCKSVYljERzqTmTDRJkfPgG9D1PqqeQ1-lqXIIKlAFvl1ZcGoCaNRgtaEKXN3qLZ6j3yWEns71zmk6GFrtybp9pbDDH-DY4CTJ7YP2WIdrkFscR5y0JRjtHom0WfvJ_62nBwkNGOphmCpOYCrZeHRVDwbW32qsfTluRuJg6zaqWDGBjVZhw6jqMgOAWLEU4lQ0ebxKZhDzrElnaSNEWiahobPd4ZNA9dqMCb3X1sixxfJqfrcEHg-lvPGSnrqM52BYtljP4kV-Xxh8YI_X82K-uz2zegJHqCRQCCXKPBFFWZaXGRdpUnxNIP-T8GAw0J9SfnwCxGLOig.aw3[..]; HttpOnly; Path=/; SameSite=Lax
+ session=.eJyVkUFOwzAQRe-SNUGxm8RJDoBEEaxAlCJkTeNJY5HYkT1tVRB3xw0NLbBiY_k_zR__Gb9HsKFWertxNUZV1NkauuhipG9_ce1dI8m-ogmQJbxhwGDFeZEAy9OCKSVYljERzqTmTDRJkfPgG9D1PqqeQ1-lqXIIKlAFvl1ZcGoCaNRgtaEKXN3qLZ6j3yWEns71zmk6GFrtybp9pbDDH-DY4CTJ7YP2WIdrkFscR5y0JRjtHom0WfvJ_62nBwkNGOphmCpOYCrZeHRVDwbW32qsfTluRuJg6zaqWDGBjVZhw6jqMgOAWLEU4lQ0ebxKZhDzrElnaSNEWiahobPd4ZNA9dqMCb3X1sixxfJqfrcEHg-lvPGSnrqM52BYtljP4kV-Xxh8YI_X82K-uz2zegJHqCRQCCXKPBFFWZaXGRdpUnxNIP-T8GAw0J9SfnwCxGLOig.aw4AzA.5A4HyrMIK-RSTsfjhW9epR2qW6o; HttpOnly; Path=/; SameSite=Lax
```

at body, line 23, column 97, char 1402: expected "…jMjE3ZjA4NjIi.aw⟨3⟩", got "…jMjE3ZjA4NjIi.aw⟨4⟩AzA.V3FoEFoHsXLU…"

body:

```diff
  ⋮
      <link href="/static/css/hookwise-console.css?v=5eb33b94e179" rel="stylesheet">
      <meta name="hookwise-logo-url" content="/static/img/logo.png?v=6bac096cb166">
      <meta name="hookwise-ticket-url-template" content="http://127.0.0.1:38923/v4_6_release/services/system_io/Service/fv_sr100_request.rails?service_recid={ticket_id}">
-     <meta name="csrf-token" content="IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw3[..]">
+     <meta name="csrf-token" content="IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw4AzA.V3FoEFoHsXLUJey_hjlxuXN9o-E">
      <meta name="hw-account" content="[..]">
      
      <meta name="hw-perms" content="audit:read dashboard:read endpoint:archive endpoint:read endpoint:test endpoint:write history:delete history:read history:retry secret:reveal secret:rotate settings:read settings:write tenantmap:read tenantmap:write user:manage user:read">
  ⋮
  </head>
  
  <body class="" hx-boost="true"
-     hx-headers='{"X-CSRFToken": "IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw3[..]"}'>
+     hx-headers='{"X-CSRFToken": "IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw4AzA.V3FoEFoHsXLUJey_hjlxuXN9o-E"}'>
      
      
  <svg xmlns="http://www.w3.org/2000/svg" class="hw-sprite" aria-hidden="true" focusable="false">
  ⋮
                  </a>
                  
                  <form action="/logout" method="POST" hx-boost="false" style="display: contents">
-                     <input type="hidden" name="csrf_token" value="IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw3[..]">
+                     <input type="hidden" name="csrf_token" value="IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw4AzA.V3FoEFoHsXLUJey_hjlxuXN9o-E">
                      <button type="submit" class="nav-link nav-logout">
                          
  <svg class="nav-icon" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true" focusable="false">
  ⋮
```

### 489-entra-settings-operator-denied

Arguments: `POST /api/entra/settings`

at header set-cookie, line 1, column 451, char 450: expected "…NxZvc8vsJu80Q.aw⟨3⟩", got "…NxZvc8vsJu80Q.aw⟨4⟩AzQ.odfBC64bzTWj…"

header set-cookie:

```diff
- session=.eJyVkU9PhDAQxb8L58WUAOXPzYOi8WKyuhtjDBnaqZBlKbYDm9X43S0oceOevPX9Mm_mzfTDg4Hq0urBCPRyr9UCWm810_dzLKxRJekddg6mWSaZyECEgjNUVRRmoVSJ4hDxSgFXoZBZILnz9Wj21sufXV_ZUG4QpKMSbF1pMHIB2MleNx3lYETdjHiK_pYQWjrVB9PQZKgbS9ocl_pfSebotEXhnk6OOG-0aE0w2y0SNd2rXfyEHXS0h_4cfE98-dmuxF6L2suDdAFDI92VGI8hULH0eRrGfsQY-hmTyq9UXIVRpQIZxa6t0e106MGimVNY2-iunDsUt0V72G0fMC34DW5Gc_m0Lp7gbl1tksf7NzZe05XPt3Gc2BOrJTCEsgRymZKMs8T9V3aRBCyNebKaJ5X_STgZOthPKbVbENxZvc8vsJu80Q.aw3[..]; HttpOnly; Path=/; SameSite=Lax
+ session=.eJyVkU9PhDAQxb8L58WUAOXPzYOi8WKyuhtjDBnaqZBlKbYDm9X43S0oceOevPX9Mm_mzfTDg4Hq0urBCPRyr9UCWm810_dzLKxRJekddg6mWSaZyECEgjNUVRRmoVSJ4hDxSgFXoZBZILnz9Wj21sufXV_ZUG4QpKMSbF1pMHIB2MleNx3lYETdjHiK_pYQWjrVB9PQZKgbS9ocl_pfSebotEXhnk6OOG-0aE0w2y0SNd2rXfyEHXS0h_4cfE98-dmuxF6L2suDdAFDI92VGI8hULH0eRrGfsQY-hmTyq9UXIVRpQIZxa6t0e106MGimVNY2-iunDsUt0V72G0fMC34DW5Gc_m0Lp7gbl1tksf7NzZe05XPt3Gc2BOrJTCEsgRymZKMs8T9V3aRBCyNebKaJ5X_STgZOthPKbVbENxZvc8vsJu80Q.aw4AzQ.odfBC64bzTWj8cQtC4cQrBph-UM; HttpOnly; Path=/; SameSite=Lax
```

### 490-delete-self

Arguments: `DELETE /api/users/edc95aaa-d14a-47f6-b03a-25f434f77490`

at header set-cookie, line 1, column 467, char 466: expected "…J9SfnwCxGLOig.aw⟨3⟩", got "…J9SfnwCxGLOig.aw⟨4⟩AzQ.VQNuUUjoyop2…"

header set-cookie:

```diff
- session=.eJyVkUFOwzAQRe-SNUGxm8RJDoBEEaxAlCJkTeNJY5HYkT1tVRB3xw0NLbBiY_k_zR__Gb9HsKFWertxNUZV1NkauuhipG9_ce1dI8m-ogmQJbxhwGDFeZEAy9OCKSVYljERzqTmTDRJkfPgG9D1PqqeQ1-lqXIIKlAFvl1ZcGoCaNRgtaEKXN3qLZ6j3yWEns71zmk6GFrtybp9pbDDH-DY4CTJ7YP2WIdrkFscR5y0JRjtHom0WfvJ_62nBwkNGOphmCpOYCrZeHRVDwbW32qsfTluRuJg6zaqWDGBjVZhw6jqMgOAWLEU4lQ0ebxKZhDzrElnaSNEWiahobPd4ZNA9dqMCb3X1sixxfJqfrcEHg-lvPGSnrqM52BYtljP4kV-Xxh8YI_X82K-uz2zegJHqCRQCCXKPBFFWZaXGRdpUnxNIP-T8GAw0J9SfnwCxGLOig.aw3[..]; HttpOnly; Path=/; SameSite=Lax
+ session=.eJyVkUFOwzAQRe-SNUGxm8RJDoBEEaxAlCJkTeNJY5HYkT1tVRB3xw0NLbBiY_k_zR__Gb9HsKFWertxNUZV1NkauuhipG9_ce1dI8m-ogmQJbxhwGDFeZEAy9OCKSVYljERzqTmTDRJkfPgG9D1PqqeQ1-lqXIIKlAFvl1ZcGoCaNRgtaEKXN3qLZ6j3yWEns71zmk6GFrtybp9pbDDH-DY4CTJ7YP2WIdrkFscR5y0JRjtHom0WfvJ_62nBwkNGOphmCpOYCrZeHRVDwbW32qsfTluRuJg6zaqWDGBjVZhw6jqMgOAWLEU4lQ0ebxKZhDzrElnaSNEWiahobPd4ZNA9dqMCb3X1sixxfJqfrcEHg-lvPGSnrqM52BYtljP4kV-Xxh8YI_X82K-uz2zegJHqCRQCCXKPBFFWZaXGRdpUnxNIP-T8GAw0J9SfnwCxGLOig.aw4AzQ.VQNuUUjoyop2AuZpZugPX6m6SDs; HttpOnly; Path=/; SameSite=Lax
```

### 491-delete-missing

Arguments: `DELETE /api/users/40000000-0000-4000-8000-000000000999`

at header set-cookie, line 1, column 467, char 466: expected "…J9SfnwCxGLOig.aw⟨3⟩", got "…J9SfnwCxGLOig.aw⟨4⟩Azg.N9hGjeCBaOHL…"

header set-cookie:

```diff
- session=.eJyVkUFOwzAQRe-SNUGxm8RJDoBEEaxAlCJkTeNJY5HYkT1tVRB3xw0NLbBiY_k_zR__Gb9HsKFWertxNUZV1NkauuhipG9_ce1dI8m-ogmQJbxhwGDFeZEAy9OCKSVYljERzqTmTDRJkfPgG9D1PqqeQ1-lqXIIKlAFvl1ZcGoCaNRgtaEKXN3qLZ6j3yWEns71zmk6GFrtybp9pbDDH-DY4CTJ7YP2WIdrkFscR5y0JRjtHom0WfvJ_62nBwkNGOphmCpOYCrZeHRVDwbW32qsfTluRuJg6zaqWDGBjVZhw6jqMgOAWLEU4lQ0ebxKZhDzrElnaSNEWiahobPd4ZNA9dqMCb3X1sixxfJqfrcEHg-lvPGSnrqM52BYtljP4kV-Xxh8YI_X82K-uz2zegJHqCRQCCXKPBFFWZaXGRdpUnxNIP-T8GAw0J9SfnwCxGLOig.aw3[..]; HttpOnly; Path=/; SameSite=Lax
+ session=.eJyVkUFOwzAQRe-SNUGxm8RJDoBEEaxAlCJkTeNJY5HYkT1tVRB3xw0NLbBiY_k_zR__Gb9HsKFWertxNUZV1NkauuhipG9_ce1dI8m-ogmQJbxhwGDFeZEAy9OCKSVYljERzqTmTDRJkfPgG9D1PqqeQ1-lqXIIKlAFvl1ZcGoCaNRgtaEKXN3qLZ6j3yWEns71zmk6GFrtybp9pbDDH-DY4CTJ7YP2WIdrkFscR5y0JRjtHom0WfvJ_62nBwkNGOphmCpOYCrZeHRVDwbW32qsfTluRuJg6zaqWDGBjVZhw6jqMgOAWLEU4lQ0ebxKZhDzrElnaSNEWiahobPd4ZNA9dqMCb3X1sixxfJqfrcEHg-lvPGSnrqM52BYtljP4kV-Xxh8YI_X82K-uz2zegJHqCRQCCXKPBFFWZaXGRdpUnxNIP-T8GAw0J9SfnwCxGLOig.aw4Azg.N9hGjeCBaOHLEMDP9UHFCroHQys; HttpOnly; Path=/; SameSite=Lax
```

at body, line 23, column 97, char 1402: expected "…jMjE3ZjA4NjIi.aw⟨3⟩", got "…jMjE3ZjA4NjIi.aw⟨4⟩Azg.QqT3nQWkb8kC…"

body:

```diff
  ⋮
      <link href="/static/css/hookwise-console.css?v=5eb33b94e179" rel="stylesheet">
      <meta name="hookwise-logo-url" content="/static/img/logo.png?v=6bac096cb166">
      <meta name="hookwise-ticket-url-template" content="http://127.0.0.1:38923/v4_6_release/services/system_io/Service/fv_sr100_request.rails?service_recid={ticket_id}">
-     <meta name="csrf-token" content="IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw3[..]">
+     <meta name="csrf-token" content="IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw4Azg.QqT3nQWkb8kCL0FkUz4NNRLt2vU">
      <meta name="hw-account" content="[..]">
      
      <meta name="hw-perms" content="audit:read dashboard:read endpoint:archive endpoint:read endpoint:test endpoint:write history:delete history:read history:retry secret:reveal secret:rotate settings:read settings:write tenantmap:read tenantmap:write user:manage user:read">
  ⋮
  </head>
  
  <body class="" hx-boost="true"
-     hx-headers='{"X-CSRFToken": "IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw3[..]"}'>
+     hx-headers='{"X-CSRFToken": "IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw4Azg.QqT3nQWkb8kCL0FkUz4NNRLt2vU"}'>
      
      
  <svg xmlns="http://www.w3.org/2000/svg" class="hw-sprite" aria-hidden="true" focusable="false">
  ⋮
                  </a>
                  
                  <form action="/logout" method="POST" hx-boost="false" style="display: contents">
-                     <input type="hidden" name="csrf_token" value="IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw3[..]">
+                     <input type="hidden" name="csrf_token" value="IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw4Azg.QqT3nQWkb8kCL0FkUz4NNRLt2vU">
                      <button type="submit" class="nav-link nav-logout">
                          
  <svg class="nav-icon" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true" focusable="false">
  ⋮
```

### 492-delete

Arguments: `DELETE /api/users/40000000-0000-4000-8000-000000000004`

at header set-cookie, line 1, column 467, char 466: expected "…J9SfnwCxGLOig.aw⟨3⟩", got "…J9SfnwCxGLOig.aw⟨4⟩Azg.N9hGjeCBaOHL…"

header set-cookie:

```diff
- session=.eJyVkUFOwzAQRe-SNUGxm8RJDoBEEaxAlCJkTeNJY5HYkT1tVRB3xw0NLbBiY_k_zR__Gb9HsKFWertxNUZV1NkauuhipG9_ce1dI8m-ogmQJbxhwGDFeZEAy9OCKSVYljERzqTmTDRJkfPgG9D1PqqeQ1-lqXIIKlAFvl1ZcGoCaNRgtaEKXN3qLZ6j3yWEns71zmk6GFrtybp9pbDDH-DY4CTJ7YP2WIdrkFscR5y0JRjtHom0WfvJ_62nBwkNGOphmCpOYCrZeHRVDwbW32qsfTluRuJg6zaqWDGBjVZhw6jqMgOAWLEU4lQ0ebxKZhDzrElnaSNEWiahobPd4ZNA9dqMCb3X1sixxfJqfrcEHg-lvPGSnrqM52BYtljP4kV-Xxh8YI_X82K-uz2zegJHqCRQCCXKPBFFWZaXGRdpUnxNIP-T8GAw0J9SfnwCxGLOig.aw3[..]; HttpOnly; Path=/; SameSite=Lax
+ session=.eJyVkUFOwzAQRe-SNUGxm8RJDoBEEaxAlCJkTeNJY5HYkT1tVRB3xw0NLbBiY_k_zR__Gb9HsKFWertxNUZV1NkauuhipG9_ce1dI8m-ogmQJbxhwGDFeZEAy9OCKSVYljERzqTmTDRJkfPgG9D1PqqeQ1-lqXIIKlAFvl1ZcGoCaNRgtaEKXN3qLZ6j3yWEns71zmk6GFrtybp9pbDDH-DY4CTJ7YP2WIdrkFscR5y0JRjtHom0WfvJ_62nBwkNGOphmCpOYCrZeHRVDwbW32qsfTluRuJg6zaqWDGBjVZhw6jqMgOAWLEU4lQ0ebxKZhDzrElnaSNEWiahobPd4ZNA9dqMCb3X1sixxfJqfrcEHg-lvPGSnrqM52BYtljP4kV-Xxh8YI_X82K-uz2zegJHqCRQCCXKPBFFWZaXGRdpUnxNIP-T8GAw0J9SfnwCxGLOig.aw4Azg.N9hGjeCBaOHLEMDP9UHFCroHQys; HttpOnly; Path=/; SameSite=Lax
```

### 493-disable

Arguments: `PATCH /api/users/40000000-0000-4000-8000-000000000003`

at header set-cookie, line 1, column 467, char 466: expected "…J9SfnwCxUzOiw.aw⟨3⟩", got "…J9SfnwCxUzOiw.aw⟨4⟩Azw.Rurari_qCHS0…"

header set-cookie:

```diff
- session=.eJyVkUFOwzAQRe-SNUGxm8RJDoBEEaxAlCJkTeNJY5HYkT1tVRB3xw0NLbBiY_k_zR__Gb9HsKFWertxNUZV1NkauuhipG9_ce1dI8m-ogmQJbxhwGDFeZEAy9OCKSVYljERzqTmTDRJkfPgG9D1PqqeQ1-lqXIIKlAFvl1ZcGoCaNRgtaEKXN3qLZ6j3yWEns71zmk6GFrtybp9pbDDH-DY4CTJ7YP2WIdrkFscR5y0JRjtHom0WfvJ_62nBwkNGOphmCpOYCrZeHRVDwbW32qsfTluRuJg6zaqWDmBjVZhw6jqMgOAWLEU4lQ0ebxKZhDzrElnaSNEWiahobPd4ZNA9dqMCb3X1sixxfJqfrcEHg-lvPGSnrqM52BYtljP4kV-Xxh8YI_X82K-uz2zegJHqCRQCCXKPBFFWZaXGRdpUnxNIP-T8GAw0J9SfnwCxUzOiw.aw3[..]; HttpOnly; Path=/; SameSite=Lax
+ session=.eJyVkUFOwzAQRe-SNUGxm8RJDoBEEaxAlCJkTeNJY5HYkT1tVRB3xw0NLbBiY_k_zR__Gb9HsKFWertxNUZV1NkauuhipG9_ce1dI8m-ogmQJbxhwGDFeZEAy9OCKSVYljERzqTmTDRJkfPgG9D1PqqeQ1-lqXIIKlAFvl1ZcGoCaNRgtaEKXN3qLZ6j3yWEns71zmk6GFrtybp9pbDDH-DY4CTJ7YP2WIdrkFscR5y0JRjtHom0WfvJ_62nBwkNGOphmCpOYCrZeHRVDwbW32qsfTluRuJg6zaqWDmBjVZhw6jqMgOAWLEU4lQ0ebxKZhDzrElnaSNEWiahobPd4ZNA9dqMCb3X1sixxfJqfrcEHg-lvPGSnrqM52BYtljP4kV-Xxh8YI_X82K-uz2zegJHqCRQCCXKPBFFWZaXGRdpUnxNIP-T8GAw0J9SfnwCxUzOiw.aw4Azw.Rurari_qCHS09ITyHt3KQEzLqks; HttpOnly; Path=/; SameSite=Lax
```

### 494-patch-disabled-again

Arguments: `PATCH /api/users/40000000-0000-4000-8000-000000000003`

at header set-cookie, line 1, column 467, char 466: expected "…J-6_PgEvf3Ogw.aw⟨3⟩", got "…J-6_PgEvf3Ogw.aw⟨4⟩Azw.AH3sjSK-YGj2…"

header set-cookie:

```diff
- session=.eJyVkUFOwzAQRe-SNUG2m8RJDoBEEaxAlCIUTeNJY5HYkT1tVRB3xw0NLbBiY_k__T-eGb9HsKG28nbjaozKqLM1dNHFSN_-4tq7piL7iiZAzkTDgcNKiJwBz5KcKyV5mnIZTlYLLhuWZyLkBnS9j8rnUFdpKh2CClSBb1cWnJoAGjVYbagEV7d6i-fot4XQ07neOU2HQKs9WbcvFXb4AxwLnCS5fdAe63ANcovjiJO2BGPcI5E2az_lv_X0IKEBQz0Mk-MEJsvGoyt7MLD-VqP35biZCgdbt1Ep2AQ2WoUNo6qLFABixROIE9lk8YrNIBZpk8ySRsqkYKGgs93hk0D12owdeq-tqcYSy6v53RJEPBTVja_oqUtFBoani_UsXmT3ucEH_ng9z-e727OoJ3CEqgKKSi6LjMm8KIrLVMiE5V8TVP_p8BAw0J-6_PgEvf3Ogw.aw3[..]; HttpOnly; Path=/; SameSite=Lax
+ session=.eJyVkUFOwzAQRe-SNUG2m8RJDoBEEaxAlCIUTeNJY5HYkT1tVRB3xw0NLbBiY_k__T-eGb9HsKG28nbjaozKqLM1dNHFSN_-4tq7piL7iiZAzkTDgcNKiJwBz5KcKyV5mnIZTlYLLhuWZyLkBnS9j8rnUFdpKh2CClSBb1cWnJoAGjVYbagEV7d6i-fot4XQ07neOU2HQKs9WbcvFXb4AxwLnCS5fdAe63ANcovjiJO2BGPcI5E2az_lv_X0IKEBQz0Mk-MEJsvGoyt7MLD-VqP35biZCgdbt1Ep2AQ2WoUNo6qLFABixROIE9lk8YrNIBZpk8ySRsqkYKGgs93hk0D12owdeq-tqcYSy6v53RJEPBTVja_oqUtFBoani_UsXmT3ucEH_ng9z-e727OoJ3CEqgKKSi6LjMm8KIrLVMiE5V8TVP_p8BAw0J-6_PgEvf3Ogw.aw4Azw.AH3sjSK-YGj2BTflPAKhF-oyask; HttpOnly; Path=/; SameSite=Lax
```

### 495-delete-viewer-denied

Arguments: `DELETE /api/users/40000000-0000-4000-8000-000000000003`

at header set-cookie, line 1, column 389, char 388: expected "…uf_X8_ALNfozv.aw⟨3⟩", got "…uf_X8_ALNfozv.aw⟨4⟩A0A.c3EQUwfulZwp…"

header set-cookie:

```diff
- session=.eJyVj0FPxCAUhP8L560pXUqhNzXezKqbqAdjCIXHltgFFqira_zvdlebmHjyON_LzJv5QHLMvUh-jApQiwav5IAWJ3r4i1WKRmT_Am6CROFa07o2YDpCSKcZLQ03VU2ZqTsCuCLAmcaTL0DcJtQ-IS1T33kZdRtB6ukCTgdvXZ51b1P28X2WCXK2bpNmncFJl7cyfIPnn2gBwasetRWewWj1VJFVtVRsWRXSUFqQsiFFp7EuNGVlSSrSYUOn1OiH48pXC3uIp68pWe_EKWP9cI93b2EtiovNzeNypYfrcXclzy85dTasVnvl727xgZiw_2VNWcYMWsiMWtxwWjaMc37GmoYQShZoTBDFfzoeDU5uf_X8_ALNfozv.aw3[..]; HttpOnly; Path=/; SameSite=Lax
+ session=.eJyVj0FPxCAUhP8L560pXUqhNzXezKqbqAdjCIXHltgFFqira_zvdlebmHjyON_LzJv5QHLMvUh-jApQiwav5IAWJ3r4i1WKRmT_Am6CROFa07o2YDpCSKcZLQ03VU2ZqTsCuCLAmcaTL0DcJtQ-IS1T33kZdRtB6ukCTgdvXZ51b1P28X2WCXK2bpNmncFJl7cyfIPnn2gBwasetRWewWj1VJFVtVRsWRXSUFqQsiFFp7EuNGVlSSrSYUOn1OiH48pXC3uIp68pWe_EKWP9cI93b2EtiovNzeNypYfrcXclzy85dTasVnvl727xgZiw_2VNWcYMWsiMWtxwWjaMc37GmoYQShZoTBDFfzoeDU5uf_X8_ALNfozv.aw4A0A.c3EQUwfulZwpMxC24LDP3vAxmTc; HttpOnly; Path=/; SameSite=Lax
```

### 496-users-list-final

Arguments: `GET /api/users`

at header set-cookie, line 1, column 467, char 466: expected "…J-6_PgEvufOhA.aw⟨3⟩", got "…J-6_PgEvufOhA.aw⟨4⟩A0A.f6tfU5xrBCkV…"

header set-cookie:

```diff
- session=.eJyVkUFOwzAQRe-SNUGxm8RJDoBEEaxAlCJkTeNJY5HYkT1tVRB3xw0NLbBiY_k__T-eGb9HsKFWertxNUZV1NkauuhipG9_ce1dI8m-ogmQJbxhwGDFeZEAy9OCKSVYljERzqTmTDRJkfOQG9D1PqqeQ12lqXIIKlAFvl1ZcGoCaNRgtaEKXN3qLZ6j3xZCT-d65zQdAq32ZN2-UtjhD3AscJLk9kF7rMM1yC2OI07aEoxxj0TarP2U_9bTg4QGDPUwTI4TmCwbj67qwcD6W43el-NmJA62bqOKswlstAobRlWXGQDEiqUQp6LJ41Uyg5hnTTpLGyHSMgkFne0OnwSq12bs0HttjRxLLK_md0vg8VDKGy_pqct4DoZli_UsXuT3hcEH9ng9L-a727OoJ3CESgJFFRNlnoiiLMvLjIs0Kb4mkP_p8BAw0J-6_PgEvufOhA.aw3[..]; HttpOnly; Path=/; SameSite=Lax
+ session=.eJyVkUFOwzAQRe-SNUGxm8RJDoBEEaxAlCJkTeNJY5HYkT1tVRB3xw0NLbBiY_k__T-eGb9HsKFWertxNUZV1NkauuhipG9_ce1dI8m-ogmQJbxhwGDFeZEAy9OCKSVYljERzqTmTDRJkfOQG9D1PqqeQ12lqXIIKlAFvl1ZcGoCaNRgtaEKXN3qLZ6j3xZCT-d65zQdAq32ZN2-UtjhD3AscJLk9kF7rMM1yC2OI07aEoxxj0TarP2U_9bTg4QGDPUwTI4TmCwbj67qwcD6W43el-NmJA62bqOKswlstAobRlWXGQDEiqUQp6LJ41Uyg5hnTTpLGyHSMgkFne0OnwSq12bs0HttjRxLLK_md0vg8VDKGy_pqct4DoZli_UsXuT3hcEH9ng9L-a727OoJ3CESgJFFRNlnoiiLMvLjIs0Kb4mkP_p8BAw0J-6_PgEvufOhA.aw4A0A.f6tfU5xrBCkVuTEBCcKSUgp8IV8; HttpOnly; Path=/; SameSite=Lax
```

### 500-settings-admin

Arguments: `GET /settings`

at header set-cookie, line 1, column 467, char 466: expected "…J-6_PgEvufOhA.aw⟨3⟩", got "…J-6_PgEvufOhA.aw⟨4⟩A0A.f6tfU5xrBCkV…"

header set-cookie:

```diff
- session=.eJyVkUFOwzAQRe-SNUGxm8RJDoBEEaxAlCJkTeNJY5HYkT1tVRB3xw0NLbBiY_k__T-eGb9HsKFWertxNUZV1NkauuhipG9_ce1dI8m-ogmQJbxhwGDFeZEAy9OCKSVYljERzqTmTDRJkfOQG9D1PqqeQ12lqXIIKlAFvl1ZcGoCaNRgtaEKXN3qLZ6j3xZCT-d65zQdAq32ZN2-UtjhD3AscJLk9kF7rMM1yC2OI07aEoxxj0TarP2U_9bTg4QGDPUwTI4TmCwbj67qwcD6W43el-NmJA62bqOKswlstAobRlWXGQDEiqUQp6LJ41Uyg5hnTTpLGyHSMgkFne0OnwSq12bs0HttjRxLLK_md0vg8VDKGy_pqct4DoZli_UsXuT3hcEH9ng9L-a727OoJ3CESgJFFRNlnoiiLMvLjIs0Kb4mkP_p8BAw0J-6_PgEvufOhA.aw3[..]; HttpOnly; Path=/; SameSite=Lax
+ session=.eJyVkUFOwzAQRe-SNUGxm8RJDoBEEaxAlCJkTeNJY5HYkT1tVRB3xw0NLbBiY_k__T-eGb9HsKFWertxNUZV1NkauuhipG9_ce1dI8m-ogmQJbxhwGDFeZEAy9OCKSVYljERzqTmTDRJkfOQG9D1PqqeQ12lqXIIKlAFvl1ZcGoCaNRgtaEKXN3qLZ6j3xZCT-d65zQdAq32ZN2-UtjhD3AscJLk9kF7rMM1yC2OI07aEoxxj0TarP2U_9bTg4QGDPUwTI4TmCwbj67qwcD6W43el-NmJA62bqOKswlstAobRlWXGQDEiqUQp6LJ41Uyg5hnTTpLGyHSMgkFne0OnwSq12bs0HttjRxLLK_md0vg8VDKGy_pqct4DoZli_UsXuT3hcEH9ng9L-a727OoJ3CESgJFFRNlnoiiLMvLjIs0Kb4mkP_p8BAw0J-6_PgEvufOhA.aw4A0A.f6tfU5xrBCkVuTEBCcKSUgp8IV8; HttpOnly; Path=/; SameSite=Lax
```

at body, line 23, column 97, char 1402: expected "…jMjE3ZjA4NjIi.aw⟨3⟩", got "…jMjE3ZjA4NjIi.aw⟨4⟩A0A.jiJiyPm1eopi…"

body:

```diff
  ⋮
      <link href="/static/css/hookwise-console.css?v=5eb33b94e179" rel="stylesheet">
      <meta name="hookwise-logo-url" content="/static/img/logo.png?v=6bac096cb166">
      <meta name="hookwise-ticket-url-template" content="http://127.0.0.1:38923/v4_6_release/services/system_io/Service/fv_sr100_request.rails?service_recid={ticket_id}">
-     <meta name="csrf-token" content="IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw3[..]">
+     <meta name="csrf-token" content="IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw4A0A.jiJiyPm1eopihhIT7CLgDosZTEg">
      <meta name="hw-account" content="[..]">
      
      <meta name="hw-perms" content="audit:read dashboard:read endpoint:archive endpoint:read endpoint:test endpoint:write history:delete history:read history:retry secret:reveal secret:rotate settings:read settings:write tenantmap:read tenantmap:write user:manage user:read">
  ⋮
  </head>
  
  <body class="" hx-boost="true"
-     hx-headers='{"X-CSRFToken": "IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw3[..]"}'>
+     hx-headers='{"X-CSRFToken": "IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw4A0A.jiJiyPm1eopihhIT7CLgDosZTEg"}'>
      
      
  <svg xmlns="http://www.w3.org/2000/svg" class="hw-sprite" aria-hidden="true" focusable="false">
  ⋮
                  </a>
                  
                  <form action="/logout" method="POST" hx-boost="false" style="display: contents">
-                     <input type="hidden" name="csrf_token" value="IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw3[..]">
+                     <input type="hidden" name="csrf_token" value="IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw4A0A.jiJiyPm1eopihhIT7CLgDosZTEg">
                      <button type="submit" class="nav-link nav-logout">
                          
  <svg class="nav-icon" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true" focusable="false">
  ⋮
              <div class="card-body p-4">
                  <form action="/settings/update" method="POST"
                      data-braucht="settings:write" data-braucht-modus="sperren">
-                     <input type="hidden" name="csrf_token" value="IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw3[..]" />
+                     <input type="hidden" name="csrf_token" value="IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw4A0A.jiJiyPm1eopihhIT7CLgDosZTEg" />
  
                      <div class="mb-4">
                          <label for="log_retention_days"
  ⋮
```

### 501-settings-viewer

Arguments: `GET /settings`

at header set-cookie, line 1, column 389, char 388: expected "…uf_X8_ALNfozv.aw⟨3⟩", got "…uf_X8_ALNfozv.aw⟨4⟩A0Q.avzrmzo94z86…"

header set-cookie:

```diff
- session=.eJyVj0FPxCAUhP8L560pXUqhNzXezKqbqAdjCIXHltgFFqira_zvdlebmHjyON_LzJv5QHLMvUh-jApQiwav5IAWJ3r4i1WKRmT_Am6CROFa07o2YDpCSKcZLQ03VU2ZqTsCuCLAmcaTL0DcJtQ-IS1T33kZdRtB6ukCTgdvXZ51b1P28X2WCXK2bpNmncFJl7cyfIPnn2gBwasetRWewWj1VJFVtVRsWRXSUFqQsiFFp7EuNGVlSSrSYUOn1OiH48pXC3uIp68pWe_EKWP9cI93b2EtiovNzeNypYfrcXclzy85dTasVnvl727xgZiw_2VNWcYMWsiMWtxwWjaMc37GmoYQShZoTBDFfzoeDU5uf_X8_ALNfozv.aw3[..]; HttpOnly; Path=/; SameSite=Lax
+ session=.eJyVj0FPxCAUhP8L560pXUqhNzXezKqbqAdjCIXHltgFFqira_zvdlebmHjyON_LzJv5QHLMvUh-jApQiwav5IAWJ3r4i1WKRmT_Am6CROFa07o2YDpCSKcZLQ03VU2ZqTsCuCLAmcaTL0DcJtQ-IS1T33kZdRtB6ukCTgdvXZ51b1P28X2WCXK2bpNmncFJl7cyfIPnn2gBwasetRWewWj1VJFVtVRsWRXSUFqQsiFFp7EuNGVlSSrSYUOn1OiH48pXC3uIp68pWe_EKWP9cI93b2EtiovNzeNypYfrcXclzy85dTasVnvl727xgZiw_2VNWcYMWsiMWtxwWjaMc37GmoYQShZoTBDFfzoeDU5uf_X8_ALNfozv.aw4A0Q.avzrmzo94z86YqJE0dWDYioqkf0; HttpOnly; Path=/; SameSite=Lax
```

at body, line 23, column 97, char 1402: expected "…lMTI0ZTk4ZDEi.aw⟨3⟩", got "…lMTI0ZTk4ZDEi.aw⟨4⟩A0Q.opQAcREJsQ3p…"

body:

```diff
  ⋮
      <link href="/static/css/hookwise-console.css?v=5eb33b94e179" rel="stylesheet">
      <meta name="hookwise-logo-url" content="/static/img/logo.png?v=6bac096cb166">
      <meta name="hookwise-ticket-url-template" content="http://127.0.0.1:38923/v4_6_release/services/system_io/Service/fv_sr100_request.rails?service_recid={ticket_id}">
-     <meta name="csrf-token" content="IjRjMTVkNjU1ZmVmYjQ0NGJkODYwZjlmMjU2OGY1YjRlMTI0ZTk4ZDEi.aw3[..]">
+     <meta name="csrf-token" content="IjRjMTVkNjU1ZmVmYjQ0NGJkODYwZjlmMjU2OGY1YjRlMTI0ZTk4ZDEi.aw4A0Q.opQAcREJsQ3p8PCE3xMtjmQvqDA">
      <meta name="hw-account" content="[..]">
      
      <meta name="hw-perms" content="dashboard:read endpoint:read history:read settings:read tenantmap:read">
  ⋮
  </head>
  
  <body class="" hx-boost="true"
-     hx-headers='{"X-CSRFToken": "IjRjMTVkNjU1ZmVmYjQ0NGJkODYwZjlmMjU2OGY1YjRlMTI0ZTk4ZDEi.aw3[..]"}'>
+     hx-headers='{"X-CSRFToken": "IjRjMTVkNjU1ZmVmYjQ0NGJkODYwZjlmMjU2OGY1YjRlMTI0ZTk4ZDEi.aw4A0Q.opQAcREJsQ3p8PCE3xMtjmQvqDA"}'>
      
      
  <svg xmlns="http://www.w3.org/2000/svg" class="hw-sprite" aria-hidden="true" focusable="false">
  ⋮
                  </a>
                  
                  <form action="/logout" method="POST" hx-boost="false" style="display: contents">
-                     <input type="hidden" name="csrf_token" value="IjRjMTVkNjU1ZmVmYjQ0NGJkODYwZjlmMjU2OGY1YjRlMTI0ZTk4ZDEi.aw3[..]">
+                     <input type="hidden" name="csrf_token" value="IjRjMTVkNjU1ZmVmYjQ0NGJkODYwZjlmMjU2OGY1YjRlMTI0ZTk4ZDEi.aw4A0Q.opQAcREJsQ3p8PCE3xMtjmQvqDA">
                      <button type="submit" class="nav-link nav-logout">
                          
  <svg class="nav-icon" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true" focusable="false">
  ⋮
              <div class="card-body p-4">
                  <form action="/settings/update" method="POST"
                      data-braucht="settings:write" data-braucht-modus="sperren">
-                     <input type="hidden" name="csrf_token" value="IjRjMTVkNjU1ZmVmYjQ0NGJkODYwZjlmMjU2OGY1YjRlMTI0ZTk4ZDEi.aw3[..]" />
+                     <input type="hidden" name="csrf_token" value="IjRjMTVkNjU1ZmVmYjQ0NGJkODYwZjlmMjU2OGY1YjRlMTI0ZTk4ZDEi.aw4A0Q.opQAcREJsQ3p8PCE3xMtjmQvqDA" />
  
                      <div class="mb-4">
                          <label for="log_retention_days"
  ⋮
```

### 503-update-settings-viewer

Arguments: `POST /settings/update`

at header set-cookie, line 1, column 389, char 388: expected "…uf_X8_ALNfozv.aw⟨3⟩", got "…uf_X8_ALNfozv.aw⟨4⟩A0g.fYsBxu5FCopN…"

header set-cookie:

```diff
- session=.eJyVj0FPxCAUhP8L560pXUqhNzXezKqbqAdjCIXHltgFFqira_zvdlebmHjyON_LzJv5QHLMvUh-jApQiwav5IAWJ3r4i1WKRmT_Am6CROFa07o2YDpCSKcZLQ03VU2ZqTsCuCLAmcaTL0DcJtQ-IS1T33kZdRtB6ukCTgdvXZ51b1P28X2WCXK2bpNmncFJl7cyfIPnn2gBwasetRWewWj1VJFVtVRsWRXSUFqQsiFFp7EuNGVlSSrSYUOn1OiH48pXC3uIp68pWe_EKWP9cI93b2EtiovNzeNypYfrcXclzy85dTasVnvl727xgZiw_2VNWcYMWsiMWtxwWjaMc37GmoYQShZoTBDFfzoeDU5uf_X8_ALNfozv.aw3[..]; HttpOnly; Path=/; SameSite=Lax
+ session=.eJyVj0FPxCAUhP8L560pXUqhNzXezKqbqAdjCIXHltgFFqira_zvdlebmHjyON_LzJv5QHLMvUh-jApQiwav5IAWJ3r4i1WKRmT_Am6CROFa07o2YDpCSKcZLQ03VU2ZqTsCuCLAmcaTL0DcJtQ-IS1T33kZdRtB6ukCTgdvXZ51b1P28X2WCXK2bpNmncFJl7cyfIPnn2gBwasetRWewWj1VJFVtVRsWRXSUFqQsiFFp7EuNGVlSSrSYUOn1OiH48pXC3uIp68pWe_EKWP9cI93b2EtiovNzeNypYfrcXclzy85dTasVnvl727xgZiw_2VNWcYMWsiMWtxwWjaMc37GmoYQShZoTBDFfzoeDU5uf_X8_ALNfozv.aw4A0g.fYsBxu5FCopNukF2QHgZxQ54C1Q; HttpOnly; Path=/; SameSite=Lax
```

### 504-update-settings-zero

Arguments: `POST /settings/update`

at header set-cookie, line 1, column 560, char 559: expected "…B06fLlN2pI7vU.aw⟨3⟩", got "…B06fLlN2pI7vU.aw⟨4⟩A0w.oMLXkyqPQysx…"

header set-cookie:

```diff
- session=.eJyVkt1u1DAQhV_F8nVTxd78PwASS-EKRClaWZN48qMmdmRPulqqvjvetOkucMVNkvPlnPGM7Weu2hF8j55XP585o_DiGkyHjt_wO9sxh4SGBmvYtHhiNTJgx96OyMwy1eiYbZmGkw9_6IhomGBgNNtlaXzLDy-HGw4L9crbxTXIKz7aBkb-Sn_9ixvvWkX2EU2AIpatAAG1lEUMIksKoXUu0lTk4Rk3UuRtXGQy5GZ003mGUFcPVDkEHagOo9UWnN4AGj3bwVAFrumHJ7xGf1sIPV3roxvoHOgHT9adKo0j_gHeClwkuVPQHpvwGeQTriNu2hKscY9Eg-n8ln_X24LhAMDQBPPmuIDNsnh01QQGune1eg9vO6Nwtk3PKyk2sAw67DDqpkwBINIigSjJ2yyq4x1EMm2TXdLmeVLGoaAL5x3coKfBrB16H26EWks8fNh_eQAZzaX65BX9GFOZgRHpfbeL7rOvhcFv4vvHfbE_fr6KegJHqBWEGyfyMovzoizL21TmSVy8TqD-p8NzwMB06fLlN2pI7vU.aw3[..]; HttpOnly; Path=/; SameSite=Lax
+ session=.eJyVkt1u1DAQhV_F8nVTxd78PwASS-EKRClaWZN48qMmdmRPulqqvjvetOkucMVNkvPlnPGM7Weu2hF8j55XP585o_DiGkyHjt_wO9sxh4SGBmvYtHhiNTJgx96OyMwy1eiYbZmGkw9_6IhomGBgNNtlaXzLDy-HGw4L9crbxTXIKz7aBkb-Sn_9ixvvWkX2EU2AIpatAAG1lEUMIksKoXUu0lTk4Rk3UuRtXGQy5GZ003mGUFcPVDkEHagOo9UWnN4AGj3bwVAFrumHJ7xGf1sIPV3roxvoHOgHT9adKo0j_gHeClwkuVPQHpvwGeQTriNu2hKscY9Eg-n8ln_X24LhAMDQBPPmuIDNsnh01QQGune1eg9vO6Nwtk3PKyk2sAw67DDqpkwBINIigSjJ2yyq4x1EMm2TXdLmeVLGoaAL5x3coKfBrB16H26EWks8fNh_eQAZzaX65BX9GFOZgRHpfbeL7rOvhcFv4vvHfbE_fr6KegJHqBWEGyfyMovzoizL21TmSVy8TqD-p8NzwMB06fLlN2pI7vU.aw4A0w.oMLXkyqPQysxJ8QisMWLkaoME9M; HttpOnly; Path=/; SameSite=Lax
```

### 505-update-settings-nan

Arguments: `POST /settings/update`

at header set-cookie, line 1, column 560, char 559: expected "…B06fLlN2pI7vU.aw⟨3⟩", got "…B06fLlN2pI7vU.aw⟨4⟩A0w.oMLXkyqPQysx…"

header set-cookie:

```diff
- session=.eJyVkt1u1DAQhV_F8nVTxd78PwASS-EKRClaWZN48qMmdmRPulqqvjvetOkucMVNkvPlnPGM7Weu2hF8j55XP585o_DiGkyHjt_wO9sxh4SGBmvYtHhiNTJgx96OyMwy1eiYbZmGkw9_6IhomGBgNNtlaXzLDy-HGw4L9crbxTXIKz7aBkb-Sn_9ixvvWkX2EU2AIpatAAG1lEUMIksKoXUu0lTk4Rk3UuRtXGQy5GZ003mGUFcPVDkEHagOo9UWnN4AGj3bwVAFrumHJ7xGf1sIPV3roxvoHOgHT9adKo0j_gHeClwkuVPQHpvwGeQTriNu2hKscY9Eg-n8ln_X24LhAMDQBPPmuIDNsnh01QQGune1eg9vO6Nwtk3PKyk2sAw67DDqpkwBINIigSjJ2yyq4x1EMm2TXdLmeVLGoaAL5x3coKfBrB16H26EWks8fNh_eQAZzaX65BX9GFOZgRHpfbeL7rOvhcFv4vvHfbE_fr6KegJHqBWEGyfyMovzoizL21TmSVy8TqD-p8NzwMB06fLlN2pI7vU.aw3[..]; HttpOnly; Path=/; SameSite=Lax
+ session=.eJyVkt1u1DAQhV_F8nVTxd78PwASS-EKRClaWZN48qMmdmRPulqqvjvetOkucMVNkvPlnPGM7Weu2hF8j55XP585o_DiGkyHjt_wO9sxh4SGBmvYtHhiNTJgx96OyMwy1eiYbZmGkw9_6IhomGBgNNtlaXzLDy-HGw4L9crbxTXIKz7aBkb-Sn_9ixvvWkX2EU2AIpatAAG1lEUMIksKoXUu0lTk4Rk3UuRtXGQy5GZ003mGUFcPVDkEHagOo9UWnN4AGj3bwVAFrumHJ7xGf1sIPV3roxvoHOgHT9adKo0j_gHeClwkuVPQHpvwGeQTriNu2hKscY9Eg-n8ln_X24LhAMDQBPPmuIDNsnh01QQGune1eg9vO6Nwtk3PKyk2sAw67DDqpkwBINIigSjJ2yyq4x1EMm2TXdLmeVLGoaAL5x3coKfBrB16H26EWks8fNh_eQAZzaX65BX9GFOZgRHpfbeL7rOvhcFv4vvHfbE_fr6KegJHqBWEGyfyMovzoizL21TmSVy8TqD-p8NzwMB06fLlN2pI7vU.aw4A0w.oMLXkyqPQysxJ8QisMWLkaoME9M; HttpOnly; Path=/; SameSite=Lax
```

### 506-update-settings

Arguments: `POST /settings/update`

at header set-cookie, line 1, column 531, char 530: expected "…8Ml5ctf5rDlRA.aw⟨3⟩", got "…8Ml5ctf5rDlRA.aw⟨4⟩A0w.nbJr3qzcxqpl…"

header set-cookie:

```diff
- session=.eJyVktFumzAUhl8l83WZsAMYeIBJS7XdbNO6ThE6sQ_BKtjIPrTKqr77HBKatLvaDfB_nP_497GfWdP2EDoMrP79zFYUX2zAEGCP7IZ9QyJj92E1jRoI9SpMSsW_7dT3hw9s-7K9YTBR1wQ3eYWsZr1T0LMT_fMvVsG3DbkHtBHyVLQcOOyEKFPgRVZyrSXPcy7jM1WCyzYtCxF9I_rhGDH21YZqj6Aj1TH5zoHXC0CrR2cs1eBVZx7xGr0vIQx0rZ-8oaOhM4GcP9Qae3wDzg0ukvwh6oAqfkb5iPMWF-0IZns4z3Dxv-plQUILlgYYl4oLWEqmgL4ewJ5OZVZz7fY8mQZHpzpWC76Ayeg4YdSqygEg0TyDJJNtkezSNSQib7N11kqZVWls6F1_PCTQg7FzwhCMs83c4v7T5us9iGSsmtvQ0K8-FwVYnt_t18ld8b20-IP__LwpN09frqyBwMf70kC8UFxWRSrLqqo-5kJmaXnaQfM_CY8GC8Ml5ctf5rDlRA.aw3[..]; HttpOnly; Path=/; SameSite=Lax
+ session=.eJyVktFumzAUhl8l83WZsAMYeIBJS7XdbNO6ThE6sQ_BKtjIPrTKqr77HBKatLvaDfB_nP_497GfWdP2EDoMrP79zFYUX2zAEGCP7IZ9QyJj92E1jRoI9SpMSsW_7dT3hw9s-7K9YTBR1wQ3eYWsZr1T0LMT_fMvVsG3DbkHtBHyVLQcOOyEKFPgRVZyrSXPcy7jM1WCyzYtCxF9I_rhGDH21YZqj6Aj1TH5zoHXC0CrR2cs1eBVZx7xGr0vIQx0rZ-8oaOhM4GcP9Qae3wDzg0ukvwh6oAqfkb5iPMWF-0IZns4z3Dxv-plQUILlgYYl4oLWEqmgL4ewJ5OZVZz7fY8mQZHpzpWC76Ayeg4YdSqygEg0TyDJJNtkezSNSQib7N11kqZVWls6F1_PCTQg7FzwhCMs83c4v7T5us9iGSsmtvQ0K8-FwVYnt_t18ld8b20-IP__LwpN09frqyBwMf70kC8UFxWRSrLqqo-5kJmaXnaQfM_CY8GC8Ml5ctf5rDlRA.aw4A0w.nbJr3qzcxqplHOMq6dxxSz_Q87o; HttpOnly; Path=/; SameSite=Lax
```

### 507-settings-after-update

Arguments: `GET /settings`

at header set-cookie, line 1, column 467, char 466: expected "…J-6_PgEvufOhA.aw⟨3⟩", got "…J-6_PgEvufOhA.aw⟨4⟩A1A.2yU6tQ7_nr0D…"

header set-cookie:

```diff
- session=.eJyVkUFOwzAQRe-SNUGxm8RJDoBEEaxAlCJkTeNJY5HYkT1tVRB3xw0NLbBiY_k__T-eGb9HsKFWertxNUZV1NkauuhipG9_ce1dI8m-ogmQJbxhwGDFeZEAy9OCKSVYljERzqTmTDRJkfOQG9D1PqqeQ12lqXIIKlAFvl1ZcGoCaNRgtaEKXN3qLZ6j3xZCT-d65zQdAq32ZN2-UtjhD3AscJLk9kF7rMM1yC2OI07aEoxxj0TarP2U_9bTg4QGDPUwTI4TmCwbj67qwcD6W43el-NmJA62bqOKswlstAobRlWXGQDEiqUQp6LJ41Uyg5hnTTpLGyHSMgkFne0OnwSq12bs0HttjRxLLK_md0vg8VDKGy_pqct4DoZli_UsXuT3hcEH9ng9L-a727OoJ3CESgJFFRNlnoiiLMvLjIs0Kb4mkP_p8BAw0J-6_PgEvufOhA.aw3[..]; HttpOnly; Path=/; SameSite=Lax
+ session=.eJyVkUFOwzAQRe-SNUGxm8RJDoBEEaxAlCJkTeNJY5HYkT1tVRB3xw0NLbBiY_k__T-eGb9HsKFWertxNUZV1NkauuhipG9_ce1dI8m-ogmQJbxhwGDFeZEAy9OCKSVYljERzqTmTDRJkfOQG9D1PqqeQ12lqXIIKlAFvl1ZcGoCaNRgtaEKXN3qLZ6j3xZCT-d65zQdAq32ZN2-UtjhD3AscJLk9kF7rMM1yC2OI07aEoxxj0TarP2U_9bTg4QGDPUwTI4TmCwbj67qwcD6W43el-NmJA62bqOKswlstAobRlWXGQDEiqUQp6LJ41Uyg5hnTTpLGyHSMgkFne0OnwSq12bs0HttjRxLLK_md0vg8VDKGy_pqct4DoZli_UsXuT3hcEH9ng9L-a727OoJ3CESgJFFRNlnoiiLMvLjIs0Kb4mkP_p8BAw0J-6_PgEvufOhA.aw4A1A.2yU6tQ7_nr0Ds6VtcUzgS9JoyMY; HttpOnly; Path=/; SameSite=Lax
```

at body, line 23, column 97, char 1402: expected "…jMjE3ZjA4NjIi.aw⟨3⟩", got "…jMjE3ZjA4NjIi.aw⟨4⟩A1A.I_lx25W_C1n3…"

body:

```diff
  ⋮
      <link href="/static/css/hookwise-console.css?v=5eb33b94e179" rel="stylesheet">
      <meta name="hookwise-logo-url" content="/static/img/logo.png?v=6bac096cb166">
      <meta name="hookwise-ticket-url-template" content="http://127.0.0.1:38923/v4_6_release/services/system_io/Service/fv_sr100_request.rails?service_recid={ticket_id}">
-     <meta name="csrf-token" content="IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw3[..]">
+     <meta name="csrf-token" content="IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw4A1A.I_lx25W_C1n360VInRPp6c__xvE">
      <meta name="hw-account" content="[..]">
      
      <meta name="hw-perms" content="audit:read dashboard:read endpoint:archive endpoint:read endpoint:test endpoint:write history:delete history:read history:retry secret:reveal secret:rotate settings:read settings:write tenantmap:read tenantmap:write user:manage user:read">
  ⋮
  </head>
  
  <body class="" hx-boost="true"
-     hx-headers='{"X-CSRFToken": "IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw3[..]"}'>
+     hx-headers='{"X-CSRFToken": "IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw4A1A.I_lx25W_C1n360VInRPp6c__xvE"}'>
      
      
  <svg xmlns="http://www.w3.org/2000/svg" class="hw-sprite" aria-hidden="true" focusable="false">
  ⋮
                  </a>
                  
                  <form action="/logout" method="POST" hx-boost="false" style="display: contents">
-                     <input type="hidden" name="csrf_token" value="IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw3[..]">
+                     <input type="hidden" name="csrf_token" value="IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw4A1A.I_lx25W_C1n360VInRPp6c__xvE">
                      <button type="submit" class="nav-link nav-logout">
                          
  <svg class="nav-icon" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true" focusable="false">
  ⋮
              <div class="card-body p-4">
                  <form action="/settings/update" method="POST"
                      data-braucht="settings:write" data-braucht-modus="sperren">
-                     <input type="hidden" name="csrf_token" value="IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw3[..]" />
+                     <input type="hidden" name="csrf_token" value="IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw4A1A.I_lx25W_C1n360VInRPp6c__xvE" />
  
                      <div class="mb-4">
                          <label for="log_retention_days"
  ⋮
```

### 508-maintenance-page-viewer

Arguments: `GET /admin/maintenance`

at header set-cookie, line 1, column 389, char 388: expected "…uf_X8_ALNfozv.aw⟨3⟩", got "…uf_X8_ALNfozv.aw⟨4⟩A1A.lvaHOpP2mYxw…"

header set-cookie:

```diff
- session=.eJyVj0FPxCAUhP8L560pXUqhNzXezKqbqAdjCIXHltgFFqira_zvdlebmHjyON_LzJv5QHLMvUh-jApQiwav5IAWJ3r4i1WKRmT_Am6CROFa07o2YDpCSKcZLQ03VU2ZqTsCuCLAmcaTL0DcJtQ-IS1T33kZdRtB6ukCTgdvXZ51b1P28X2WCXK2bpNmncFJl7cyfIPnn2gBwasetRWewWj1VJFVtVRsWRXSUFqQsiFFp7EuNGVlSSrSYUOn1OiH48pXC3uIp68pWe_EKWP9cI93b2EtiovNzeNypYfrcXclzy85dTasVnvl727xgZiw_2VNWcYMWsiMWtxwWjaMc37GmoYQShZoTBDFfzoeDU5uf_X8_ALNfozv.aw3[..]; HttpOnly; Path=/; SameSite=Lax
+ session=.eJyVj0FPxCAUhP8L560pXUqhNzXezKqbqAdjCIXHltgFFqira_zvdlebmHjyON_LzJv5QHLMvUh-jApQiwav5IAWJ3r4i1WKRmT_Am6CROFa07o2YDpCSKcZLQ03VU2ZqTsCuCLAmcaTL0DcJtQ-IS1T33kZdRtB6ukCTgdvXZ51b1P28X2WCXK2bpNmncFJl7cyfIPnn2gBwasetRWewWj1VJFVtVRsWRXSUFqQsiFFp7EuNGVlSSrSYUOn1OiH48pXC3uIp68pWe_EKWP9cI93b2EtiovNzeNypYfrcXclzy85dTasVnvl727xgZiw_2VNWcYMWsiMWtxwWjaMc37GmoYQShZoTBDFfzoeDU5uf_X8_ALNfozv.aw4A1A.lvaHOpP2mYxwSadh5u1_DuDUTDg; HttpOnly; Path=/; SameSite=Lax
```

at body, line 23, column 97, char 1405: expected "…lMTI0ZTk4ZDEi.aw⟨3⟩", got "…lMTI0ZTk4ZDEi.aw⟨4⟩A1A.RbtxPteUdzMw…"

body:

```diff
  ⋮
      <link href="/static/css/hookwise-console.css?v=5eb33b94e179" rel="stylesheet">
      <meta name="hookwise-logo-url" content="/static/img/logo.png?v=6bac096cb166">
      <meta name="hookwise-ticket-url-template" content="http://127.0.0.1:38923/v4_6_release/services/system_io/Service/fv_sr100_request.rails?service_recid={ticket_id}">
-     <meta name="csrf-token" content="IjRjMTVkNjU1ZmVmYjQ0NGJkODYwZjlmMjU2OGY1YjRlMTI0ZTk4ZDEi.aw3[..]">
+     <meta name="csrf-token" content="IjRjMTVkNjU1ZmVmYjQ0NGJkODYwZjlmMjU2OGY1YjRlMTI0ZTk4ZDEi.aw4A1A.RbtxPteUdzMw7LNKxOF2_DXfB-s">
      <meta name="hw-account" content="[..]">
      
      <meta name="hw-perms" content="dashboard:read endpoint:read history:read settings:read tenantmap:read">
  ⋮
  </head>
  
  <body class="" hx-boost="true"
-     hx-headers='{"X-CSRFToken": "IjRjMTVkNjU1ZmVmYjQ0NGJkODYwZjlmMjU2OGY1YjRlMTI0ZTk4ZDEi.aw3[..]"}'>
+     hx-headers='{"X-CSRFToken": "IjRjMTVkNjU1ZmVmYjQ0NGJkODYwZjlmMjU2OGY1YjRlMTI0ZTk4ZDEi.aw4A1A.RbtxPteUdzMw7LNKxOF2_DXfB-s"}'>
      
      
  <svg xmlns="http://www.w3.org/2000/svg" class="hw-sprite" aria-hidden="true" focusable="false">
  ⋮
                  </a>
                  
                  <form action="/logout" method="POST" hx-boost="false" style="display: contents">
-                     <input type="hidden" name="csrf_token" value="IjRjMTVkNjU1ZmVmYjQ0NGJkODYwZjlmMjU2OGY1YjRlMTI0ZTk4ZDEi.aw3[..]">
+                     <input type="hidden" name="csrf_token" value="IjRjMTVkNjU1ZmVmYjQ0NGJkODYwZjlmMjU2OGY1YjRlMTI0ZTk4ZDEi.aw4A1A.RbtxPteUdzMw7LNKxOF2_DXfB-s">
                      <button type="submit" class="nav-link nav-logout">
                          
  <svg class="nav-icon" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true" focusable="false">
  ⋮
```

### 509-maintenance-state-json

Arguments: `GET /admin/maintenance`

at header set-cookie, line 1, column 467, char 466: expected "…J-6_PgEvufOhA.aw⟨3⟩", got "…J-6_PgEvufOhA.aw⟨4⟩A1Q.vBHPwYzdJwwW…"

header set-cookie:

```diff
- session=.eJyVkUFOwzAQRe-SNUGxm8RJDoBEEaxAlCJkTeNJY5HYkT1tVRB3xw0NLbBiY_k__T-eGb9HsKFWertxNUZV1NkauuhipG9_ce1dI8m-ogmQJbxhwGDFeZEAy9OCKSVYljERzqTmTDRJkfOQG9D1PqqeQ12lqXIIKlAFvl1ZcGoCaNRgtaEKXN3qLZ6j3xZCT-d65zQdAq32ZN2-UtjhD3AscJLk9kF7rMM1yC2OI07aEoxxj0TarP2U_9bTg4QGDPUwTI4TmCwbj67qwcD6W43el-NmJA62bqOKswlstAobRlWXGQDEiqUQp6LJ41Uyg5hnTTpLGyHSMgkFne0OnwSq12bs0HttjRxLLK_md0vg8VDKGy_pqct4DoZli_UsXuT3hcEH9ng9L-a727OoJ3CESgJFFRNlnoiiLMvLjIs0Kb4mkP_p8BAw0J-6_PgEvufOhA.aw3[..]; HttpOnly; Path=/; SameSite=Lax
+ session=.eJyVkUFOwzAQRe-SNUGxm8RJDoBEEaxAlCJkTeNJY5HYkT1tVRB3xw0NLbBiY_k__T-eGb9HsKFWertxNUZV1NkauuhipG9_ce1dI8m-ogmQJbxhwGDFeZEAy9OCKSVYljERzqTmTDRJkfOQG9D1PqqeQ12lqXIIKlAFvl1ZcGoCaNRgtaEKXN3qLZ6j3xZCT-d65zQdAq32ZN2-UtjhD3AscJLk9kF7rMM1yC2OI07aEoxxj0TarP2U_9bTg4QGDPUwTI4TmCwbj67qwcD6W43el-NmJA62bqOKswlstAobRlWXGQDEiqUQp6LJ41Uyg5hnTTpLGyHSMgkFne0OnwSq12bs0HttjRxLLK_md0vg8VDKGy_pqct4DoZli_UsXuT3hcEH9ng9L-a727OoJ3CESgJFFRNlnoiiLMvLjIs0Kb4mkP_p8BAw0J-6_PgEvufOhA.aw4A1Q.vBHPwYzdJwwWplmLFIW824djGgY; HttpOnly; Path=/; SameSite=Lax
```

### 510-maintenance-operator-denied

Arguments: `POST /admin/maintenance`

at header set-cookie, line 1, column 453, char 452: expected "…wZ_U-vwCrDrzL.aw⟨3⟩", got "…wZ_U-vwCrDrzL.aw⟨4⟩A1Q.t3rEbysUGhCY…"

header set-cookie:

```diff
- session=.eJyVkU9PwzAMxb9LzytKaZv-uXGAgrggDTZNCFVu4tBqXVMSt9NAfHeyQsXETtzyfvKzn50PDwaqS6sHI9DLvVYLaL3FRN_PsbBGlaS32DmYZplkIgMRCs5QVVGYhVIlikPEKwVchUJmgeTO16PZWS9_dn1lQ7lBkI5KsHWlwcgZYCd73XSUgxF1M-Ip-ltCaOlU701DR0PdWNLmMNf_SjIHpy0K93RyxGmjWWuCyW6RqOle7ewn7KCjHfTn4Hviy892JfZa1F5-GcxgaKS7EuMxBCqWPk_D2I8YQz9jUvmViqswqlQgo9i1Nbo9HnqwaKYU1ja6K6cOxV3R7rfrR0wLfour0VxtlsUG7pfVKnl6eGPjDV37fB3HiT2xWgJDKEsgLw-SjLPE_Vd2kQQsjXmymCaV_0l4NHSwO6bUbkFwZ_U-vwCrDrzL.aw3[..]; HttpOnly; Path=/; SameSite=Lax
+ session=.eJyVkU9PwzAMxb9LzytKaZv-uXGAgrggDTZNCFVu4tBqXVMSt9NAfHeyQsXETtzyfvKzn50PDwaqS6sHI9DLvVYLaL3FRN_PsbBGlaS32DmYZplkIgMRCs5QVVGYhVIlikPEKwVchUJmgeTO16PZWS9_dn1lQ7lBkI5KsHWlwcgZYCd73XSUgxF1M-Ip-ltCaOlU701DR0PdWNLmMNf_SjIHpy0K93RyxGmjWWuCyW6RqOle7ewn7KCjHfTn4Hviy892JfZa1F5-GcxgaKS7EuMxBCqWPk_D2I8YQz9jUvmViqswqlQgo9i1Nbo9HnqwaKYU1ja6K6cOxV3R7rfrR0wLfour0VxtlsUG7pfVKnl6eGPjDV37fB3HiT2xWgJDKEsgLw-SjLPE_Vd2kQQsjXmymCaV_0l4NHSwO6bUbkFwZ_U-vwCrDrzL.aw4A1Q.t3rEbysUGhCY5uGrYYhxplPo6Hs; HttpOnly; Path=/; SameSite=Lax
```

### 511-maintenance-on-form

Arguments: `POST /admin/maintenance`

at header set-cookie, line 1, column 525, char 524: expected "…Yzylf3wB0SuLY.aw⟨3⟩", got "…Yzylf3wB0SuLY.aw⟨4⟩A1g.jxMBX8mUBpM_…"

header set-cookie:

```diff
- session=.eJyVkk1u2zAQha9icB0FIi2Jkg5QoC7SVYvmBwYxJkcWUYkUyHGMJMjdQytR7LarbkS-D_OGj0O9MNUNEHuMrH14YStKCztCcNbt2RW7AesIHTiNq9EbXKX9bkBzzbav2ysGB-pV9IegkbVs8BoG9k6f_8U6hk6R_40uQZ6LjgOHnRB1Drwqam6M5GXJZfrmWnDZ5XUlkm_CMJ7Spb7GUhsQTKImhd55CGYB6MzkU9oWgu7tI16iv0sII13qY7B0MvQ2kg9PrcEB_wAfDc6SwlPSEXXaJvmI8xUX7Qlme0SiNMi4-D_1cuA8WxphWirOYCk5RAztCA72n2qu3X5MRuHkdc9awRdwsCZNGI1uSgDIDC8gK2RXZbt8DZkou2JddFIWTZ4aBj-cHgnMaN2cMEbrnZpb3H_ZfL8HkU2N-hYV3Q2lqMDx8na_zm6rH7XDn_zX1029Od5cWCNBIDQK0r_EZVPlsm6a5roUssjr9xuo_0l4MjgYzylf3wB0SuLY.aw3[..]; HttpOnly; Path=/; SameSite=Lax
+ session=.eJyVkk1u2zAQha9icB0FIi2Jkg5QoC7SVYvmBwYxJkcWUYkUyHGMJMjdQytR7LarbkS-D_OGj0O9MNUNEHuMrH14YStKCztCcNbt2RW7AesIHTiNq9EbXKX9bkBzzbav2ysGB-pV9IegkbVs8BoG9k6f_8U6hk6R_40uQZ6LjgOHnRB1Drwqam6M5GXJZfrmWnDZ5XUlkm_CMJ7Spb7GUhsQTKImhd55CGYB6MzkU9oWgu7tI16iv0sII13qY7B0MvQ2kg9PrcEB_wAfDc6SwlPSEXXaJvmI8xUX7Qlme0SiNMi4-D_1cuA8WxphWirOYCk5RAztCA72n2qu3X5MRuHkdc9awRdwsCZNGI1uSgDIDC8gK2RXZbt8DZkou2JddFIWTZ4aBj-cHgnMaN2cMEbrnZpb3H_ZfL8HkU2N-hYV3Q2lqMDx8na_zm6rH7XDn_zX1029Od5cWCNBIDQK0r_EZVPlsm6a5roUssjr9xuo_0l4MjgYzylf3wB0SuLY.aw4A1g.jxMBX8mUBpM_cv-g9II4l_YumGQ; HttpOnly; Path=/; SameSite=Lax
```

### 512-maintenance-off-json

Arguments: `POST /admin/maintenance`

at header set-cookie, line 1, column 467, char 466: expected "…J-6_PgEvufOhA.aw⟨3⟩", got "…J-6_PgEvufOhA.aw⟨4⟩A1g.pHq61ldN4dP8…"

header set-cookie:

```diff
- session=.eJyVkUFOwzAQRe-SNUGxm8RJDoBEEaxAlCJkTeNJY5HYkT1tVRB3xw0NLbBiY_k__T-eGb9HsKFWertxNUZV1NkauuhipG9_ce1dI8m-ogmQJbxhwGDFeZEAy9OCKSVYljERzqTmTDRJkfOQG9D1PqqeQ12lqXIIKlAFvl1ZcGoCaNRgtaEKXN3qLZ6j3xZCT-d65zQdAq32ZN2-UtjhD3AscJLk9kF7rMM1yC2OI07aEoxxj0TarP2U_9bTg4QGDPUwTI4TmCwbj67qwcD6W43el-NmJA62bqOKswlstAobRlWXGQDEiqUQp6LJ41Uyg5hnTTpLGyHSMgkFne0OnwSq12bs0HttjRxLLK_md0vg8VDKGy_pqct4DoZli_UsXuT3hcEH9ng9L-a727OoJ3CESgJFFRNlnoiiLMvLjIs0Kb4mkP_p8BAw0J-6_PgEvufOhA.aw3[..]; HttpOnly; Path=/; SameSite=Lax
+ session=.eJyVkUFOwzAQRe-SNUGxm8RJDoBEEaxAlCJkTeNJY5HYkT1tVRB3xw0NLbBiY_k__T-eGb9HsKFWertxNUZV1NkauuhipG9_ce1dI8m-ogmQJbxhwGDFeZEAy9OCKSVYljERzqTmTDRJkfOQG9D1PqqeQ12lqXIIKlAFvl1ZcGoCaNRgtaEKXN3qLZ6j3xZCT-d65zQdAq32ZN2-UtjhD3AscJLk9kF7rMM1yC2OI07aEoxxj0TarP2U_9bTg4QGDPUwTI4TmCwbj67qwcD6W43el-NmJA62bqOKswlstAobRlWXGQDEiqUQp6LJ41Uyg5hnTTpLGyHSMgkFne0OnwSq12bs0HttjRxLLK_md0vg8VDKGy_pqct4DoZli_UsXuT3hcEH9ng9L-a727OoJ3CESgJFFRNlnoiiLMvLjIs0Kb4mkP_p8BAw0J-6_PgEvufOhA.aw4A1g.pHq61ldN4dP8UNxS4cR_lu5DE10; HttpOnly; Path=/; SameSite=Lax
```

### 513-maintenance-toggle-on-xhr

Arguments: `POST /admin/maintenance`

at header set-cookie, line 1, column 467, char 466: expected "…J-6_PgEvufOhA.aw⟨3⟩", got "…J-6_PgEvufOhA.aw⟨4⟩A1w.aVpyAZUyIJxu…"

header set-cookie:

```diff
- session=.eJyVkUFOwzAQRe-SNUGxm8RJDoBEEaxAlCJkTeNJY5HYkT1tVRB3xw0NLbBiY_k__T-eGb9HsKFWertxNUZV1NkauuhipG9_ce1dI8m-ogmQJbxhwGDFeZEAy9OCKSVYljERzqTmTDRJkfOQG9D1PqqeQ12lqXIIKlAFvl1ZcGoCaNRgtaEKXN3qLZ6j3xZCT-d65zQdAq32ZN2-UtjhD3AscJLk9kF7rMM1yC2OI07aEoxxj0TarP2U_9bTg4QGDPUwTI4TmCwbj67qwcD6W43el-NmJA62bqOKswlstAobRlWXGQDEiqUQp6LJ41Uyg5hnTTpLGyHSMgkFne0OnwSq12bs0HttjRxLLK_md0vg8VDKGy_pqct4DoZli_UsXuT3hcEH9ng9L-a727OoJ3CESgJFFRNlnoiiLMvLjIs0Kb4mkP_p8BAw0J-6_PgEvufOhA.aw3[..]; HttpOnly; Path=/; SameSite=Lax
+ session=.eJyVkUFOwzAQRe-SNUGxm8RJDoBEEaxAlCJkTeNJY5HYkT1tVRB3xw0NLbBiY_k__T-eGb9HsKFWertxNUZV1NkauuhipG9_ce1dI8m-ogmQJbxhwGDFeZEAy9OCKSVYljERzqTmTDRJkfOQG9D1PqqeQ12lqXIIKlAFvl1ZcGoCaNRgtaEKXN3qLZ6j3xZCT-d65zQdAq32ZN2-UtjhD3AscJLk9kF7rMM1yC2OI07aEoxxj0TarP2U_9bTg4QGDPUwTI4TmCwbj67qwcD6W43el-NmJA62bqOKswlstAobRlWXGQDEiqUQp6LJ41Uyg5hnTTpLGyHSMgkFne0OnwSq12bs0HttjRxLLK_md0vg8VDKGy_pqct4DoZli_UsXuT3hcEH9ng9L-a727OoJ3CESgJFFRNlnoiiLMvLjIs0Kb4mkP_p8BAw0J-6_PgEvufOhA.aw4A1w.aVpyAZUyIJxuOc_rnuqFp0oGyP4; HttpOnly; Path=/; SameSite=Lax
```

### 514-maintenance-off-text

Arguments: `POST /admin/maintenance`

at header set-cookie, line 1, column 467, char 466: expected "…J-6_PgEvufOhA.aw⟨3⟩", got "…J-6_PgEvufOhA.aw⟨4⟩A1w.aVpyAZUyIJxu…"

header set-cookie:

```diff
- session=.eJyVkUFOwzAQRe-SNUGxm8RJDoBEEaxAlCJkTeNJY5HYkT1tVRB3xw0NLbBiY_k__T-eGb9HsKFWertxNUZV1NkauuhipG9_ce1dI8m-ogmQJbxhwGDFeZEAy9OCKSVYljERzqTmTDRJkfOQG9D1PqqeQ12lqXIIKlAFvl1ZcGoCaNRgtaEKXN3qLZ6j3xZCT-d65zQdAq32ZN2-UtjhD3AscJLk9kF7rMM1yC2OI07aEoxxj0TarP2U_9bTg4QGDPUwTI4TmCwbj67qwcD6W43el-NmJA62bqOKswlstAobRlWXGQDEiqUQp6LJ41Uyg5hnTTpLGyHSMgkFne0OnwSq12bs0HttjRxLLK_md0vg8VDKGy_pqct4DoZli_UsXuT3hcEH9ng9L-a727OoJ3CESgJFFRNlnoiiLMvLjIs0Kb4mkP_p8BAw0J-6_PgEvufOhA.aw3[..]; HttpOnly; Path=/; SameSite=Lax
+ session=.eJyVkUFOwzAQRe-SNUGxm8RJDoBEEaxAlCJkTeNJY5HYkT1tVRB3xw0NLbBiY_k__T-eGb9HsKFWertxNUZV1NkauuhipG9_ce1dI8m-ogmQJbxhwGDFeZEAy9OCKSVYljERzqTmTDRJkfOQG9D1PqqeQ12lqXIIKlAFvl1ZcGoCaNRgtaEKXN3qLZ6j3xZCT-d65zQdAq32ZN2-UtjhD3AscJLk9kF7rMM1yC2OI07aEoxxj0TarP2U_9bTg4QGDPUwTI4TmCwbj67qwcD6W43el-NmJA62bqOKswlstAobRlWXGQDEiqUQp6LJ41Uyg5hnTTpLGyHSMgkFne0OnwSq12bs0HttjRxLLK_md0vg8VDKGy_pqct4DoZli_UsXuT3hcEH9ng9L-a727OoJ3CESgJFFRNlnoiiLMvLjIs0Kb4mkP_p8BAw0J-6_PgEvufOhA.aw4A1w.aVpyAZUyIJxuOc_rnuqFp0oGyP4; HttpOnly; Path=/; SameSite=Lax
```

### 515-maintenance-page-admin

Arguments: `GET /admin/maintenance`

at header set-cookie, line 1, column 467, char 466: expected "…J-6_PgEvufOhA.aw⟨3⟩", got "…J-6_PgEvufOhA.aw⟨4⟩A1w.aVpyAZUyIJxu…"

header set-cookie:

```diff
- session=.eJyVkUFOwzAQRe-SNUGxm8RJDoBEEaxAlCJkTeNJY5HYkT1tVRB3xw0NLbBiY_k__T-eGb9HsKFWertxNUZV1NkauuhipG9_ce1dI8m-ogmQJbxhwGDFeZEAy9OCKSVYljERzqTmTDRJkfOQG9D1PqqeQ12lqXIIKlAFvl1ZcGoCaNRgtaEKXN3qLZ6j3xZCT-d65zQdAq32ZN2-UtjhD3AscJLk9kF7rMM1yC2OI07aEoxxj0TarP2U_9bTg4QGDPUwTI4TmCwbj67qwcD6W43el-NmJA62bqOKswlstAobRlWXGQDEiqUQp6LJ41Uyg5hnTTpLGyHSMgkFne0OnwSq12bs0HttjRxLLK_md0vg8VDKGy_pqct4DoZli_UsXuT3hcEH9ng9L-a727OoJ3CESgJFFRNlnoiiLMvLjIs0Kb4mkP_p8BAw0J-6_PgEvufOhA.aw3[..]; HttpOnly; Path=/; SameSite=Lax
+ session=.eJyVkUFOwzAQRe-SNUGxm8RJDoBEEaxAlCJkTeNJY5HYkT1tVRB3xw0NLbBiY_k__T-eGb9HsKFWertxNUZV1NkauuhipG9_ce1dI8m-ogmQJbxhwGDFeZEAy9OCKSVYljERzqTmTDRJkfOQG9D1PqqeQ12lqXIIKlAFvl1ZcGoCaNRgtaEKXN3qLZ6j3xZCT-d65zQdAq32ZN2-UtjhD3AscJLk9kF7rMM1yC2OI07aEoxxj0TarP2U_9bTg4QGDPUwTI4TmCwbj67qwcD6W43el-NmJA62bqOKswlstAobRlWXGQDEiqUQp6LJ41Uyg5hnTTpLGyHSMgkFne0OnwSq12bs0HttjRxLLK_md0vg8VDKGy_pqct4DoZli_UsXuT3hcEH9ng9L-a727OoJ3CESgJFFRNlnoiiLMvLjIs0Kb4mkP_p8BAw0J-6_PgEvufOhA.aw4A1w.aVpyAZUyIJxuOc_rnuqFp0oGyP4; HttpOnly; Path=/; SameSite=Lax
```

at body, line 23, column 97, char 1405: expected "…jMjE3ZjA4NjIi.aw⟨3⟩", got "…jMjE3ZjA4NjIi.aw⟨4⟩A1w.HGVz0JHVoKfA…"

body:

```diff
  ⋮
      <link href="/static/css/hookwise-console.css?v=5eb33b94e179" rel="stylesheet">
      <meta name="hookwise-logo-url" content="/static/img/logo.png?v=6bac096cb166">
      <meta name="hookwise-ticket-url-template" content="http://127.0.0.1:38923/v4_6_release/services/system_io/Service/fv_sr100_request.rails?service_recid={ticket_id}">
-     <meta name="csrf-token" content="IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw3[..]">
+     <meta name="csrf-token" content="IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw4A1w.HGVz0JHVoKfAxvkaVf5QqWias4Q">
      <meta name="hw-account" content="[..]">
      
      <meta name="hw-perms" content="audit:read dashboard:read endpoint:archive endpoint:read endpoint:test endpoint:write history:delete history:read history:retry secret:reveal secret:rotate settings:read settings:write tenantmap:read tenantmap:write user:manage user:read">
  ⋮
  </head>
  
  <body class="" hx-boost="true"
-     hx-headers='{"X-CSRFToken": "IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw3[..]"}'>
+     hx-headers='{"X-CSRFToken": "IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw4A1w.HGVz0JHVoKfAxvkaVf5QqWias4Q"}'>
      
      
  <svg xmlns="http://www.w3.org/2000/svg" class="hw-sprite" aria-hidden="true" focusable="false">
  ⋮
                  </a>
                  
                  <form action="/logout" method="POST" hx-boost="false" style="display: contents">
-                     <input type="hidden" name="csrf_token" value="IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw3[..]">
+                     <input type="hidden" name="csrf_token" value="IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw4A1w.HGVz0JHVoKfAxvkaVf5QqWias4Q">
                      <button type="submit" class="nav-link nav-logout">
                          
  <svg class="nav-icon" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true" focusable="false">
  ⋮
                      
                      <form id="maintenance-form" action="/admin/maintenance" method="POST"
                          data-enabling="true">
-                         <input type="hidden" name="csrf_token" value="IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw3[..]">
+                         <input type="hidden" name="csrf_token" value="IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw4A1w.HGVz0JHVoKfAxvkaVf5QqWias4Q">
                          <input type="hidden" name="enabled" value="true">
                          
                          <button type="submit" class="btn btn-warning">Enable maintenance mode</button>
  ⋮
```

### 516-maintenance-json-list

Arguments: `POST /admin/maintenance`

at header set-cookie, line 1, column 467, char 466: expected "…J-6_PgEvufOhA.aw⟨3⟩", got "…J-6_PgEvufOhA.aw⟨4⟩A2A.Q_CNHoQ3TyXW…"

header set-cookie:

```diff
- session=.eJyVkUFOwzAQRe-SNUGxm8RJDoBEEaxAlCJkTeNJY5HYkT1tVRB3xw0NLbBiY_k__T-eGb9HsKFWertxNUZV1NkauuhipG9_ce1dI8m-ogmQJbxhwGDFeZEAy9OCKSVYljERzqTmTDRJkfOQG9D1PqqeQ12lqXIIKlAFvl1ZcGoCaNRgtaEKXN3qLZ6j3xZCT-d65zQdAq32ZN2-UtjhD3AscJLk9kF7rMM1yC2OI07aEoxxj0TarP2U_9bTg4QGDPUwTI4TmCwbj67qwcD6W43el-NmJA62bqOKswlstAobRlWXGQDEiqUQp6LJ41Uyg5hnTTpLGyHSMgkFne0OnwSq12bs0HttjRxLLK_md0vg8VDKGy_pqct4DoZli_UsXuT3hcEH9ng9L-a727OoJ3CESgJFFRNlnoiiLMvLjIs0Kb4mkP_p8BAw0J-6_PgEvufOhA.aw3[..]; HttpOnly; Path=/; SameSite=Lax
+ session=.eJyVkUFOwzAQRe-SNUGxm8RJDoBEEaxAlCJkTeNJY5HYkT1tVRB3xw0NLbBiY_k__T-eGb9HsKFWertxNUZV1NkauuhipG9_ce1dI8m-ogmQJbxhwGDFeZEAy9OCKSVYljERzqTmTDRJkfOQG9D1PqqeQ12lqXIIKlAFvl1ZcGoCaNRgtaEKXN3qLZ6j3xZCT-d65zQdAq32ZN2-UtjhD3AscJLk9kF7rMM1yC2OI07aEoxxj0TarP2U_9bTg4QGDPUwTI4TmCwbj67qwcD6W43el-NmJA62bqOKswlstAobRlWXGQDEiqUQp6LJ41Uyg5hnTTpLGyHSMgkFne0OnwSq12bs0HttjRxLLK_md0vg8VDKGy_pqct4DoZli_UsXuT3hcEH9ng9L-a727OoJ3CESgJFFRNlnoiiLMvLjIs0Kb4mkP_p8BAw0J-6_PgEvufOhA.aw4A2A.Q_CNHoQ3TyXWW19j-K5BegeGU5U; HttpOnly; Path=/; SameSite=Lax
```

at body, line 23, column 97, char 1402: expected "…jMjE3ZjA4NjIi.aw⟨3⟩", got "…jMjE3ZjA4NjIi.aw⟨4⟩A2A.if0543Q1uFPv…"

body:

```diff
  ⋮
      <link href="/static/css/hookwise-console.css?v=5eb33b94e179" rel="stylesheet">
      <meta name="hookwise-logo-url" content="/static/img/logo.png?v=6bac096cb166">
      <meta name="hookwise-ticket-url-template" content="http://127.0.0.1:38923/v4_6_release/services/system_io/Service/fv_sr100_request.rails?service_recid={ticket_id}">
-     <meta name="csrf-token" content="IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw3[..]">
+     <meta name="csrf-token" content="IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw4A2A.if0543Q1uFPvmz9YSUjNvFkdHIQ">
      <meta name="hw-account" content="[..]">
      
      <meta name="hw-perms" content="audit:read dashboard:read endpoint:archive endpoint:read endpoint:test endpoint:write history:delete history:read history:retry secret:reveal secret:rotate settings:read settings:write tenantmap:read tenantmap:write user:manage user:read">
  ⋮
  </head>
  
  <body class="" hx-boost="true"
-     hx-headers='{"X-CSRFToken": "IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw3[..]"}'>
+     hx-headers='{"X-CSRFToken": "IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw4A2A.if0543Q1uFPvmz9YSUjNvFkdHIQ"}'>
      
      
  <svg xmlns="http://www.w3.org/2000/svg" class="hw-sprite" aria-hidden="true" focusable="false">
  ⋮
                  </a>
                  
                  <form action="/logout" method="POST" hx-boost="false" style="display: contents">
-                     <input type="hidden" name="csrf_token" value="IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw3[..]">
+                     <input type="hidden" name="csrf_token" value="IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw4A2A.if0543Q1uFPvmz9YSUjNvFkdHIQ">
                      <button type="submit" class="nav-link nav-logout">
                          
  <svg class="nav-icon" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true" focusable="false">
  ⋮
```

### 517-clear-cache

Arguments: `POST /admin/clear-cache`

at header set-cookie, line 1, column 467, char 466: expected "…J-6_PgEvufOhA.aw⟨3⟩", got "…J-6_PgEvufOhA.aw⟨4⟩A2A.Q_CNHoQ3TyXW…"

header set-cookie:

```diff
- session=.eJyVkUFOwzAQRe-SNUGxm8RJDoBEEaxAlCJkTeNJY5HYkT1tVRB3xw0NLbBiY_k__T-eGb9HsKFWertxNUZV1NkauuhipG9_ce1dI8m-ogmQJbxhwGDFeZEAy9OCKSVYljERzqTmTDRJkfOQG9D1PqqeQ12lqXIIKlAFvl1ZcGoCaNRgtaEKXN3qLZ6j3xZCT-d65zQdAq32ZN2-UtjhD3AscJLk9kF7rMM1yC2OI07aEoxxj0TarP2U_9bTg4QGDPUwTI4TmCwbj67qwcD6W43el-NmJA62bqOKswlstAobRlWXGQDEiqUQp6LJ41Uyg5hnTTpLGyHSMgkFne0OnwSq12bs0HttjRxLLK_md0vg8VDKGy_pqct4DoZli_UsXuT3hcEH9ng9L-a727OoJ3CESgJFFRNlnoiiLMvLjIs0Kb4mkP_p8BAw0J-6_PgEvufOhA.aw3[..]; HttpOnly; Path=/; SameSite=Lax
+ session=.eJyVkUFOwzAQRe-SNUGxm8RJDoBEEaxAlCJkTeNJY5HYkT1tVRB3xw0NLbBiY_k__T-eGb9HsKFWertxNUZV1NkauuhipG9_ce1dI8m-ogmQJbxhwGDFeZEAy9OCKSVYljERzqTmTDRJkfOQG9D1PqqeQ12lqXIIKlAFvl1ZcGoCaNRgtaEKXN3qLZ6j3xZCT-d65zQdAq32ZN2-UtjhD3AscJLk9kF7rMM1yC2OI07aEoxxj0TarP2U_9bTg4QGDPUwTI4TmCwbj67qwcD6W43el-NmJA62bqOKswlstAobRlWXGQDEiqUQp6LJ41Uyg5hnTTpLGyHSMgkFne0OnwSq12bs0HttjRxLLK_md0vg8VDKGy_pqct4DoZli_UsXuT3hcEH9ng9L-a727OoJ3CESgJFFRNlnoiiLMvLjIs0Kb4mkP_p8BAw0J-6_PgEvufOhA.aw4A2A.Q_CNHoQ3TyXWW19j-K5BegeGU5U; HttpOnly; Path=/; SameSite=Lax
```

### 518-clear-cache-viewer

Arguments: `POST /admin/clear-cache`

at header set-cookie, line 1, column 389, char 388: expected "…uf_X8_ALNfozv.aw⟨3⟩", got "…uf_X8_ALNfozv.aw⟨4⟩A2Q.leWuOZywmnhc…"

header set-cookie:

```diff
- session=.eJyVj0FPxCAUhP8L560pXUqhNzXezKqbqAdjCIXHltgFFqira_zvdlebmHjyON_LzJv5QHLMvUh-jApQiwav5IAWJ3r4i1WKRmT_Am6CROFa07o2YDpCSKcZLQ03VU2ZqTsCuCLAmcaTL0DcJtQ-IS1T33kZdRtB6ukCTgdvXZ51b1P28X2WCXK2bpNmncFJl7cyfIPnn2gBwasetRWewWj1VJFVtVRsWRXSUFqQsiFFp7EuNGVlSSrSYUOn1OiH48pXC3uIp68pWe_EKWP9cI93b2EtiovNzeNypYfrcXclzy85dTasVnvl727xgZiw_2VNWcYMWsiMWtxwWjaMc37GmoYQShZoTBDFfzoeDU5uf_X8_ALNfozv.aw3[..]; HttpOnly; Path=/; SameSite=Lax
+ session=.eJyVj0FPxCAUhP8L560pXUqhNzXezKqbqAdjCIXHltgFFqira_zvdlebmHjyON_LzJv5QHLMvUh-jApQiwav5IAWJ3r4i1WKRmT_Am6CROFa07o2YDpCSKcZLQ03VU2ZqTsCuCLAmcaTL0DcJtQ-IS1T33kZdRtB6ukCTgdvXZ51b1P28X2WCXK2bpNmncFJl7cyfIPnn2gBwasetRWewWj1VJFVtVRsWRXSUFqQsiFFp7EuNGVlSSrSYUOn1OiH48pXC3uIp68pWe_EKWP9cI93b2EtiovNzeNypYfrcXclzy85dTasVnvl727xgZiw_2VNWcYMWsiMWtxwWjaMc37GmoYQShZoTBDFfzoeDU5uf_X8_ALNfozv.aw4A2Q.leWuOZywmnhcwKIEobDD-LpHBoA; HttpOnly; Path=/; SameSite=Lax
```

### 519-generate-api-key

Arguments: `POST /admin/generate-api-key`

at header set-cookie, line 1, column 467, char 466: expected "…J-6_PgEvufOhA.aw⟨3⟩", got "…J-6_PgEvufOhA.aw⟨4⟩A2Q.9gdhvEIwfJIi…"

header set-cookie:

```diff
- session=.eJyVkUFOwzAQRe-SNUGxm8RJDoBEEaxAlCJkTeNJY5HYkT1tVRB3xw0NLbBiY_k__T-eGb9HsKFWertxNUZV1NkauuhipG9_ce1dI8m-ogmQJbxhwGDFeZEAy9OCKSVYljERzqTmTDRJkfOQG9D1PqqeQ12lqXIIKlAFvl1ZcGoCaNRgtaEKXN3qLZ6j3xZCT-d65zQdAq32ZN2-UtjhD3AscJLk9kF7rMM1yC2OI07aEoxxj0TarP2U_9bTg4QGDPUwTI4TmCwbj67qwcD6W43el-NmJA62bqOKswlstAobRlWXGQDEiqUQp6LJ41Uyg5hnTTpLGyHSMgkFne0OnwSq12bs0HttjRxLLK_md0vg8VDKGy_pqct4DoZli_UsXuT3hcEH9ng9L-a727OoJ3CESgJFFRNlnoiiLMvLjIs0Kb4mkP_p8BAw0J-6_PgEvufOhA.aw3[..]; HttpOnly; Path=/; SameSite=Lax
+ session=.eJyVkUFOwzAQRe-SNUGxm8RJDoBEEaxAlCJkTeNJY5HYkT1tVRB3xw0NLbBiY_k__T-eGb9HsKFWertxNUZV1NkauuhipG9_ce1dI8m-ogmQJbxhwGDFeZEAy9OCKSVYljERzqTmTDRJkfOQG9D1PqqeQ12lqXIIKlAFvl1ZcGoCaNRgtaEKXN3qLZ6j3xZCT-d65zQdAq32ZN2-UtjhD3AscJLk9kF7rMM1yC2OI07aEoxxj0TarP2U_9bTg4QGDPUwTI4TmCwbj67qwcD6W43el-NmJA62bqOKswlstAobRlWXGQDEiqUQp6LJ41Uyg5hnTTpLGyHSMgkFne0OnwSq12bs0HttjRxLLK_md0vg8VDKGy_pqct4DoZli_UsXuT3hcEH9ng9L-a727OoJ3CESgJFFRNlnoiiLMvLjIs0Kb4mkP_p8BAw0J-6_PgEvufOhA.aw4A2Q.9gdhvEIwfJIisEKVeZpwVd-CnFk; HttpOnly; Path=/; SameSite=Lax
```

### 520-settings-key-configured

Arguments: `GET /settings`

at header set-cookie, line 1, column 467, char 466: expected "…J-6_PgEvufOhA.aw⟨3⟩", got "…J-6_PgEvufOhA.aw⟨4⟩A2Q.9gdhvEIwfJIi…"

header set-cookie:

```diff
- session=.eJyVkUFOwzAQRe-SNUGxm8RJDoBEEaxAlCJkTeNJY5HYkT1tVRB3xw0NLbBiY_k__T-eGb9HsKFWertxNUZV1NkauuhipG9_ce1dI8m-ogmQJbxhwGDFeZEAy9OCKSVYljERzqTmTDRJkfOQG9D1PqqeQ12lqXIIKlAFvl1ZcGoCaNRgtaEKXN3qLZ6j3xZCT-d65zQdAq32ZN2-UtjhD3AscJLk9kF7rMM1yC2OI07aEoxxj0TarP2U_9bTg4QGDPUwTI4TmCwbj67qwcD6W43el-NmJA62bqOKswlstAobRlWXGQDEiqUQp6LJ41Uyg5hnTTpLGyHSMgkFne0OnwSq12bs0HttjRxLLK_md0vg8VDKGy_pqct4DoZli_UsXuT3hcEH9ng9L-a727OoJ3CESgJFFRNlnoiiLMvLjIs0Kb4mkP_p8BAw0J-6_PgEvufOhA.aw3[..]; HttpOnly; Path=/; SameSite=Lax
+ session=.eJyVkUFOwzAQRe-SNUGxm8RJDoBEEaxAlCJkTeNJY5HYkT1tVRB3xw0NLbBiY_k__T-eGb9HsKFWertxNUZV1NkauuhipG9_ce1dI8m-ogmQJbxhwGDFeZEAy9OCKSVYljERzqTmTDRJkfOQG9D1PqqeQ12lqXIIKlAFvl1ZcGoCaNRgtaEKXN3qLZ6j3xZCT-d65zQdAq32ZN2-UtjhD3AscJLk9kF7rMM1yC2OI07aEoxxj0TarP2U_9bTg4QGDPUwTI4TmCwbj67qwcD6W43el-NmJA62bqOKswlstAobRlWXGQDEiqUQp6LJ41Uyg5hnTTpLGyHSMgkFne0OnwSq12bs0HttjRxLLK_md0vg8VDKGy_pqct4DoZli_UsXuT3hcEH9ng9L-a727OoJ3CESgJFFRNlnoiiLMvLjIs0Kb4mkP_p8BAw0J-6_PgEvufOhA.aw4A2Q.9gdhvEIwfJIisEKVeZpwVd-CnFk; HttpOnly; Path=/; SameSite=Lax
```

at body, line 23, column 97, char 1402: expected "…jMjE3ZjA4NjIi.aw⟨3⟩", got "…jMjE3ZjA4NjIi.aw⟨4⟩A2Q.mIR9C7Ccz5-n…"

body:

```diff
  ⋮
      <link href="/static/css/hookwise-console.css?v=5eb33b94e179" rel="stylesheet">
      <meta name="hookwise-logo-url" content="/static/img/logo.png?v=6bac096cb166">
      <meta name="hookwise-ticket-url-template" content="http://127.0.0.1:38923/v4_6_release/services/system_io/Service/fv_sr100_request.rails?service_recid={ticket_id}">
-     <meta name="csrf-token" content="IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw3[..]">
+     <meta name="csrf-token" content="IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw4A2Q.mIR9C7Ccz5-nqNEy_8_rGoNDww8">
      <meta name="hw-account" content="[..]">
      
      <meta name="hw-perms" content="audit:read dashboard:read endpoint:archive endpoint:read endpoint:test endpoint:write history:delete history:read history:retry secret:reveal secret:rotate settings:read settings:write tenantmap:read tenantmap:write user:manage user:read">
  ⋮
  </head>
  
  <body class="" hx-boost="true"
-     hx-headers='{"X-CSRFToken": "IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw3[..]"}'>
+     hx-headers='{"X-CSRFToken": "IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw4A2Q.mIR9C7Ccz5-nqNEy_8_rGoNDww8"}'>
      
      
  <svg xmlns="http://www.w3.org/2000/svg" class="hw-sprite" aria-hidden="true" focusable="false">
  ⋮
                  </a>
                  
                  <form action="/logout" method="POST" hx-boost="false" style="display: contents">
-                     <input type="hidden" name="csrf_token" value="IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw3[..]">
+                     <input type="hidden" name="csrf_token" value="IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw4A2Q.mIR9C7Ccz5-nqNEy_8_rGoNDww8">
                      <button type="submit" class="nav-link nav-logout">
                          
  <svg class="nav-icon" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true" focusable="false">
  ⋮
              <div class="card-body p-4">
                  <form action="/settings/update" method="POST"
                      data-braucht="settings:write" data-braucht-modus="sperren">
-                     <input type="hidden" name="csrf_token" value="IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw3[..]" />
+                     <input type="hidden" name="csrf_token" value="IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw4A2Q.mIR9C7Ccz5-nqNEy_8_rGoNDww8" />
  
                      <div class="mb-4">
                          <label for="log_retention_days"
  ⋮
```

### 521-llm-test

Arguments: `POST /admin/llm-test`

at header set-cookie, line 1, column 467, char 466: expected "…J-6_PgEvufOhA.aw⟨3⟩", got "…J-6_PgEvufOhA.aw⟨4⟩A2g.S5ii4Kfmb4Gt…"

header set-cookie:

```diff
- session=.eJyVkUFOwzAQRe-SNUGxm8RJDoBEEaxAlCJkTeNJY5HYkT1tVRB3xw0NLbBiY_k__T-eGb9HsKFWertxNUZV1NkauuhipG9_ce1dI8m-ogmQJbxhwGDFeZEAy9OCKSVYljERzqTmTDRJkfOQG9D1PqqeQ12lqXIIKlAFvl1ZcGoCaNRgtaEKXN3qLZ6j3xZCT-d65zQdAq32ZN2-UtjhD3AscJLk9kF7rMM1yC2OI07aEoxxj0TarP2U_9bTg4QGDPUwTI4TmCwbj67qwcD6W43el-NmJA62bqOKswlstAobRlWXGQDEiqUQp6LJ41Uyg5hnTTpLGyHSMgkFne0OnwSq12bs0HttjRxLLK_md0vg8VDKGy_pqct4DoZli_UsXuT3hcEH9ng9L-a727OoJ3CESgJFFRNlnoiiLMvLjIs0Kb4mkP_p8BAw0J-6_PgEvufOhA.aw3[..]; HttpOnly; Path=/; SameSite=Lax
+ session=.eJyVkUFOwzAQRe-SNUGxm8RJDoBEEaxAlCJkTeNJY5HYkT1tVRB3xw0NLbBiY_k__T-eGb9HsKFWertxNUZV1NkauuhipG9_ce1dI8m-ogmQJbxhwGDFeZEAy9OCKSVYljERzqTmTDRJkfOQG9D1PqqeQ12lqXIIKlAFvl1ZcGoCaNRgtaEKXN3qLZ6j3xZCT-d65zQdAq32ZN2-UtjhD3AscJLk9kF7rMM1yC2OI07aEoxxj0TarP2U_9bTg4QGDPUwTI4TmCwbj67qwcD6W43el-NmJA62bqOKswlstAobRlWXGQDEiqUQp6LJ41Uyg5hnTTpLGyHSMgkFne0OnwSq12bs0HttjRxLLK_md0vg8VDKGy_pqct4DoZli_UsXuT3hcEH9ng9L-a727OoJ3CESgJFFRNlnoiiLMvLjIs0Kb4mkP_p8BAw0J-6_PgEvufOhA.aw4A2g.S5ii4Kfmb4GtuE_2J_kpGUSnCoc; HttpOnly; Path=/; SameSite=Lax
```

### 522-llm-test-list

Arguments: `POST /admin/llm-test`

at header set-cookie, line 1, column 467, char 466: expected "…J-6_PgEvufOhA.aw⟨3⟩", got "…J-6_PgEvufOhA.aw⟨4⟩A2g.S5ii4Kfmb4Gt…"

header set-cookie:

```diff
- session=.eJyVkUFOwzAQRe-SNUGxm8RJDoBEEaxAlCJkTeNJY5HYkT1tVRB3xw0NLbBiY_k__T-eGb9HsKFWertxNUZV1NkauuhipG9_ce1dI8m-ogmQJbxhwGDFeZEAy9OCKSVYljERzqTmTDRJkfOQG9D1PqqeQ12lqXIIKlAFvl1ZcGoCaNRgtaEKXN3qLZ6j3xZCT-d65zQdAq32ZN2-UtjhD3AscJLk9kF7rMM1yC2OI07aEoxxj0TarP2U_9bTg4QGDPUwTI4TmCwbj67qwcD6W43el-NmJA62bqOKswlstAobRlWXGQDEiqUQp6LJ41Uyg5hnTTpLGyHSMgkFne0OnwSq12bs0HttjRxLLK_md0vg8VDKGy_pqct4DoZli_UsXuT3hcEH9ng9L-a727OoJ3CESgJFFRNlnoiiLMvLjIs0Kb4mkP_p8BAw0J-6_PgEvufOhA.aw3[..]; HttpOnly; Path=/; SameSite=Lax
+ session=.eJyVkUFOwzAQRe-SNUGxm8RJDoBEEaxAlCJkTeNJY5HYkT1tVRB3xw0NLbBiY_k__T-eGb9HsKFWertxNUZV1NkauuhipG9_ce1dI8m-ogmQJbxhwGDFeZEAy9OCKSVYljERzqTmTDRJkfOQG9D1PqqeQ12lqXIIKlAFvl1ZcGoCaNRgtaEKXN3qLZ6j3xZCT-d65zQdAq32ZN2-UtjhD3AscJLk9kF7rMM1yC2OI07aEoxxj0TarP2U_9bTg4QGDPUwTI4TmCwbj67qwcD6W43el-NmJA62bqOKswlstAobRlWXGQDEiqUQp6LJ41Uyg5hnTTpLGyHSMgkFne0OnwSq12bs0HttjRxLLK_md0vg8VDKGy_pqct4DoZli_UsXuT3hcEH9ng9L-a727OoJ3CESgJFFRNlnoiiLMvLjIs0Kb4mkP_p8BAw0J-6_PgEvufOhA.aw4A2g.S5ii4Kfmb4GtuE_2J_kpGUSnCoc; HttpOnly; Path=/; SameSite=Lax
```

### 523-llm-test-empty-prompt

Arguments: `POST /admin/llm-test`

at header set-cookie, line 1, column 467, char 466: expected "…J-6_PgEvufOhA.aw⟨3⟩", got "…J-6_PgEvufOhA.aw⟨4⟩A2w.Y_wukUN2fp3b…"

header set-cookie:

```diff
- session=.eJyVkUFOwzAQRe-SNUGxm8RJDoBEEaxAlCJkTeNJY5HYkT1tVRB3xw0NLbBiY_k__T-eGb9HsKFWertxNUZV1NkauuhipG9_ce1dI8m-ogmQJbxhwGDFeZEAy9OCKSVYljERzqTmTDRJkfOQG9D1PqqeQ12lqXIIKlAFvl1ZcGoCaNRgtaEKXN3qLZ6j3xZCT-d65zQdAq32ZN2-UtjhD3AscJLk9kF7rMM1yC2OI07aEoxxj0TarP2U_9bTg4QGDPUwTI4TmCwbj67qwcD6W43el-NmJA62bqOKswlstAobRlWXGQDEiqUQp6LJ41Uyg5hnTTpLGyHSMgkFne0OnwSq12bs0HttjRxLLK_md0vg8VDKGy_pqct4DoZli_UsXuT3hcEH9ng9L-a727OoJ3CESgJFFRNlnoiiLMvLjIs0Kb4mkP_p8BAw0J-6_PgEvufOhA.aw3[..]; HttpOnly; Path=/; SameSite=Lax
+ session=.eJyVkUFOwzAQRe-SNUGxm8RJDoBEEaxAlCJkTeNJY5HYkT1tVRB3xw0NLbBiY_k__T-eGb9HsKFWertxNUZV1NkauuhipG9_ce1dI8m-ogmQJbxhwGDFeZEAy9OCKSVYljERzqTmTDRJkfOQG9D1PqqeQ12lqXIIKlAFvl1ZcGoCaNRgtaEKXN3qLZ6j3xZCT-d65zQdAq32ZN2-UtjhD3AscJLk9kF7rMM1yC2OI07aEoxxj0TarP2U_9bTg4QGDPUwTI4TmCwbj67qwcD6W43el-NmJA62bqOKswlstAobRlWXGQDEiqUQp6LJ41Uyg5hnTTpLGyHSMgkFne0OnwSq12bs0HttjRxLLK_md0vg8VDKGy_pqct4DoZli_UsXuT3hcEH9ng9L-a727OoJ3CESgJFFRNlnoiiLMvLjIs0Kb4mkP_p8BAw0J-6_PgEvufOhA.aw4A2w.Y_wukUN2fp3bmRAoT4oI1tQPSw0; HttpOnly; Path=/; SameSite=Lax
```

### 524-llm-test-form

Arguments: `POST /admin/llm-test`

at header set-cookie, line 1, column 467, char 466: expected "…J-6_PgEvufOhA.aw⟨3⟩", got "…J-6_PgEvufOhA.aw⟨4⟩A2w.Y_wukUN2fp3b…"

header set-cookie:

```diff
- session=.eJyVkUFOwzAQRe-SNUGxm8RJDoBEEaxAlCJkTeNJY5HYkT1tVRB3xw0NLbBiY_k__T-eGb9HsKFWertxNUZV1NkauuhipG9_ce1dI8m-ogmQJbxhwGDFeZEAy9OCKSVYljERzqTmTDRJkfOQG9D1PqqeQ12lqXIIKlAFvl1ZcGoCaNRgtaEKXN3qLZ6j3xZCT-d65zQdAq32ZN2-UtjhD3AscJLk9kF7rMM1yC2OI07aEoxxj0TarP2U_9bTg4QGDPUwTI4TmCwbj67qwcD6W43el-NmJA62bqOKswlstAobRlWXGQDEiqUQp6LJ41Uyg5hnTTpLGyHSMgkFne0OnwSq12bs0HttjRxLLK_md0vg8VDKGy_pqct4DoZli_UsXuT3hcEH9ng9L-a727OoJ3CESgJFFRNlnoiiLMvLjIs0Kb4mkP_p8BAw0J-6_PgEvufOhA.aw3[..]; HttpOnly; Path=/; SameSite=Lax
+ session=.eJyVkUFOwzAQRe-SNUGxm8RJDoBEEaxAlCJkTeNJY5HYkT1tVRB3xw0NLbBiY_k__T-eGb9HsKFWertxNUZV1NkauuhipG9_ce1dI8m-ogmQJbxhwGDFeZEAy9OCKSVYljERzqTmTDRJkfOQG9D1PqqeQ12lqXIIKlAFvl1ZcGoCaNRgtaEKXN3qLZ6j3xZCT-d65zQdAq32ZN2-UtjhD3AscJLk9kF7rMM1yC2OI07aEoxxj0TarP2U_9bTg4QGDPUwTI4TmCwbj67qwcD6W43el-NmJA62bqOKswlstAobRlWXGQDEiqUQp6LJ41Uyg5hnTTpLGyHSMgkFne0OnwSq12bs0HttjRxLLK_md0vg8VDKGy_pqct4DoZli_UsXuT3hcEH9ng9L-a727OoJ3CESgJFFRNlnoiiLMvLjIs0Kb4mkP_p8BAw0J-6_PgEvufOhA.aw4A2w.Y_wukUN2fp3bmRAoT4oI1tQPSw0; HttpOnly; Path=/; SameSite=Lax
```

### 525-llm-test-viewer

Arguments: `POST /admin/llm-test`

at header set-cookie, line 1, column 389, char 388: expected "…uf_X8_ALNfozv.aw⟨3⟩", got "…uf_X8_ALNfozv.aw⟨4⟩A2w.58-EiDcXfGLy…"

header set-cookie:

```diff
- session=.eJyVj0FPxCAUhP8L560pXUqhNzXezKqbqAdjCIXHltgFFqira_zvdlebmHjyON_LzJv5QHLMvUh-jApQiwav5IAWJ3r4i1WKRmT_Am6CROFa07o2YDpCSKcZLQ03VU2ZqTsCuCLAmcaTL0DcJtQ-IS1T33kZdRtB6ukCTgdvXZ51b1P28X2WCXK2bpNmncFJl7cyfIPnn2gBwasetRWewWj1VJFVtVRsWRXSUFqQsiFFp7EuNGVlSSrSYUOn1OiH48pXC3uIp68pWe_EKWP9cI93b2EtiovNzeNypYfrcXclzy85dTasVnvl727xgZiw_2VNWcYMWsiMWtxwWjaMc37GmoYQShZoTBDFfzoeDU5uf_X8_ALNfozv.aw3[..]; HttpOnly; Path=/; SameSite=Lax
+ session=.eJyVj0FPxCAUhP8L560pXUqhNzXezKqbqAdjCIXHltgFFqira_zvdlebmHjyON_LzJv5QHLMvUh-jApQiwav5IAWJ3r4i1WKRmT_Am6CROFa07o2YDpCSKcZLQ03VU2ZqTsCuCLAmcaTL0DcJtQ-IS1T33kZdRtB6ukCTgdvXZ51b1P28X2WCXK2bpNmncFJl7cyfIPnn2gBwasetRWewWj1VJFVtVRsWRXSUFqQsiFFp7EuNGVlSSrSYUOn1OiH48pXC3uIp68pWe_EKWP9cI93b2EtiovNzeNypYfrcXclzy85dTasVnvl727xgZiw_2VNWcYMWsiMWtxwWjaMc37GmoYQShZoTBDFfzoeDU5uf_X8_ALNfozv.aw4A2w.58-EiDcXfGLyWAyq9hSjk5M097A; HttpOnly; Path=/; SameSite=Lax
```

### 526-llm-status-pending

Arguments: `GET /admin/llm-test/status/unknown-task-id`

at header set-cookie, line 1, column 467, char 466: expected "…J-6_PgEvufOhA.aw⟨3⟩", got "…J-6_PgEvufOhA.aw⟨4⟩A3A.mZ3I9MYi7T3-…"

header set-cookie:

```diff
- session=.eJyVkUFOwzAQRe-SNUGxm8RJDoBEEaxAlCJkTeNJY5HYkT1tVRB3xw0NLbBiY_k__T-eGb9HsKFWertxNUZV1NkauuhipG9_ce1dI8m-ogmQJbxhwGDFeZEAy9OCKSVYljERzqTmTDRJkfOQG9D1PqqeQ12lqXIIKlAFvl1ZcGoCaNRgtaEKXN3qLZ6j3xZCT-d65zQdAq32ZN2-UtjhD3AscJLk9kF7rMM1yC2OI07aEoxxj0TarP2U_9bTg4QGDPUwTI4TmCwbj67qwcD6W43el-NmJA62bqOKswlstAobRlWXGQDEiqUQp6LJ41Uyg5hnTTpLGyHSMgkFne0OnwSq12bs0HttjRxLLK_md0vg8VDKGy_pqct4DoZli_UsXuT3hcEH9ng9L-a727OoJ3CESgJFFRNlnoiiLMvLjIs0Kb4mkP_p8BAw0J-6_PgEvufOhA.aw3[..]; HttpOnly; Path=/; SameSite=Lax
+ session=.eJyVkUFOwzAQRe-SNUGxm8RJDoBEEaxAlCJkTeNJY5HYkT1tVRB3xw0NLbBiY_k__T-eGb9HsKFWertxNUZV1NkauuhipG9_ce1dI8m-ogmQJbxhwGDFeZEAy9OCKSVYljERzqTmTDRJkfOQG9D1PqqeQ12lqXIIKlAFvl1ZcGoCaNRgtaEKXN3qLZ6j3xZCT-d65zQdAq32ZN2-UtjhD3AscJLk9kF7rMM1yC2OI07aEoxxj0TarP2U_9bTg4QGDPUwTI4TmCwbj67qwcD6W43el-NmJA62bqOKswlstAobRlWXGQDEiqUQp6LJ41Uyg5hnTTpLGyHSMgkFne0OnwSq12bs0HttjRxLLK_md0vg8VDKGy_pqct4DoZli_UsXuT3hcEH9ng9L-a727OoJ3CESgJFFRNlnoiiLMvLjIs0Kb4mkP_p8BAw0J-6_PgEvufOhA.aw4A3A.mZ3I9MYi7T3-UKT5bUmhy1GL91U; HttpOnly; Path=/; SameSite=Lax
```

### 527-llm-status-viewer

Arguments: `GET /admin/llm-test/status/unknown-task-id`

at header set-cookie, line 1, column 389, char 388: expected "…uf_X8_ALNfozv.aw⟨3⟩", got "…uf_X8_ALNfozv.aw⟨4⟩A3A.bq39kVY7QKKr…"

header set-cookie:

```diff
- session=.eJyVj0FPxCAUhP8L560pXUqhNzXezKqbqAdjCIXHltgFFqira_zvdlebmHjyON_LzJv5QHLMvUh-jApQiwav5IAWJ3r4i1WKRmT_Am6CROFa07o2YDpCSKcZLQ03VU2ZqTsCuCLAmcaTL0DcJtQ-IS1T33kZdRtB6ukCTgdvXZ51b1P28X2WCXK2bpNmncFJl7cyfIPnn2gBwasetRWewWj1VJFVtVRsWRXSUFqQsiFFp7EuNGVlSSrSYUOn1OiH48pXC3uIp68pWe_EKWP9cI93b2EtiovNzeNypYfrcXclzy85dTasVnvl727xgZiw_2VNWcYMWsiMWtxwWjaMc37GmoYQShZoTBDFfzoeDU5uf_X8_ALNfozv.aw3[..]; HttpOnly; Path=/; SameSite=Lax
+ session=.eJyVj0FPxCAUhP8L560pXUqhNzXezKqbqAdjCIXHltgFFqira_zvdlebmHjyON_LzJv5QHLMvUh-jApQiwav5IAWJ3r4i1WKRmT_Am6CROFa07o2YDpCSKcZLQ03VU2ZqTsCuCLAmcaTL0DcJtQ-IS1T33kZdRtB6ukCTgdvXZ51b1P28X2WCXK2bpNmncFJl7cyfIPnn2gBwasetRWewWj1VJFVtVRsWRXSUFqQsiFFp7EuNGVlSSrSYUOn1OiH48pXC3uIp68pWe_EKWP9cI93b2EtiovNzeNypYfrcXclzy85dTasVnvl727xgZiw_2VNWcYMWsiMWtxwWjaMc37GmoYQShZoTBDFfzoeDU5uf_X8_ALNfozv.aw4A3A.bq39kVY7QKKrJvhUKmeRxhQBGj8; HttpOnly; Path=/; SameSite=Lax
```

### 532-feedback-list

Arguments: `POST /api/feedback`

at header set-cookie, line 1, column 467, char 466: expected "…J-6_PgEvufOhA.aw⟨3⟩", got "…J-6_PgEvufOhA.aw⟨4⟩A3g.B5H-U7dO-xeO…"

header set-cookie:

```diff
- session=.eJyVkUFOwzAQRe-SNUGxm8RJDoBEEaxAlCJkTeNJY5HYkT1tVRB3xw0NLbBiY_k__T-eGb9HsKFWertxNUZV1NkauuhipG9_ce1dI8m-ogmQJbxhwGDFeZEAy9OCKSVYljERzqTmTDRJkfOQG9D1PqqeQ12lqXIIKlAFvl1ZcGoCaNRgtaEKXN3qLZ6j3xZCT-d65zQdAq32ZN2-UtjhD3AscJLk9kF7rMM1yC2OI07aEoxxj0TarP2U_9bTg4QGDPUwTI4TmCwbj67qwcD6W43el-NmJA62bqOKswlstAobRlWXGQDEiqUQp6LJ41Uyg5hnTTpLGyHSMgkFne0OnwSq12bs0HttjRxLLK_md0vg8VDKGy_pqct4DoZli_UsXuT3hcEH9ng9L-a727OoJ3CESgJFFRNlnoiiLMvLjIs0Kb4mkP_p8BAw0J-6_PgEvufOhA.aw3[..]; HttpOnly; Path=/; SameSite=Lax
+ session=.eJyVkUFOwzAQRe-SNUGxm8RJDoBEEaxAlCJkTeNJY5HYkT1tVRB3xw0NLbBiY_k__T-eGb9HsKFWertxNUZV1NkauuhipG9_ce1dI8m-ogmQJbxhwGDFeZEAy9OCKSVYljERzqTmTDRJkfOQG9D1PqqeQ12lqXIIKlAFvl1ZcGoCaNRgtaEKXN3qLZ6j3xZCT-d65zQdAq32ZN2-UtjhD3AscJLk9kF7rMM1yC2OI07aEoxxj0TarP2U_9bTg4QGDPUwTI4TmCwbj67qwcD6W43el-NmJA62bqOKswlstAobRlWXGQDEiqUQp6LJ41Uyg5hnTTpLGyHSMgkFne0OnwSq12bs0HttjRxLLK_md0vg8VDKGy_pqct4DoZli_UsXuT3hcEH9ng9L-a727OoJ3CESgJFFRNlnoiiLMvLjIs0Kb4mkP_p8BAw0J-6_PgEvufOhA.aw4A3g.B5H-U7dO-xeOQx4xF6fqr9V7ByE; HttpOnly; Path=/; SameSite=Lax
```

at body, line 23, column 97, char 1402: expected "…jMjE3ZjA4NjIi.aw⟨3⟩", got "…jMjE3ZjA4NjIi.aw⟨4⟩A3g.K0q1W8f3yjbE…"

body:

```diff
  ⋮
      <link href="/static/css/hookwise-console.css?v=5eb33b94e179" rel="stylesheet">
      <meta name="hookwise-logo-url" content="/static/img/logo.png?v=6bac096cb166">
      <meta name="hookwise-ticket-url-template" content="http://127.0.0.1:38923/v4_6_release/services/system_io/Service/fv_sr100_request.rails?service_recid={ticket_id}">
-     <meta name="csrf-token" content="IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw3[..]">
+     <meta name="csrf-token" content="IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw4A3g.K0q1W8f3yjbEoArLix_zL3O1iWk">
      <meta name="hw-account" content="[..]">
      
      <meta name="hw-perms" content="audit:read dashboard:read endpoint:archive endpoint:read endpoint:test endpoint:write history:delete history:read history:retry secret:reveal secret:rotate settings:read settings:write tenantmap:read tenantmap:write user:manage user:read">
  ⋮
  </head>
  
  <body class="" hx-boost="true"
-     hx-headers='{"X-CSRFToken": "IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw3[..]"}'>
+     hx-headers='{"X-CSRFToken": "IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw4A3g.K0q1W8f3yjbEoArLix_zL3O1iWk"}'>
      
      
  <svg xmlns="http://www.w3.org/2000/svg" class="hw-sprite" aria-hidden="true" focusable="false">
  ⋮
                  </a>
                  
                  <form action="/logout" method="POST" hx-boost="false" style="display: contents">
-                     <input type="hidden" name="csrf_token" value="IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw3[..]">
+                     <input type="hidden" name="csrf_token" value="IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw4A3g.K0q1W8f3yjbEoArLix_zL3O1iWk">
                      <button type="submit" class="nav-link nav-logout">
                          
  <svg class="nav-icon" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true" focusable="false">
  ⋮
```

### 533-trigger-timeout-check

Arguments: `POST /api/activity/trigger-timeout-check`

at header set-cookie, line 1, column 467, char 466: expected "…J-6_PgEvufOhA.aw⟨3⟩", got "…J-6_PgEvufOhA.aw⟨4⟩A3w.6ivVBnRKsQE1…"

header set-cookie:

```diff
- session=.eJyVkUFOwzAQRe-SNUGxm8RJDoBEEaxAlCJkTeNJY5HYkT1tVRB3xw0NLbBiY_k__T-eGb9HsKFWertxNUZV1NkauuhipG9_ce1dI8m-ogmQJbxhwGDFeZEAy9OCKSVYljERzqTmTDRJkfOQG9D1PqqeQ12lqXIIKlAFvl1ZcGoCaNRgtaEKXN3qLZ6j3xZCT-d65zQdAq32ZN2-UtjhD3AscJLk9kF7rMM1yC2OI07aEoxxj0TarP2U_9bTg4QGDPUwTI4TmCwbj67qwcD6W43el-NmJA62bqOKswlstAobRlWXGQDEiqUQp6LJ41Uyg5hnTTpLGyHSMgkFne0OnwSq12bs0HttjRxLLK_md0vg8VDKGy_pqct4DoZli_UsXuT3hcEH9ng9L-a727OoJ3CESgJFFRNlnoiiLMvLjIs0Kb4mkP_p8BAw0J-6_PgEvufOhA.aw3[..]; HttpOnly; Path=/; SameSite=Lax
+ session=.eJyVkUFOwzAQRe-SNUGxm8RJDoBEEaxAlCJkTeNJY5HYkT1tVRB3xw0NLbBiY_k__T-eGb9HsKFWertxNUZV1NkauuhipG9_ce1dI8m-ogmQJbxhwGDFeZEAy9OCKSVYljERzqTmTDRJkfOQG9D1PqqeQ12lqXIIKlAFvl1ZcGoCaNRgtaEKXN3qLZ6j3xZCT-d65zQdAq32ZN2-UtjhD3AscJLk9kF7rMM1yC2OI07aEoxxj0TarP2U_9bTg4QGDPUwTI4TmCwbj67qwcD6W43el-NmJA62bqOKswlstAobRlWXGQDEiqUQp6LJ41Uyg5hnTTpLGyHSMgkFne0OnwSq12bs0HttjRxLLK_md0vg8VDKGy_pqct4DoZli_UsXuT3hcEH9ng9L-a727OoJ3CESgJFFRNlnoiiLMvLjIs0Kb4mkP_p8BAw0J-6_PgEvufOhA.aw4A3w.6ivVBnRKsQE1RYiM7DPS60JZ34c; HttpOnly; Path=/; SameSite=Lax
```

### 534-trigger-timeout-viewer

Arguments: `POST /api/activity/trigger-timeout-check`

at header set-cookie, line 1, column 389, char 388: expected "…uf_X8_ALNfozv.aw⟨3⟩", got "…uf_X8_ALNfozv.aw⟨4⟩A3w.0J-rj-nlIPD1…"

header set-cookie:

```diff
- session=.eJyVj0FPxCAUhP8L560pXUqhNzXezKqbqAdjCIXHltgFFqira_zvdlebmHjyON_LzJv5QHLMvUh-jApQiwav5IAWJ3r4i1WKRmT_Am6CROFa07o2YDpCSKcZLQ03VU2ZqTsCuCLAmcaTL0DcJtQ-IS1T33kZdRtB6ukCTgdvXZ51b1P28X2WCXK2bpNmncFJl7cyfIPnn2gBwasetRWewWj1VJFVtVRsWRXSUFqQsiFFp7EuNGVlSSrSYUOn1OiH48pXC3uIp68pWe_EKWP9cI93b2EtiovNzeNypYfrcXclzy85dTasVnvl727xgZiw_2VNWcYMWsiMWtxwWjaMc37GmoYQShZoTBDFfzoeDU5uf_X8_ALNfozv.aw3[..]; HttpOnly; Path=/; SameSite=Lax
+ session=.eJyVj0FPxCAUhP8L560pXUqhNzXezKqbqAdjCIXHltgFFqira_zvdlebmHjyON_LzJv5QHLMvUh-jApQiwav5IAWJ3r4i1WKRmT_Am6CROFa07o2YDpCSKcZLQ03VU2ZqTsCuCLAmcaTL0DcJtQ-IS1T33kZdRtB6ukCTgdvXZ51b1P28X2WCXK2bpNmncFJl7cyfIPnn2gBwasetRWewWj1VJFVtVRsWRXSUFqQsiFFp7EuNGVlSSrSYUOn1OiH48pXC3uIp68pWe_EKWP9cI93b2EtiovNzeNypYfrcXclzy85dTasVnvl727xgZiw_2VNWcYMWsiMWtxwWjaMc37GmoYQShZoTBDFfzoeDU5uf_X8_ALNfozv.aw4A3w.0J-rj-nlIPD1ymHTzKxP0evK_yI; HttpOnly; Path=/; SameSite=Lax
```

### 535-backup

Arguments: `GET /admin/backup`

at header set-cookie, line 1, column 467, char 466: expected "…J-6_PgEvufOhA.aw⟨3⟩", got "…J-6_PgEvufOhA.aw⟨4⟩A4A.nidanAnx_2bA…"

header set-cookie:

```diff
- session=.eJyVkUFOwzAQRe-SNUGxm8RJDoBEEaxAlCJkTeNJY5HYkT1tVRB3xw0NLbBiY_k__T-eGb9HsKFWertxNUZV1NkauuhipG9_ce1dI8m-ogmQJbxhwGDFeZEAy9OCKSVYljERzqTmTDRJkfOQG9D1PqqeQ12lqXIIKlAFvl1ZcGoCaNRgtaEKXN3qLZ6j3xZCT-d65zQdAq32ZN2-UtjhD3AscJLk9kF7rMM1yC2OI07aEoxxj0TarP2U_9bTg4QGDPUwTI4TmCwbj67qwcD6W43el-NmJA62bqOKswlstAobRlWXGQDEiqUQp6LJ41Uyg5hnTTpLGyHSMgkFne0OnwSq12bs0HttjRxLLK_md0vg8VDKGy_pqct4DoZli_UsXuT3hcEH9ng9L-a727OoJ3CESgJFFRNlnoiiLMvLjIs0Kb4mkP_p8BAw0J-6_PgEvufOhA.aw3[..]; HttpOnly; Path=/; SameSite=Lax
+ session=.eJyVkUFOwzAQRe-SNUGxm8RJDoBEEaxAlCJkTeNJY5HYkT1tVRB3xw0NLbBiY_k__T-eGb9HsKFWertxNUZV1NkauuhipG9_ce1dI8m-ogmQJbxhwGDFeZEAy9OCKSVYljERzqTmTDRJkfOQG9D1PqqeQ12lqXIIKlAFvl1ZcGoCaNRgtaEKXN3qLZ6j3xZCT-d65zQdAq32ZN2-UtjhD3AscJLk9kF7rMM1yC2OI07aEoxxj0TarP2U_9bTg4QGDPUwTI4TmCwbj67qwcD6W43el-NmJA62bqOKswlstAobRlWXGQDEiqUQp6LJ41Uyg5hnTTpLGyHSMgkFne0OnwSq12bs0HttjRxLLK_md0vg8VDKGy_pqct4DoZli_UsXuT3hcEH9ng9L-a727OoJ3CESgJFFRNlnoiiLMvLjIs0Kb4mkP_p8BAw0J-6_PgEvufOhA.aw4A4A.nidanAnx_2bAuVJ3mtlCsrWM9qM; HttpOnly; Path=/; SameSite=Lax
```

### 536-backup-operator

Arguments: `GET /admin/backup`

at header set-cookie, line 1, column 453, char 452: expected "…wZ_U-vwCrDrzL.aw⟨3⟩", got "…wZ_U-vwCrDrzL.aw⟨4⟩A4A.79f4LaNhhdt-…"

header set-cookie:

```diff
- session=.eJyVkU9PwzAMxb9LzytKaZv-uXGAgrggDTZNCFVu4tBqXVMSt9NAfHeyQsXETtzyfvKzn50PDwaqS6sHI9DLvVYLaL3FRN_PsbBGlaS32DmYZplkIgMRCs5QVVGYhVIlikPEKwVchUJmgeTO16PZWS9_dn1lQ7lBkI5KsHWlwcgZYCd73XSUgxF1M-Ip-ltCaOlU701DR0PdWNLmMNf_SjIHpy0K93RyxGmjWWuCyW6RqOle7ewn7KCjHfTn4Hviy892JfZa1F5-GcxgaKS7EuMxBCqWPk_D2I8YQz9jUvmViqswqlQgo9i1Nbo9HnqwaKYU1ja6K6cOxV3R7rfrR0wLfour0VxtlsUG7pfVKnl6eGPjDV37fB3HiT2xWgJDKEsgLw-SjLPE_Vd2kQQsjXmymCaV_0l4NHSwO6bUbkFwZ_U-vwCrDrzL.aw3[..]; HttpOnly; Path=/; SameSite=Lax
+ session=.eJyVkU9PwzAMxb9LzytKaZv-uXGAgrggDTZNCFVu4tBqXVMSt9NAfHeyQsXETtzyfvKzn50PDwaqS6sHI9DLvVYLaL3FRN_PsbBGlaS32DmYZplkIgMRCs5QVVGYhVIlikPEKwVchUJmgeTO16PZWS9_dn1lQ7lBkI5KsHWlwcgZYCd73XSUgxF1M-Ip-ltCaOlU701DR0PdWNLmMNf_SjIHpy0K93RyxGmjWWuCyW6RqOle7ewn7KCjHfTn4Hviy892JfZa1F5-GcxgaKS7EuMxBCqWPk_D2I8YQz9jUvmViqswqlQgo9i1Nbo9HnqwaKYU1ja6K6cOxV3R7rfrR0wLfour0VxtlsUG7pfVKnl6eGPjDV37fB3HiT2xWgJDKEsgLw-SjLPE_Vd2kQQsjXmymCaV_0l4NHSwO6bUbkFwZ_U-vwCrDrzL.aw4A4A.79f4LaNhhdt-SZQD8Yx7de6i8zY; HttpOnly; Path=/; SameSite=Lax
```

at body, line 23, column 97, char 1402: expected "…2ZjNjZDkxZDYi.aw⟨3⟩", got "…2ZjNjZDkxZDYi.aw⟨4⟩A4A.S1JE9lQaDLzu…"

body:

```diff
  ⋮
      <link href="/static/css/hookwise-console.css?v=5eb33b94e179" rel="stylesheet">
      <meta name="hookwise-logo-url" content="/static/img/logo.png?v=6bac096cb166">
      <meta name="hookwise-ticket-url-template" content="http://127.0.0.1:38923/v4_6_release/services/system_io/Service/fv_sr100_request.rails?service_recid={ticket_id}">
-     <meta name="csrf-token" content="Ijg5OWQwYzlhYzNjNjBlZmI0MzkzZGY3ZjZhNDZiZmE2ZjNjZDkxZDYi.aw3[..]">
+     <meta name="csrf-token" content="Ijg5OWQwYzlhYzNjNjBlZmI0MzkzZGY3ZjZhNDZiZmE2ZjNjZDkxZDYi.aw4A4A.S1JE9lQaDLzuFarLn03JpF-2M-I">
      <meta name="hw-account" content="[..]">
      
      <meta name="hw-perms" content="audit:read dashboard:read endpoint:archive endpoint:read endpoint:test endpoint:write history:read history:retry secret:reveal secret:rotate settings:read tenantmap:read tenantmap:write">
  ⋮
  </head>
  
  <body class="" hx-boost="true"
-     hx-headers='{"X-CSRFToken": "Ijg5OWQwYzlhYzNjNjBlZmI0MzkzZGY3ZjZhNDZiZmE2ZjNjZDkxZDYi.aw3[..]"}'>
+     hx-headers='{"X-CSRFToken": "Ijg5OWQwYzlhYzNjNjBlZmI0MzkzZGY3ZjZhNDZiZmE2ZjNjZDkxZDYi.aw4A4A.S1JE9lQaDLzuFarLn03JpF-2M-I"}'>
      
      
  <svg xmlns="http://www.w3.org/2000/svg" class="hw-sprite" aria-hidden="true" focusable="false">
  ⋮
                  </a>
                  
                  <form action="/logout" method="POST" hx-boost="false" style="display: contents">
-                     <input type="hidden" name="csrf_token" value="Ijg5OWQwYzlhYzNjNjBlZmI0MzkzZGY3ZjZhNDZiZmE2ZjNjZDkxZDYi.aw3[..]">
+                     <input type="hidden" name="csrf_token" value="Ijg5OWQwYzlhYzNjNjBlZmI0MzkzZGY3ZjZhNDZiZmE2ZjNjZDkxZDYi.aw4A4A.S1JE9lQaDLzuFarLn03JpF-2M-I">
                      <button type="submit" class="nav-link nav-logout">
                          
  <svg class="nav-icon" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true" focusable="false">
  ⋮
```

### 537-restore-no-file

Arguments: `POST /admin/restore`

at header set-cookie, line 1, column 467, char 466: expected "…J-6_PgEvufOhA.aw⟨3⟩", got "…J-6_PgEvufOhA.aw⟨4⟩A4Q.-2WDfXXllz2k…"

header set-cookie:

```diff
- session=.eJyVkUFOwzAQRe-SNUGxm8RJDoBEEaxAlCJkTeNJY5HYkT1tVRB3xw0NLbBiY_k__T-eGb9HsKFWertxNUZV1NkauuhipG9_ce1dI8m-ogmQJbxhwGDFeZEAy9OCKSVYljERzqTmTDRJkfOQG9D1PqqeQ12lqXIIKlAFvl1ZcGoCaNRgtaEKXN3qLZ6j3xZCT-d65zQdAq32ZN2-UtjhD3AscJLk9kF7rMM1yC2OI07aEoxxj0TarP2U_9bTg4QGDPUwTI4TmCwbj67qwcD6W43el-NmJA62bqOKswlstAobRlWXGQDEiqUQp6LJ41Uyg5hnTTpLGyHSMgkFne0OnwSq12bs0HttjRxLLK_md0vg8VDKGy_pqct4DoZli_UsXuT3hcEH9ng9L-a727OoJ3CESgJFFRNlnoiiLMvLjIs0Kb4mkP_p8BAw0J-6_PgEvufOhA.aw3[..]; HttpOnly; Path=/; SameSite=Lax
+ session=.eJyVkUFOwzAQRe-SNUGxm8RJDoBEEaxAlCJkTeNJY5HYkT1tVRB3xw0NLbBiY_k__T-eGb9HsKFWertxNUZV1NkauuhipG9_ce1dI8m-ogmQJbxhwGDFeZEAy9OCKSVYljERzqTmTDRJkfOQG9D1PqqeQ12lqXIIKlAFvl1ZcGoCaNRgtaEKXN3qLZ6j3xZCT-d65zQdAq32ZN2-UtjhD3AscJLk9kF7rMM1yC2OI07aEoxxj0TarP2U_9bTg4QGDPUwTI4TmCwbj67qwcD6W43el-NmJA62bqOKswlstAobRlWXGQDEiqUQp6LJ41Uyg5hnTTpLGyHSMgkFne0OnwSq12bs0HttjRxLLK_md0vg8VDKGy_pqct4DoZli_UsXuT3hcEH9ng9L-a727OoJ3CESgJFFRNlnoiiLMvLjIs0Kb4mkP_p8BAw0J-6_PgEvufOhA.aw4A4Q.-2WDfXXllz2kdllg7R9wrS6-004; HttpOnly; Path=/; SameSite=Lax
```

### 538-restore-garbage

Arguments: `POST /admin/restore`

at header set-cookie, line 1, column 467, char 466: expected "…J-6_PgEvufOhA.aw⟨3⟩", got "…J-6_PgEvufOhA.aw⟨4⟩A4Q.-2WDfXXllz2k…"

header set-cookie:

```diff
- session=.eJyVkUFOwzAQRe-SNUGxm8RJDoBEEaxAlCJkTeNJY5HYkT1tVRB3xw0NLbBiY_k__T-eGb9HsKFWertxNUZV1NkauuhipG9_ce1dI8m-ogmQJbxhwGDFeZEAy9OCKSVYljERzqTmTDRJkfOQG9D1PqqeQ12lqXIIKlAFvl1ZcGoCaNRgtaEKXN3qLZ6j3xZCT-d65zQdAq32ZN2-UtjhD3AscJLk9kF7rMM1yC2OI07aEoxxj0TarP2U_9bTg4QGDPUwTI4TmCwbj67qwcD6W43el-NmJA62bqOKswlstAobRlWXGQDEiqUQp6LJ41Uyg5hnTTpLGyHSMgkFne0OnwSq12bs0HttjRxLLK_md0vg8VDKGy_pqct4DoZli_UsXuT3hcEH9ng9L-a727OoJ3CESgJFFRNlnoiiLMvLjIs0Kb4mkP_p8BAw0J-6_PgEvufOhA.aw3[..]; HttpOnly; Path=/; SameSite=Lax
+ session=.eJyVkUFOwzAQRe-SNUGxm8RJDoBEEaxAlCJkTeNJY5HYkT1tVRB3xw0NLbBiY_k__T-eGb9HsKFWertxNUZV1NkauuhipG9_ce1dI8m-ogmQJbxhwGDFeZEAy9OCKSVYljERzqTmTDRJkfOQG9D1PqqeQ12lqXIIKlAFvl1ZcGoCaNRgtaEKXN3qLZ6j3xZCT-d65zQdAq32ZN2-UtjhD3AscJLk9kF7rMM1yC2OI07aEoxxj0TarP2U_9bTg4QGDPUwTI4TmCwbj67qwcD6W43el-NmJA62bqOKswlstAobRlWXGQDEiqUQp6LJ41Uyg5hnTTpLGyHSMgkFne0OnwSq12bs0HttjRxLLK_md0vg8VDKGy_pqct4DoZli_UsXuT3hcEH9ng9L-a727OoJ3CESgJFFRNlnoiiLMvLjIs0Kb4mkP_p8BAw0J-6_PgEvufOhA.aw4A4Q.-2WDfXXllz2kdllg7R9wrS6-004; HttpOnly; Path=/; SameSite=Lax
```

### 539-restore-bad-version

Arguments: `POST /admin/restore`

at header set-cookie, line 1, column 467, char 466: expected "…J-6_PgEvufOhA.aw⟨3⟩", got "…J-6_PgEvufOhA.aw⟨4⟩A4g.4_sOdJQ-46w_…"

header set-cookie:

```diff
- session=.eJyVkUFOwzAQRe-SNUGxm8RJDoBEEaxAlCJkTeNJY5HYkT1tVRB3xw0NLbBiY_k__T-eGb9HsKFWertxNUZV1NkauuhipG9_ce1dI8m-ogmQJbxhwGDFeZEAy9OCKSVYljERzqTmTDRJkfOQG9D1PqqeQ12lqXIIKlAFvl1ZcGoCaNRgtaEKXN3qLZ6j3xZCT-d65zQdAq32ZN2-UtjhD3AscJLk9kF7rMM1yC2OI07aEoxxj0TarP2U_9bTg4QGDPUwTI4TmCwbj67qwcD6W43el-NmJA62bqOKswlstAobRlWXGQDEiqUQp6LJ41Uyg5hnTTpLGyHSMgkFne0OnwSq12bs0HttjRxLLK_md0vg8VDKGy_pqct4DoZli_UsXuT3hcEH9ng9L-a727OoJ3CESgJFFRNlnoiiLMvLjIs0Kb4mkP_p8BAw0J-6_PgEvufOhA.aw3[..]; HttpOnly; Path=/; SameSite=Lax
+ session=.eJyVkUFOwzAQRe-SNUGxm8RJDoBEEaxAlCJkTeNJY5HYkT1tVRB3xw0NLbBiY_k__T-eGb9HsKFWertxNUZV1NkauuhipG9_ce1dI8m-ogmQJbxhwGDFeZEAy9OCKSVYljERzqTmTDRJkfOQG9D1PqqeQ12lqXIIKlAFvl1ZcGoCaNRgtaEKXN3qLZ6j3xZCT-d65zQdAq32ZN2-UtjhD3AscJLk9kF7rMM1yC2OI07aEoxxj0TarP2U_9bTg4QGDPUwTI4TmCwbj67qwcD6W43el-NmJA62bqOKswlstAobRlWXGQDEiqUQp6LJ41Uyg5hnTTpLGyHSMgkFne0OnwSq12bs0HttjRxLLK_md0vg8VDKGy_pqct4DoZli_UsXuT3hcEH9ng9L-a727OoJ3CESgJFFRNlnoiiLMvLjIs0Kb4mkP_p8BAw0J-6_PgEvufOhA.aw4A4g.4_sOdJQ-46w_d7ZbyIoOzgBSuJ4; HttpOnly; Path=/; SameSite=Lax
```

### 540-restore-unhashable-version

Arguments: `POST /admin/restore`

at header set-cookie, line 1, column 467, char 466: expected "…J-6_PgEvufOhA.aw⟨3⟩", got "…J-6_PgEvufOhA.aw⟨4⟩A4g.4_sOdJQ-46w_…"

header set-cookie:

```diff
- session=.eJyVkUFOwzAQRe-SNUGxm8RJDoBEEaxAlCJkTeNJY5HYkT1tVRB3xw0NLbBiY_k__T-eGb9HsKFWertxNUZV1NkauuhipG9_ce1dI8m-ogmQJbxhwGDFeZEAy9OCKSVYljERzqTmTDRJkfOQG9D1PqqeQ12lqXIIKlAFvl1ZcGoCaNRgtaEKXN3qLZ6j3xZCT-d65zQdAq32ZN2-UtjhD3AscJLk9kF7rMM1yC2OI07aEoxxj0TarP2U_9bTg4QGDPUwTI4TmCwbj67qwcD6W43el-NmJA62bqOKswlstAobRlWXGQDEiqUQp6LJ41Uyg5hnTTpLGyHSMgkFne0OnwSq12bs0HttjRxLLK_md0vg8VDKGy_pqct4DoZli_UsXuT3hcEH9ng9L-a727OoJ3CESgJFFRNlnoiiLMvLjIs0Kb4mkP_p8BAw0J-6_PgEvufOhA.aw3[..]; HttpOnly; Path=/; SameSite=Lax
+ session=.eJyVkUFOwzAQRe-SNUGxm8RJDoBEEaxAlCJkTeNJY5HYkT1tVRB3xw0NLbBiY_k__T-eGb9HsKFWertxNUZV1NkauuhipG9_ce1dI8m-ogmQJbxhwGDFeZEAy9OCKSVYljERzqTmTDRJkfOQG9D1PqqeQ12lqXIIKlAFvl1ZcGoCaNRgtaEKXN3qLZ6j3xZCT-d65zQdAq32ZN2-UtjhD3AscJLk9kF7rMM1yC2OI07aEoxxj0TarP2U_9bTg4QGDPUwTI4TmCwbj67qwcD6W43el-NmJA62bqOKswlstAobRlWXGQDEiqUQp6LJ41Uyg5hnTTpLGyHSMgkFne0OnwSq12bs0HttjRxLLK_md0vg8VDKGy_pqct4DoZli_UsXuT3hcEH9ng9L-a727OoJ3CESgJFFRNlnoiiLMvLjIs0Kb4mkP_p8BAw0J-6_PgEvufOhA.aw4A4g.4_sOdJQ-46w_d7ZbyIoOzgBSuJ4; HttpOnly; Path=/; SameSite=Lax
```

### 541-restore-python-backup

Arguments: `POST /admin/restore`

at header set-cookie, line 1, column 467, char 466: expected "…J-6_PgEvufOhA.aw⟨3⟩", got "…J-6_PgEvufOhA.aw⟨4⟩A4g.4_sOdJQ-46w_…"

header set-cookie:

```diff
- session=.eJyVkUFOwzAQRe-SNUGxm8RJDoBEEaxAlCJkTeNJY5HYkT1tVRB3xw0NLbBiY_k__T-eGb9HsKFWertxNUZV1NkauuhipG9_ce1dI8m-ogmQJbxhwGDFeZEAy9OCKSVYljERzqTmTDRJkfOQG9D1PqqeQ12lqXIIKlAFvl1ZcGoCaNRgtaEKXN3qLZ6j3xZCT-d65zQdAq32ZN2-UtjhD3AscJLk9kF7rMM1yC2OI07aEoxxj0TarP2U_9bTg4QGDPUwTI4TmCwbj67qwcD6W43el-NmJA62bqOKswlstAobRlWXGQDEiqUQp6LJ41Uyg5hnTTpLGyHSMgkFne0OnwSq12bs0HttjRxLLK_md0vg8VDKGy_pqct4DoZli_UsXuT3hcEH9ng9L-a727OoJ3CESgJFFRNlnoiiLMvLjIs0Kb4mkP_p8BAw0J-6_PgEvufOhA.aw3[..]; HttpOnly; Path=/; SameSite=Lax
+ session=.eJyVkUFOwzAQRe-SNUGxm8RJDoBEEaxAlCJkTeNJY5HYkT1tVRB3xw0NLbBiY_k__T-eGb9HsKFWertxNUZV1NkauuhipG9_ce1dI8m-ogmQJbxhwGDFeZEAy9OCKSVYljERzqTmTDRJkfOQG9D1PqqeQ12lqXIIKlAFvl1ZcGoCaNRgtaEKXN3qLZ6j3xZCT-d65zQdAq32ZN2-UtjhD3AscJLk9kF7rMM1yC2OI07aEoxxj0TarP2U_9bTg4QGDPUwTI4TmCwbj67qwcD6W43el-NmJA62bqOKswlstAobRlWXGQDEiqUQp6LJ41Uyg5hnTTpLGyHSMgkFne0OnwSq12bs0HttjRxLLK_md0vg8VDKGy_pqct4DoZli_UsXuT3hcEH9ng9L-a727OoJ3CESgJFFRNlnoiiLMvLjIs0Kb4mkP_p8BAw0J-6_PgEvufOhA.aw4A4g.4_sOdJQ-46w_d7ZbyIoOzgBSuJ4; HttpOnly; Path=/; SameSite=Lax
```

### 542-restore-full

Arguments: `POST /admin/restore`

at header set-cookie, line 1, column 467, char 466: expected "…J-6_PgEvufOhA.aw⟨3⟩", got "…J-6_PgEvufOhA.aw⟨4⟩A4w.z96Fsl1zSk8Q…"

header set-cookie:

```diff
- session=.eJyVkUFOwzAQRe-SNUGxm8RJDoBEEaxAlCJkTeNJY5HYkT1tVRB3xw0NLbBiY_k__T-eGb9HsKFWertxNUZV1NkauuhipG9_ce1dI8m-ogmQJbxhwGDFeZEAy9OCKSVYljERzqTmTDRJkfOQG9D1PqqeQ12lqXIIKlAFvl1ZcGoCaNRgtaEKXN3qLZ6j3xZCT-d65zQdAq32ZN2-UtjhD3AscJLk9kF7rMM1yC2OI07aEoxxj0TarP2U_9bTg4QGDPUwTI4TmCwbj67qwcD6W43el-NmJA62bqOKswlstAobRlWXGQDEiqUQp6LJ41Uyg5hnTTpLGyHSMgkFne0OnwSq12bs0HttjRxLLK_md0vg8VDKGy_pqct4DoZli_UsXuT3hcEH9ng9L-a727OoJ3CESgJFFRNlnoiiLMvLjIs0Kb4mkP_p8BAw0J-6_PgEvufOhA.aw3[..]; HttpOnly; Path=/; SameSite=Lax
+ session=.eJyVkUFOwzAQRe-SNUGxm8RJDoBEEaxAlCJkTeNJY5HYkT1tVRB3xw0NLbBiY_k__T-eGb9HsKFWertxNUZV1NkauuhipG9_ce1dI8m-ogmQJbxhwGDFeZEAy9OCKSVYljERzqTmTDRJkfOQG9D1PqqeQ12lqXIIKlAFvl1ZcGoCaNRgtaEKXN3qLZ6j3xZCT-d65zQdAq32ZN2-UtjhD3AscJLk9kF7rMM1yC2OI07aEoxxj0TarP2U_9bTg4QGDPUwTI4TmCwbj67qwcD6W43el-NmJA62bqOKswlstAobRlWXGQDEiqUQp6LJ41Uyg5hnTTpLGyHSMgkFne0OnwSq12bs0HttjRxLLK_md0vg8VDKGy_pqct4DoZli_UsXuT3hcEH9ng9L-a727OoJ3CESgJFFRNlnoiiLMvLjIs0Kb4mkP_p8BAw0J-6_PgEvufOhA.aw4A4w.z96Fsl1zSk8Qo1au8h9uJjCZBms; HttpOnly; Path=/; SameSite=Lax
```

### 543-restore-name-too-long

Arguments: `POST /admin/restore`

at header set-cookie, line 1, column 467, char 466: expected "…J-6_PgEvufOhA.aw⟨3⟩", got "…J-6_PgEvufOhA.aw⟨4⟩A4w.z96Fsl1zSk8Q…"

header set-cookie:

```diff
- session=.eJyVkUFOwzAQRe-SNUGxm8RJDoBEEaxAlCJkTeNJY5HYkT1tVRB3xw0NLbBiY_k__T-eGb9HsKFWertxNUZV1NkauuhipG9_ce1dI8m-ogmQJbxhwGDFeZEAy9OCKSVYljERzqTmTDRJkfOQG9D1PqqeQ12lqXIIKlAFvl1ZcGoCaNRgtaEKXN3qLZ6j3xZCT-d65zQdAq32ZN2-UtjhD3AscJLk9kF7rMM1yC2OI07aEoxxj0TarP2U_9bTg4QGDPUwTI4TmCwbj67qwcD6W43el-NmJA62bqOKswlstAobRlWXGQDEiqUQp6LJ41Uyg5hnTTpLGyHSMgkFne0OnwSq12bs0HttjRxLLK_md0vg8VDKGy_pqct4DoZli_UsXuT3hcEH9ng9L-a727OoJ3CESgJFFRNlnoiiLMvLjIs0Kb4mkP_p8BAw0J-6_PgEvufOhA.aw3[..]; HttpOnly; Path=/; SameSite=Lax
+ session=.eJyVkUFOwzAQRe-SNUGxm8RJDoBEEaxAlCJkTeNJY5HYkT1tVRB3xw0NLbBiY_k__T-eGb9HsKFWertxNUZV1NkauuhipG9_ce1dI8m-ogmQJbxhwGDFeZEAy9OCKSVYljERzqTmTDRJkfOQG9D1PqqeQ12lqXIIKlAFvl1ZcGoCaNRgtaEKXN3qLZ6j3xZCT-d65zQdAq32ZN2-UtjhD3AscJLk9kF7rMM1yC2OI07aEoxxj0TarP2U_9bTg4QGDPUwTI4TmCwbj67qwcD6W43el-NmJA62bqOKswlstAobRlWXGQDEiqUQp6LJ41Uyg5hnTTpLGyHSMgkFne0OnwSq12bs0HttjRxLLK_md0vg8VDKGy_pqct4DoZli_UsXuT3hcEH9ng9L-a727OoJ3CESgJFFRNlnoiiLMvLjIs0Kb4mkP_p8BAw0J-6_PgEvufOhA.aw4A4w.z96Fsl1zSk8Qo1au8h9uJjCZBms; HttpOnly; Path=/; SameSite=Lax
```

### 544-restore-no-auth-mode

Arguments: `POST /admin/restore`

at header set-cookie, line 1, column 467, char 466: expected "…J-6_PgEvufOhA.aw⟨3⟩", got "…J-6_PgEvufOhA.aw⟨4⟩A5A.j_BLSvwwKOwP…"

header set-cookie:

```diff
- session=.eJyVkUFOwzAQRe-SNUGxm8RJDoBEEaxAlCJkTeNJY5HYkT1tVRB3xw0NLbBiY_k__T-eGb9HsKFWertxNUZV1NkauuhipG9_ce1dI8m-ogmQJbxhwGDFeZEAy9OCKSVYljERzqTmTDRJkfOQG9D1PqqeQ12lqXIIKlAFvl1ZcGoCaNRgtaEKXN3qLZ6j3xZCT-d65zQdAq32ZN2-UtjhD3AscJLk9kF7rMM1yC2OI07aEoxxj0TarP2U_9bTg4QGDPUwTI4TmCwbj67qwcD6W43el-NmJA62bqOKswlstAobRlWXGQDEiqUQp6LJ41Uyg5hnTTpLGyHSMgkFne0OnwSq12bs0HttjRxLLK_md0vg8VDKGy_pqct4DoZli_UsXuT3hcEH9ng9L-a727OoJ3CESgJFFRNlnoiiLMvLjIs0Kb4mkP_p8BAw0J-6_PgEvufOhA.aw3[..]; HttpOnly; Path=/; SameSite=Lax
+ session=.eJyVkUFOwzAQRe-SNUGxm8RJDoBEEaxAlCJkTeNJY5HYkT1tVRB3xw0NLbBiY_k__T-eGb9HsKFWertxNUZV1NkauuhipG9_ce1dI8m-ogmQJbxhwGDFeZEAy9OCKSVYljERzqTmTDRJkfOQG9D1PqqeQ12lqXIIKlAFvl1ZcGoCaNRgtaEKXN3qLZ6j3xZCT-d65zQdAq32ZN2-UtjhD3AscJLk9kF7rMM1yC2OI07aEoxxj0TarP2U_9bTg4QGDPUwTI4TmCwbj67qwcD6W43el-NmJA62bqOKswlstAobRlWXGQDEiqUQp6LJ41Uyg5hnTTpLGyHSMgkFne0OnwSq12bs0HttjRxLLK_md0vg8VDKGy_pqct4DoZli_UsXuT3hcEH9ng9L-a727OoJ3CESgJFFRNlnoiiLMvLjIs0Kb4mkP_p8BAw0J-6_PgEvufOhA.aw4A5A.j_BLSvwwKOwPbXscq4t4XcZQd6w; HttpOnly; Path=/; SameSite=Lax
```

### 545-restore-duplicate-ids

Arguments: `POST /admin/restore`

at header set-cookie, line 1, column 467, char 466: expected "…J-6_PgEvufOhA.aw⟨3⟩", got "…J-6_PgEvufOhA.aw⟨4⟩A5A.j_BLSvwwKOwP…"

header set-cookie:

```diff
- session=.eJyVkUFOwzAQRe-SNUGxm8RJDoBEEaxAlCJkTeNJY5HYkT1tVRB3xw0NLbBiY_k__T-eGb9HsKFWertxNUZV1NkauuhipG9_ce1dI8m-ogmQJbxhwGDFeZEAy9OCKSVYljERzqTmTDRJkfOQG9D1PqqeQ12lqXIIKlAFvl1ZcGoCaNRgtaEKXN3qLZ6j3xZCT-d65zQdAq32ZN2-UtjhD3AscJLk9kF7rMM1yC2OI07aEoxxj0TarP2U_9bTg4QGDPUwTI4TmCwbj67qwcD6W43el-NmJA62bqOKswlstAobRlWXGQDEiqUQp6LJ41Uyg5hnTTpLGyHSMgkFne0OnwSq12bs0HttjRxLLK_md0vg8VDKGy_pqct4DoZli_UsXuT3hcEH9ng9L-a727OoJ3CESgJFFRNlnoiiLMvLjIs0Kb4mkP_p8BAw0J-6_PgEvufOhA.aw3[..]; HttpOnly; Path=/; SameSite=Lax
+ session=.eJyVkUFOwzAQRe-SNUGxm8RJDoBEEaxAlCJkTeNJY5HYkT1tVRB3xw0NLbBiY_k__T-eGb9HsKFWertxNUZV1NkauuhipG9_ce1dI8m-ogmQJbxhwGDFeZEAy9OCKSVYljERzqTmTDRJkfOQG9D1PqqeQ12lqXIIKlAFvl1ZcGoCaNRgtaEKXN3qLZ6j3xZCT-d65zQdAq32ZN2-UtjhD3AscJLk9kF7rMM1yC2OI07aEoxxj0TarP2U_9bTg4QGDPUwTI4TmCwbj67qwcD6W43el-NmJA62bqOKswlstAobRlWXGQDEiqUQp6LJ41Uyg5hnTTpLGyHSMgkFne0OnwSq12bs0HttjRxLLK_md0vg8VDKGy_pqct4DoZli_UsXuT3hcEH9ng9L-a727OoJ3CESgJFFRNlnoiiLMvLjIs0Kb4mkP_p8BAw0J-6_PgEvufOhA.aw4A5A.j_BLSvwwKOwPbXscq4t4XcZQd6w; HttpOnly; Path=/; SameSite=Lax
```

### 546-restore-bad-target

Arguments: `POST /admin/restore`

at header set-cookie, line 1, column 467, char 466: expected "…J-6_PgEvufOhA.aw⟨3⟩", got "…J-6_PgEvufOhA.aw⟨4⟩A5Q.PvceXZ24wbUr…"

header set-cookie:

```diff
- session=.eJyVkUFOwzAQRe-SNUGxm8RJDoBEEaxAlCJkTeNJY5HYkT1tVRB3xw0NLbBiY_k__T-eGb9HsKFWertxNUZV1NkauuhipG9_ce1dI8m-ogmQJbxhwGDFeZEAy9OCKSVYljERzqTmTDRJkfOQG9D1PqqeQ12lqXIIKlAFvl1ZcGoCaNRgtaEKXN3qLZ6j3xZCT-d65zQdAq32ZN2-UtjhD3AscJLk9kF7rMM1yC2OI07aEoxxj0TarP2U_9bTg4QGDPUwTI4TmCwbj67qwcD6W43el-NmJA62bqOKswlstAobRlWXGQDEiqUQp6LJ41Uyg5hnTTpLGyHSMgkFne0OnwSq12bs0HttjRxLLK_md0vg8VDKGy_pqct4DoZli_UsXuT3hcEH9ng9L-a727OoJ3CESgJFFRNlnoiiLMvLjIs0Kb4mkP_p8BAw0J-6_PgEvufOhA.aw3[..]; HttpOnly; Path=/; SameSite=Lax
+ session=.eJyVkUFOwzAQRe-SNUGxm8RJDoBEEaxAlCJkTeNJY5HYkT1tVRB3xw0NLbBiY_k__T-eGb9HsKFWertxNUZV1NkauuhipG9_ce1dI8m-ogmQJbxhwGDFeZEAy9OCKSVYljERzqTmTDRJkfOQG9D1PqqeQ12lqXIIKlAFvl1ZcGoCaNRgtaEKXN3qLZ6j3xZCT-d65zQdAq32ZN2-UtjhD3AscJLk9kF7rMM1yC2OI07aEoxxj0TarP2U_9bTg4QGDPUwTI4TmCwbj67qwcD6W43el-NmJA62bqOKswlstAobRlWXGQDEiqUQp6LJ41Uyg5hnTTpLGyHSMgkFne0OnwSq12bs0HttjRxLLK_md0vg8VDKGy_pqct4DoZli_UsXuT3hcEH9ng9L-a727OoJ3CESgJFFRNlnoiiLMvLjIs0Kb4mkP_p8BAw0J-6_PgEvufOhA.aw4A5Q.PvceXZ24wbUr5VfrL_9WRao3wUI; HttpOnly; Path=/; SameSite=Lax
```

### 547-restore-legacy-list

Arguments: `POST /admin/restore`

at header set-cookie, line 1, column 467, char 466: expected "…J-6_PgEvufOhA.aw⟨3⟩", got "…J-6_PgEvufOhA.aw⟨4⟩A5Q.PvceXZ24wbUr…"

header set-cookie:

```diff
- session=.eJyVkUFOwzAQRe-SNUGxm8RJDoBEEaxAlCJkTeNJY5HYkT1tVRB3xw0NLbBiY_k__T-eGb9HsKFWertxNUZV1NkauuhipG9_ce1dI8m-ogmQJbxhwGDFeZEAy9OCKSVYljERzqTmTDRJkfOQG9D1PqqeQ12lqXIIKlAFvl1ZcGoCaNRgtaEKXN3qLZ6j3xZCT-d65zQdAq32ZN2-UtjhD3AscJLk9kF7rMM1yC2OI07aEoxxj0TarP2U_9bTg4QGDPUwTI4TmCwbj67qwcD6W43el-NmJA62bqOKswlstAobRlWXGQDEiqUQp6LJ41Uyg5hnTTpLGyHSMgkFne0OnwSq12bs0HttjRxLLK_md0vg8VDKGy_pqct4DoZli_UsXuT3hcEH9ng9L-a727OoJ3CESgJFFRNlnoiiLMvLjIs0Kb4mkP_p8BAw0J-6_PgEvufOhA.aw3[..]; HttpOnly; Path=/; SameSite=Lax
+ session=.eJyVkUFOwzAQRe-SNUGxm8RJDoBEEaxAlCJkTeNJY5HYkT1tVRB3xw0NLbBiY_k__T-eGb9HsKFWertxNUZV1NkauuhipG9_ce1dI8m-ogmQJbxhwGDFeZEAy9OCKSVYljERzqTmTDRJkfOQG9D1PqqeQ12lqXIIKlAFvl1ZcGoCaNRgtaEKXN3qLZ6j3xZCT-d65zQdAq32ZN2-UtjhD3AscJLk9kF7rMM1yC2OI07aEoxxj0TarP2U_9bTg4QGDPUwTI4TmCwbj67qwcD6W43el-NmJA62bqOKswlstAobRlWXGQDEiqUQp6LJ41Uyg5hnTTpLGyHSMgkFne0OnwSq12bs0HttjRxLLK_md0vg8VDKGy_pqct4DoZli_UsXuT3hcEH9ng9L-a727OoJ3CESgJFFRNlnoiiLMvLjIs0Kb4mkP_p8BAw0J-6_PgEvufOhA.aw4A5Q.PvceXZ24wbUr5VfrL_9WRao3wUI; HttpOnly; Path=/; SameSite=Lax
```

### 548-restore-viewer

Arguments: `POST /admin/restore`

at header set-cookie, line 1, column 389, char 388: expected "…uf_X8_ALNfozv.aw⟨3⟩", got "…uf_X8_ALNfozv.aw⟨4⟩A5Q.VTAL3DI-UL78…"

header set-cookie:

```diff
- session=.eJyVj0FPxCAUhP8L560pXUqhNzXezKqbqAdjCIXHltgFFqira_zvdlebmHjyON_LzJv5QHLMvUh-jApQiwav5IAWJ3r4i1WKRmT_Am6CROFa07o2YDpCSKcZLQ03VU2ZqTsCuCLAmcaTL0DcJtQ-IS1T33kZdRtB6ukCTgdvXZ51b1P28X2WCXK2bpNmncFJl7cyfIPnn2gBwasetRWewWj1VJFVtVRsWRXSUFqQsiFFp7EuNGVlSSrSYUOn1OiH48pXC3uIp68pWe_EKWP9cI93b2EtiovNzeNypYfrcXclzy85dTasVnvl727xgZiw_2VNWcYMWsiMWtxwWjaMc37GmoYQShZoTBDFfzoeDU5uf_X8_ALNfozv.aw3[..]; HttpOnly; Path=/; SameSite=Lax
+ session=.eJyVj0FPxCAUhP8L560pXUqhNzXezKqbqAdjCIXHltgFFqira_zvdlebmHjyON_LzJv5QHLMvUh-jApQiwav5IAWJ3r4i1WKRmT_Am6CROFa07o2YDpCSKcZLQ03VU2ZqTsCuCLAmcaTL0DcJtQ-IS1T33kZdRtB6ukCTgdvXZ51b1P28X2WCXK2bpNmncFJl7cyfIPnn2gBwasetRWewWj1VJFVtVRsWRXSUFqQsiFFp7EuNGVlSSrSYUOn1OiH48pXC3uIp68pWe_EKWP9cI93b2EtiovNzeNypYfrcXclzy85dTasVnvl727xgZiw_2VNWcYMWsiMWtxwWjaMc37GmoYQShZoTBDFfzoeDU5uf_X8_ALNfozv.aw4A5Q.VTAL3DI-UL78bIIS-Wj4pbyPa9Y; HttpOnly; Path=/; SameSite=Lax
```

### 549-restore-db-error

Arguments: `POST /admin/restore`

at header set-cookie, line 1, column 467, char 466: expected "…J-6_PgEvufOhA.aw⟨3⟩", got "…J-6_PgEvufOhA.aw⟨4⟩A5g.M33fyKVKCAtS…"

header set-cookie:

```diff
- session=.eJyVkUFOwzAQRe-SNUGxm8RJDoBEEaxAlCJkTeNJY5HYkT1tVRB3xw0NLbBiY_k__T-eGb9HsKFWertxNUZV1NkauuhipG9_ce1dI8m-ogmQJbxhwGDFeZEAy9OCKSVYljERzqTmTDRJkfOQG9D1PqqeQ12lqXIIKlAFvl1ZcGoCaNRgtaEKXN3qLZ6j3xZCT-d65zQdAq32ZN2-UtjhD3AscJLk9kF7rMM1yC2OI07aEoxxj0TarP2U_9bTg4QGDPUwTI4TmCwbj67qwcD6W43el-NmJA62bqOKswlstAobRlWXGQDEiqUQp6LJ41Uyg5hnTTpLGyHSMgkFne0OnwSq12bs0HttjRxLLK_md0vg8VDKGy_pqct4DoZli_UsXuT3hcEH9ng9L-a727OoJ3CESgJFFRNlnoiiLMvLjIs0Kb4mkP_p8BAw0J-6_PgEvufOhA.aw3[..]; HttpOnly; Path=/; SameSite=Lax
+ session=.eJyVkUFOwzAQRe-SNUGxm8RJDoBEEaxAlCJkTeNJY5HYkT1tVRB3xw0NLbBiY_k__T-eGb9HsKFWertxNUZV1NkauuhipG9_ce1dI8m-ogmQJbxhwGDFeZEAy9OCKSVYljERzqTmTDRJkfOQG9D1PqqeQ12lqXIIKlAFvl1ZcGoCaNRgtaEKXN3qLZ6j3xZCT-d65zQdAq32ZN2-UtjhD3AscJLk9kF7rMM1yC2OI07aEoxxj0TarP2U_9bTg4QGDPUwTI4TmCwbj67qwcD6W43el-NmJA62bqOKswlstAobRlWXGQDEiqUQp6LJ41Uyg5hnTTpLGyHSMgkFne0OnwSq12bs0HttjRxLLK_md0vg8VDKGy_pqct4DoZli_UsXuT3hcEH9ng9L-a727OoJ3CESgJFFRNlnoiiLMvLjIs0Kb4mkP_p8BAw0J-6_PgEvufOhA.aw4A5g.M33fyKVKCAtSuYCZiWhxyD56-SY; HttpOnly; Path=/; SameSite=Lax
```

### 550-tenantmap-admin

Arguments: `GET /tenantmap`

at header set-cookie, line 1, column 467, char 466: expected "…J-6_PgEvufOhA.aw⟨3⟩", got "…J-6_PgEvufOhA.aw⟨4⟩A5g.M33fyKVKCAtS…"

header set-cookie:

```diff
- session=.eJyVkUFOwzAQRe-SNUGxm8RJDoBEEaxAlCJkTeNJY5HYkT1tVRB3xw0NLbBiY_k__T-eGb9HsKFWertxNUZV1NkauuhipG9_ce1dI8m-ogmQJbxhwGDFeZEAy9OCKSVYljERzqTmTDRJkfOQG9D1PqqeQ12lqXIIKlAFvl1ZcGoCaNRgtaEKXN3qLZ6j3xZCT-d65zQdAq32ZN2-UtjhD3AscJLk9kF7rMM1yC2OI07aEoxxj0TarP2U_9bTg4QGDPUwTI4TmCwbj67qwcD6W43el-NmJA62bqOKswlstAobRlWXGQDEiqUQp6LJ41Uyg5hnTTpLGyHSMgkFne0OnwSq12bs0HttjRxLLK_md0vg8VDKGy_pqct4DoZli_UsXuT3hcEH9ng9L-a727OoJ3CESgJFFRNlnoiiLMvLjIs0Kb4mkP_p8BAw0J-6_PgEvufOhA.aw3[..]; HttpOnly; Path=/; SameSite=Lax
+ session=.eJyVkUFOwzAQRe-SNUGxm8RJDoBEEaxAlCJkTeNJY5HYkT1tVRB3xw0NLbBiY_k__T-eGb9HsKFWertxNUZV1NkauuhipG9_ce1dI8m-ogmQJbxhwGDFeZEAy9OCKSVYljERzqTmTDRJkfOQG9D1PqqeQ12lqXIIKlAFvl1ZcGoCaNRgtaEKXN3qLZ6j3xZCT-d65zQdAq32ZN2-UtjhD3AscJLk9kF7rMM1yC2OI07aEoxxj0TarP2U_9bTg4QGDPUwTI4TmCwbj67qwcD6W43el-NmJA62bqOKswlstAobRlWXGQDEiqUQp6LJ41Uyg5hnTTpLGyHSMgkFne0OnwSq12bs0HttjRxLLK_md0vg8VDKGy_pqct4DoZli_UsXuT3hcEH9ng9L-a727OoJ3CESgJFFRNlnoiiLMvLjIs0Kb4mkP_p8BAw0J-6_PgEvufOhA.aw4A5g.M33fyKVKCAtSuYCZiWhxyD56-SY; HttpOnly; Path=/; SameSite=Lax
```

at body, line 23, column 97, char 1403: expected "…jMjE3ZjA4NjIi.aw⟨3⟩", got "…jMjE3ZjA4NjIi.aw⟨4⟩A5g.ACOu92PoqhLn…"

body:

```diff
  ⋮
      <link href="/static/css/hookwise-console.css?v=5eb33b94e179" rel="stylesheet">
      <meta name="hookwise-logo-url" content="/static/img/logo.png?v=6bac096cb166">
      <meta name="hookwise-ticket-url-template" content="http://127.0.0.1:38923/v4_6_release/services/system_io/Service/fv_sr100_request.rails?service_recid={ticket_id}">
-     <meta name="csrf-token" content="IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw3[..]">
+     <meta name="csrf-token" content="IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw4A5g.ACOu92PoqhLnpdsjKlI5QNwxkIQ">
      <meta name="hw-account" content="[..]">
      
      <meta name="hw-perms" content="audit:read dashboard:read endpoint:archive endpoint:read endpoint:test endpoint:write history:delete history:read history:retry secret:reveal secret:rotate settings:read settings:write tenantmap:read tenantmap:write user:manage user:read">
  ⋮
  </head>
  
  <body class="" hx-boost="true"
-     hx-headers='{"X-CSRFToken": "IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw3[..]"}'>
+     hx-headers='{"X-CSRFToken": "IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw4A5g.ACOu92PoqhLnpdsjKlI5QNwxkIQ"}'>
      
      
  <svg xmlns="http://www.w3.org/2000/svg" class="hw-sprite" aria-hidden="true" focusable="false">
  ⋮
                  </a>
                  
                  <form action="/logout" method="POST" hx-boost="false" style="display: contents">
-                     <input type="hidden" name="csrf_token" value="IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw3[..]">
+                     <input type="hidden" name="csrf_token" value="IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw4A5g.ACOu92PoqhLnpdsjKlI5QNwxkIQ">
                      <button type="submit" class="nav-link nav-logout">
                          
  <svg class="nav-icon" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true" focusable="false">
  ⋮
                          <form action="/tenantmap/delete/map-contoso-0001" method="POST" hx-boost="false"
                              class="d-inline hw-confirm-mapping-delete"
                              data-mapping-label="contoso.com, contoso.onmicrosoft.com">
-                             <input type="hidden" name="csrf_token" value="IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw3[..]">
+                             <input type="hidden" name="csrf_token" value="IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw4A5g.ACOu92PoqhLnpdsjKlI5QNwxkIQ">
                              <button type="button" class="btn btn-sm btn-link text-danger p-0 text-decoration-none" data-braucht="tenantmap:write"
                                  data-tooltip="Delete Mapping" aria-label="Delete mapping" onclick="confirmMappingDelete(this)">
                                  <svg class="hw-icon" width="16" height="16" aria-hidden="true" focusable="false"><use href="#i-trash-fill"></use></svg>
  ⋮
                          <form action="/tenantmap/delete/map-legacy-0001" method="POST" hx-boost="false"
                              class="d-inline hw-confirm-mapping-delete"
                              data-mapping-label="Fabrikam.Example">
-                             <input type="hidden" name="csrf_token" value="IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw3[..]">
+                             <input type="hidden" name="csrf_token" value="IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw4A5g.ACOu92PoqhLnpdsjKlI5QNwxkIQ">
                              <button type="button" class="btn btn-sm btn-link text-danger p-0 text-decoration-none" data-braucht="tenantmap:write"
                                  data-tooltip="Delete Mapping" aria-label="Delete mapping" onclick="confirmMappingDelete(this)">
                                  <svg class="hw-icon" width="16" height="16" aria-hidden="true" focusable="false"><use href="#i-trash-fill"></use></svg>
  ⋮
                          <form action="/tenantmap/delete/map-restored-0001" method="POST" hx-boost="false"
                              class="d-inline hw-confirm-mapping-delete"
                              data-mapping-label="restored.example">
-                             <input type="hidden" name="csrf_token" value="IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw3[..]">
+                             <input type="hidden" name="csrf_token" value="IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw4A5g.ACOu92PoqhLnpdsjKlI5QNwxkIQ">
                              <button type="button" class="btn btn-sm btn-link text-danger p-0 text-decoration-none" data-braucht="tenantmap:write"
                                  data-tooltip="Delete Mapping" aria-label="Delete mapping" onclick="confirmMappingDelete(this)">
                                  <svg class="hw-icon" width="16" height="16" aria-hidden="true" focusable="false"><use href="#i-trash-fill"></use></svg>
  ⋮
                  <button type="button" class="btn-close btn-close-white" data-bs-dismiss="modal" aria-label="Close add mapping dialog"></button>
              </div>
              <form action="/tenantmap/add" method="POST" hx-boost="false">
-                     <input type="hidden" name="csrf_token" value="IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw3[..]">
+                     <input type="hidden" name="csrf_token" value="IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw4A5g.ACOu92PoqhLnpdsjKlI5QNwxkIQ">
                      <div class="mb-3">
                          <label for="add_tenant_values" class="small text-secondary fw-bold text-uppercase ls-1 mb-2">Tenant Values</label>
                          <textarea id="add_tenant_values" name="tenant_values" rows="6"
  ⋮
                  <button type="button" class="btn-close btn-close-white" data-bs-dismiss="modal" aria-label="Close edit mapping dialog"></button>
              </div>
              <form id="editMappingForm" method="POST" action="/tenantmap/edit/0" hx-boost="false">
-                     <input type="hidden" name="csrf_token" value="IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw3[..]">
+                     <input type="hidden" name="csrf_token" value="IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw4A5g.ACOu92PoqhLnpdsjKlI5QNwxkIQ">
                      <div class="mb-3">
                          <label for="edit_tenant_values" class="small text-secondary fw-bold text-uppercase ls-1 mb-2">Tenant Values</label>
                          <textarea id="edit_tenant_values" name="tenant_values" rows="6"
  ⋮
```

### 551-tenantmap-viewer

Arguments: `GET /tenantmap`

at header set-cookie, line 1, column 389, char 388: expected "…uf_X8_ALNfozv.aw⟨3⟩", got "…uf_X8_ALNfozv.aw⟨4⟩A5w.lQJa-TdcGbbT…"

header set-cookie:

```diff
- session=.eJyVj0FPxCAUhP8L560pXUqhNzXezKqbqAdjCIXHltgFFqira_zvdlebmHjyON_LzJv5QHLMvUh-jApQiwav5IAWJ3r4i1WKRmT_Am6CROFa07o2YDpCSKcZLQ03VU2ZqTsCuCLAmcaTL0DcJtQ-IS1T33kZdRtB6ukCTgdvXZ51b1P28X2WCXK2bpNmncFJl7cyfIPnn2gBwasetRWewWj1VJFVtVRsWRXSUFqQsiFFp7EuNGVlSSrSYUOn1OiH48pXC3uIp68pWe_EKWP9cI93b2EtiovNzeNypYfrcXclzy85dTasVnvl727xgZiw_2VNWcYMWsiMWtxwWjaMc37GmoYQShZoTBDFfzoeDU5uf_X8_ALNfozv.aw3[..]; HttpOnly; Path=/; SameSite=Lax
+ session=.eJyVj0FPxCAUhP8L560pXUqhNzXezKqbqAdjCIXHltgFFqira_zvdlebmHjyON_LzJv5QHLMvUh-jApQiwav5IAWJ3r4i1WKRmT_Am6CROFa07o2YDpCSKcZLQ03VU2ZqTsCuCLAmcaTL0DcJtQ-IS1T33kZdRtB6ukCTgdvXZ51b1P28X2WCXK2bpNmncFJl7cyfIPnn2gBwasetRWewWj1VJFVtVRsWRXSUFqQsiFFp7EuNGVlSSrSYUOn1OiH48pXC3uIp68pWe_EKWP9cI93b2EtiovNzeNypYfrcXclzy85dTasVnvl727xgZiw_2VNWcYMWsiMWtxwWjaMc37GmoYQShZoTBDFfzoeDU5uf_X8_ALNfozv.aw4A5w.lQJa-TdcGbbTTIsElss572RLaMk; HttpOnly; Path=/; SameSite=Lax
```

at body, line 23, column 97, char 1403: expected "…lMTI0ZTk4ZDEi.aw⟨3⟩", got "…lMTI0ZTk4ZDEi.aw⟨4⟩A5w.N1ZstCGGN5iw…"

body:

```diff
  ⋮
      <link href="/static/css/hookwise-console.css?v=5eb33b94e179" rel="stylesheet">
      <meta name="hookwise-logo-url" content="/static/img/logo.png?v=6bac096cb166">
      <meta name="hookwise-ticket-url-template" content="http://127.0.0.1:38923/v4_6_release/services/system_io/Service/fv_sr100_request.rails?service_recid={ticket_id}">
-     <meta name="csrf-token" content="IjRjMTVkNjU1ZmVmYjQ0NGJkODYwZjlmMjU2OGY1YjRlMTI0ZTk4ZDEi.aw3[..]">
+     <meta name="csrf-token" content="IjRjMTVkNjU1ZmVmYjQ0NGJkODYwZjlmMjU2OGY1YjRlMTI0ZTk4ZDEi.aw4A5w.N1ZstCGGN5iwvZc3cXdG2PUQLuM">
      <meta name="hw-account" content="[..]">
      
      <meta name="hw-perms" content="dashboard:read endpoint:read history:read settings:read tenantmap:read">
  ⋮
  </head>
  
  <body class="" hx-boost="true"
-     hx-headers='{"X-CSRFToken": "IjRjMTVkNjU1ZmVmYjQ0NGJkODYwZjlmMjU2OGY1YjRlMTI0ZTk4ZDEi.aw3[..]"}'>
+     hx-headers='{"X-CSRFToken": "IjRjMTVkNjU1ZmVmYjQ0NGJkODYwZjlmMjU2OGY1YjRlMTI0ZTk4ZDEi.aw4A5w.N1ZstCGGN5iwvZc3cXdG2PUQLuM"}'>
      
      
  <svg xmlns="http://www.w3.org/2000/svg" class="hw-sprite" aria-hidden="true" focusable="false">
  ⋮
                  </a>
                  
                  <form action="/logout" method="POST" hx-boost="false" style="display: contents">
-                     <input type="hidden" name="csrf_token" value="IjRjMTVkNjU1ZmVmYjQ0NGJkODYwZjlmMjU2OGY1YjRlMTI0ZTk4ZDEi.aw3[..]">
+                     <input type="hidden" name="csrf_token" value="IjRjMTVkNjU1ZmVmYjQ0NGJkODYwZjlmMjU2OGY1YjRlMTI0ZTk4ZDEi.aw4A5w.N1ZstCGGN5iwvZc3cXdG2PUQLuM">
                      <button type="submit" class="nav-link nav-logout">
                          
  <svg class="nav-icon" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true" focusable="false">
  ⋮
                          <form action="/tenantmap/delete/map-contoso-0001" method="POST" hx-boost="false"
                              class="d-inline hw-confirm-mapping-delete"
                              data-mapping-label="contoso.com, contoso.onmicrosoft.com">
-                             <input type="hidden" name="csrf_token" value="IjRjMTVkNjU1ZmVmYjQ0NGJkODYwZjlmMjU2OGY1YjRlMTI0ZTk4ZDEi.aw3[..]">
+                             <input type="hidden" name="csrf_token" value="IjRjMTVkNjU1ZmVmYjQ0NGJkODYwZjlmMjU2OGY1YjRlMTI0ZTk4ZDEi.aw4A5w.N1ZstCGGN5iwvZc3cXdG2PUQLuM">
                              <button type="button" class="btn btn-sm btn-link text-danger p-0 text-decoration-none" data-braucht="tenantmap:write"
                                  data-tooltip="Delete Mapping" aria-label="Delete mapping" onclick="confirmMappingDelete(this)">
                                  <svg class="hw-icon" width="16" height="16" aria-hidden="true" focusable="false"><use href="#i-trash-fill"></use></svg>
  ⋮
                          <form action="/tenantmap/delete/map-legacy-0001" method="POST" hx-boost="false"
                              class="d-inline hw-confirm-mapping-delete"
                              data-mapping-label="Fabrikam.Example">
-                             <input type="hidden" name="csrf_token" value="IjRjMTVkNjU1ZmVmYjQ0NGJkODYwZjlmMjU2OGY1YjRlMTI0ZTk4ZDEi.aw3[..]">
+                             <input type="hidden" name="csrf_token" value="IjRjMTVkNjU1ZmVmYjQ0NGJkODYwZjlmMjU2OGY1YjRlMTI0ZTk4ZDEi.aw4A5w.N1ZstCGGN5iwvZc3cXdG2PUQLuM">
                              <button type="button" class="btn btn-sm btn-link text-danger p-0 text-decoration-none" data-braucht="tenantmap:write"
                                  data-tooltip="Delete Mapping" aria-label="Delete mapping" onclick="confirmMappingDelete(this)">
                                  <svg class="hw-icon" width="16" height="16" aria-hidden="true" focusable="false"><use href="#i-trash-fill"></use></svg>
  ⋮
                          <form action="/tenantmap/delete/map-restored-0001" method="POST" hx-boost="false"
                              class="d-inline hw-confirm-mapping-delete"
                              data-mapping-label="restored.example">
-                             <input type="hidden" name="csrf_token" value="IjRjMTVkNjU1ZmVmYjQ0NGJkODYwZjlmMjU2OGY1YjRlMTI0ZTk4ZDEi.aw3[..]">
+                             <input type="hidden" name="csrf_token" value="IjRjMTVkNjU1ZmVmYjQ0NGJkODYwZjlmMjU2OGY1YjRlMTI0ZTk4ZDEi.aw4A5w.N1ZstCGGN5iwvZc3cXdG2PUQLuM">
                              <button type="button" class="btn btn-sm btn-link text-danger p-0 text-decoration-none" data-braucht="tenantmap:write"
                                  data-tooltip="Delete Mapping" aria-label="Delete mapping" onclick="confirmMappingDelete(this)">
                                  <svg class="hw-icon" width="16" height="16" aria-hidden="true" focusable="false"><use href="#i-trash-fill"></use></svg>
  ⋮
                  <button type="button" class="btn-close btn-close-white" data-bs-dismiss="modal" aria-label="Close add mapping dialog"></button>
              </div>
              <form action="/tenantmap/add" method="POST" hx-boost="false">
-                     <input type="hidden" name="csrf_token" value="IjRjMTVkNjU1ZmVmYjQ0NGJkODYwZjlmMjU2OGY1YjRlMTI0ZTk4ZDEi.aw3[..]">
+                     <input type="hidden" name="csrf_token" value="IjRjMTVkNjU1ZmVmYjQ0NGJkODYwZjlmMjU2OGY1YjRlMTI0ZTk4ZDEi.aw4A5w.N1ZstCGGN5iwvZc3cXdG2PUQLuM">
                      <div class="mb-3">
                          <label for="add_tenant_values" class="small text-secondary fw-bold text-uppercase ls-1 mb-2">Tenant Values</label>
                          <textarea id="add_tenant_values" name="tenant_values" rows="6"
  ⋮
                  <button type="button" class="btn-close btn-close-white" data-bs-dismiss="modal" aria-label="Close edit mapping dialog"></button>
              </div>
              <form id="editMappingForm" method="POST" action="/tenantmap/edit/0" hx-boost="false">
-                     <input type="hidden" name="csrf_token" value="IjRjMTVkNjU1ZmVmYjQ0NGJkODYwZjlmMjU2OGY1YjRlMTI0ZTk4ZDEi.aw3[..]">
+                     <input type="hidden" name="csrf_token" value="IjRjMTVkNjU1ZmVmYjQ0NGJkODYwZjlmMjU2OGY1YjRlMTI0ZTk4ZDEi.aw4A5w.N1ZstCGGN5iwvZc3cXdG2PUQLuM">
                      <div class="mb-3">
                          <label for="edit_tenant_values" class="small text-secondary fw-bold text-uppercase ls-1 mb-2">Tenant Values</label>
                          <textarea id="edit_tenant_values" name="tenant_values" rows="6"
  ⋮
```

### 553-tenantmap-undo-banner

Arguments: `GET /tenantmap`

at header set-cookie, line 1, column 520, char 519: expected "…ZL_3_-Ah6s7VU.aw⟨3⟩", got "…ZL_3_-Ah6s7VU.aw⟨4⟩A5w.O0rV6nfgTH5f…"

header set-cookie:

```diff
- session=.eJyVktFu3CAQRf_FzyUCFhvbH1CpW6VPrZqmqtCsGa9RbLBgnDSt-u9lrXV2mzz1BXGP7h2Ygd8FLDSYFJbYYdEWY-hgLN6t9Ndb3KXYGwoP6DMUXPYCBBykrDmIStXCWi3KUui88k4K3fO6kjk3Y5xS0X7Pda2jNiLYTC2k4RAg2g2gt3NwnlqI3eAe8Rq9thAmutZP0dEpMLhEIT63Fkf8B5wLXCTF56wTdnmb5SOuLW46EKzxhETOH9OWf9HbgYQePE0wb44L2CxLwthO4OH4olbvj_NkDM6hG4pWig0szuYJo-2aEgCYFQqY0n3FDnwHTJa92qlea9XwXDCG8fRIYCfn1xum5II3a4n79_tP9yDZ3JiPydC3sZQVeFHeHXfsrvpce_wivn7Y1_un26toIoiE1gAVrdBNxXXdNM1NKbXi9VWHZvE2GPw5u4hpdav8K5RSNec3_I1x-zkDRJ9PYifIVsg45-I8G_M_vZ8CHqZL_3_-Ah6s7VU.aw3[..]; HttpOnly; Path=/; SameSite=Lax
+ session=.eJyVktFu3CAQRf_FzyUCFhvbH1CpW6VPrZqmqtCsGa9RbLBgnDSt-u9lrXV2mzz1BXGP7h2Ygd8FLDSYFJbYYdEWY-hgLN6t9Ndb3KXYGwoP6DMUXPYCBBykrDmIStXCWi3KUui88k4K3fO6kjk3Y5xS0X7Pda2jNiLYTC2k4RAg2g2gt3NwnlqI3eAe8Rq9thAmutZP0dEpMLhEIT63Fkf8B5wLXCTF56wTdnmb5SOuLW46EKzxhETOH9OWf9HbgYQePE0wb44L2CxLwthO4OH4olbvj_NkDM6hG4pWig0szuYJo-2aEgCYFQqY0n3FDnwHTJa92qlea9XwXDCG8fRIYCfn1xum5II3a4n79_tP9yDZ3JiPydC3sZQVeFHeHXfsrvpce_wivn7Y1_un26toIoiE1gAVrdBNxXXdNM1NKbXi9VWHZvE2GPw5u4hpdav8K5RSNec3_I1x-zkDRJ9PYifIVsg45-I8G_M_vZ8CHqZL_3_-Ah6s7VU.aw4A5w.O0rV6nfgTH5f-OD9Ussh7HhNOfE; HttpOnly; Path=/; SameSite=Lax
```

at body, line 23, column 97, char 1403: expected "…jMjE3ZjA4NjIi.aw⟨3⟩", got "…jMjE3ZjA4NjIi.aw⟨4⟩A5w.JJ4CRl1MmLAJ…"

body:

```diff
  ⋮
      <link href="/static/css/hookwise-console.css?v=5eb33b94e179" rel="stylesheet">
      <meta name="hookwise-logo-url" content="/static/img/logo.png?v=6bac096cb166">
      <meta name="hookwise-ticket-url-template" content="http://127.0.0.1:38923/v4_6_release/services/system_io/Service/fv_sr100_request.rails?service_recid={ticket_id}">
-     <meta name="csrf-token" content="IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw3[..]">
+     <meta name="csrf-token" content="IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw4A5w.JJ4CRl1MmLAJNrxrTluFnDF93h4">
      <meta name="hw-account" content="[..]">
      
      <meta name="hw-perms" content="audit:read dashboard:read endpoint:archive endpoint:read endpoint:test endpoint:write history:delete history:read history:retry secret:reveal secret:rotate settings:read settings:write tenantmap:read tenantmap:write user:manage user:read">
  ⋮
  </head>
  
  <body class="" hx-boost="true"
-     hx-headers='{"X-CSRFToken": "IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw3[..]"}'>
+     hx-headers='{"X-CSRFToken": "IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw4A5w.JJ4CRl1MmLAJNrxrTluFnDF93h4"}'>
      
      
  <svg xmlns="http://www.w3.org/2000/svg" class="hw-sprite" aria-hidden="true" focusable="false">
  ⋮
                  </a>
                  
                  <form action="/logout" method="POST" hx-boost="false" style="display: contents">
-                     <input type="hidden" name="csrf_token" value="IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw3[..]">
+                     <input type="hidden" name="csrf_token" value="IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw4A5w.JJ4CRl1MmLAJNrxrTluFnDF93h4">
                      <button type="submit" class="nav-link nav-logout">
                          
  <svg class="nav-icon" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true" focusable="false">
  ⋮
              <span>Undo this action?</span>
          </div>
          <form action="/tenantmap/delete/undo" method="POST" hx-boost="false">
-             <input type="hidden" name="csrf_token" value="IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw3[..]">
+             <input type="hidden" name="csrf_token" value="IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw4A5w.JJ4CRl1MmLAJNrxrTluFnDF93h4">
              <button type="submit" class="btn btn-sm btn-outline-warning fw-bold" data-braucht="tenantmap:write">
                  <svg class="hw-icon me-2" width="14" height="14" aria-hidden="true" focusable="false"><use href="#i-arrow-counterclockwise"></use></svg>Undo
              </button>
  ⋮
                          <form action="/tenantmap/delete/map-contoso-0001" method="POST" hx-boost="false"
                              class="d-inline hw-confirm-mapping-delete"
                              data-mapping-label="contoso.com, contoso.onmicrosoft.com">
-                             <input type="hidden" name="csrf_token" value="IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw3[..]">
+                             <input type="hidden" name="csrf_token" value="IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw4A5w.JJ4CRl1MmLAJNrxrTluFnDF93h4">
                              <button type="button" class="btn btn-sm btn-link text-danger p-0 text-decoration-none" data-braucht="tenantmap:write"
                                  data-tooltip="Delete Mapping" aria-label="Delete mapping" onclick="confirmMappingDelete(this)">
                                  <svg class="hw-icon" width="16" height="16" aria-hidden="true" focusable="false"><use href="#i-trash-fill"></use></svg>
  ⋮
                          <form action="/tenantmap/delete/map-legacy-0001" method="POST" hx-boost="false"
                              class="d-inline hw-confirm-mapping-delete"
                              data-mapping-label="Fabrikam.Example">
-                             <input type="hidden" name="csrf_token" value="IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw3[..]">
+                             <input type="hidden" name="csrf_token" value="IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw4A5w.JJ4CRl1MmLAJNrxrTluFnDF93h4">
                              <button type="button" class="btn btn-sm btn-link text-danger p-0 text-decoration-none" data-braucht="tenantmap:write"
                                  data-tooltip="Delete Mapping" aria-label="Delete mapping" onclick="confirmMappingDelete(this)">
                                  <svg class="hw-icon" width="16" height="16" aria-hidden="true" focusable="false"><use href="#i-trash-fill"></use></svg>
  ⋮
                          <form action="/tenantmap/delete/map-restored-0001" method="POST" hx-boost="false"
                              class="d-inline hw-confirm-mapping-delete"
                              data-mapping-label="restored.example">
-                             <input type="hidden" name="csrf_token" value="IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw3[..]">
+                             <input type="hidden" name="csrf_token" value="IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw4A5w.JJ4CRl1MmLAJNrxrTluFnDF93h4">
                              <button type="button" class="btn btn-sm btn-link text-danger p-0 text-decoration-none" data-braucht="tenantmap:write"
                                  data-tooltip="Delete Mapping" aria-label="Delete mapping" onclick="confirmMappingDelete(this)">
                                  <svg class="hw-icon" width="16" height="16" aria-hidden="true" focusable="false"><use href="#i-trash-fill"></use></svg>
  ⋮
                  <button type="button" class="btn-close btn-close-white" data-bs-dismiss="modal" aria-label="Close add mapping dialog"></button>
              </div>
              <form action="/tenantmap/add" method="POST" hx-boost="false">
-                     <input type="hidden" name="csrf_token" value="IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw3[..]">
+                     <input type="hidden" name="csrf_token" value="IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw4A5w.JJ4CRl1MmLAJNrxrTluFnDF93h4">
                      <div class="mb-3">
                          <label for="add_tenant_values" class="small text-secondary fw-bold text-uppercase ls-1 mb-2">Tenant Values</label>
                          <textarea id="add_tenant_values" name="tenant_values" rows="6"
  ⋮
                  <button type="button" class="btn-close btn-close-white" data-bs-dismiss="modal" aria-label="Close edit mapping dialog"></button>
              </div>
              <form id="editMappingForm" method="POST" action="/tenantmap/edit/0" hx-boost="false">
-                     <input type="hidden" name="csrf_token" value="IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw3[..]">
+                     <input type="hidden" name="csrf_token" value="IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw4A5w.JJ4CRl1MmLAJNrxrTluFnDF93h4">
                      <div class="mb-3">
                          <label for="edit_tenant_values" class="small text-secondary fw-bold text-uppercase ls-1 mb-2">Tenant Values</label>
                          <textarea id="edit_tenant_values" name="tenant_values" rows="6"
  ⋮
```

### 554-add-viewer-denied

Arguments: `POST /tenantmap/add`

at header set-cookie, line 1, column 389, char 388: expected "…uf_X8_ALNfozv.aw⟨3⟩", got "…uf_X8_ALNfozv.aw⟨4⟩A6A.s-SLsXxw7Pwf…"

header set-cookie:

```diff
- session=.eJyVj0FPxCAUhP8L560pXUqhNzXezKqbqAdjCIXHltgFFqira_zvdlebmHjyON_LzJv5QHLMvUh-jApQiwav5IAWJ3r4i1WKRmT_Am6CROFa07o2YDpCSKcZLQ03VU2ZqTsCuCLAmcaTL0DcJtQ-IS1T33kZdRtB6ukCTgdvXZ51b1P28X2WCXK2bpNmncFJl7cyfIPnn2gBwasetRWewWj1VJFVtVRsWRXSUFqQsiFFp7EuNGVlSSrSYUOn1OiH48pXC3uIp68pWe_EKWP9cI93b2EtiovNzeNypYfrcXclzy85dTasVnvl727xgZiw_2VNWcYMWsiMWtxwWjaMc37GmoYQShZoTBDFfzoeDU5uf_X8_ALNfozv.aw3[..]; HttpOnly; Path=/; SameSite=Lax
+ session=.eJyVj0FPxCAUhP8L560pXUqhNzXezKqbqAdjCIXHltgFFqira_zvdlebmHjyON_LzJv5QHLMvUh-jApQiwav5IAWJ3r4i1WKRmT_Am6CROFa07o2YDpCSKcZLQ03VU2ZqTsCuCLAmcaTL0DcJtQ-IS1T33kZdRtB6ukCTgdvXZ51b1P28X2WCXK2bpNmncFJl7cyfIPnn2gBwasetRWewWj1VJFVtVRsWRXSUFqQsiFFp7EuNGVlSSrSYUOn1OiH48pXC3uIp68pWe_EKWP9cI93b2EtiovNzeNypYfrcXclzy85dTasVnvl727xgZiw_2VNWcYMWsiMWtxwWjaMc37GmoYQShZoTBDFfzoeDU5uf_X8_ALNfozv.aw4A6A.s-SLsXxw7PwfR2x1v7v4MEfhExg; HttpOnly; Path=/; SameSite=Lax
```

### 555-add-empty

Arguments: `POST /tenantmap/add`

at header set-cookie, line 1, column 539, char 538: expected "…JcqX34D3tjnaA.aw⟨3⟩", got "…JcqX34D3tjnaA.aw⟨4⟩A6A.NQxsH0U890t3…"

header set-cookie:

```diff
- session=.eJyVksFu2zAMhl_F0LkuLMW2bN96GbAM22nDug6BwFh0LMyWPIlO0RV99ylOvWTbqRdJ_wf-FEnpmalugNBjYM33Z5ZQ3NiIIcAB2Q27o2RACJQ4iwmhBUvJEYYZExMSjz9n41Hfst3L7obBTL0KbvYtsoYNroWBnemv_3EbfKfI_UAbIc9Ex4HDXogqA17mFdda8qLgMq5ZK7jssqoU0TehH0-lxrzaUOMRdKQ6drB34PUK0OrJGUsN-LY3R7xG_4YQBrrWj97QydCbQM4_NRoH_Au8JrhI8k9RB2zjMcojLi2u2hEs9oBExh7C6v-j1wvP8x1hWiMuYA2ZA_pmBHt-nUUtsbvXySicXNuzRvAVzEbHCaNu6wIAUs1zSHPZlek-20Aqii7f5J2UeZ3FhN4Np0cCPRq7VBiCcVYtKR7ebT89gEinWn0Iir4NhSjB8uL-sEnvy8-VxS_86_tttX38eGUNBJ5QK4gfi8u6zGRV1_VtIWSeVecO1FsqPBksjJcqX34D3tjnaA.aw3[..]; HttpOnly; Path=/; SameSite=Lax
+ session=.eJyVksFu2zAMhl_F0LkuLMW2bN96GbAM22nDug6BwFh0LMyWPIlO0RV99ylOvWTbqRdJ_wf-FEnpmalugNBjYM33Z5ZQ3NiIIcAB2Q27o2RACJQ4iwmhBUvJEYYZExMSjz9n41Hfst3L7obBTL0KbvYtsoYNroWBnemv_3EbfKfI_UAbIc9Ex4HDXogqA17mFdda8qLgMq5ZK7jssqoU0TehH0-lxrzaUOMRdKQ6drB34PUK0OrJGUsN-LY3R7xG_4YQBrrWj97QydCbQM4_NRoH_Au8JrhI8k9RB2zjMcojLi2u2hEs9oBExh7C6v-j1wvP8x1hWiMuYA2ZA_pmBHt-nUUtsbvXySicXNuzRvAVzEbHCaNu6wIAUs1zSHPZlek-20Aqii7f5J2UeZ3FhN4Np0cCPRq7VBiCcVYtKR7ebT89gEinWn0Iir4NhSjB8uL-sEnvy8-VxS_86_tttX38eGUNBJ5QK4gfi8u6zGRV1_VtIWSeVecO1FsqPBksjJcqX34D3tjnaA.aw4A6A.NQxsH0U890t3wEPj1ntaW5tv3BI; HttpOnly; Path=/; SameSite=Lax
```

### 556-add-no-company

Arguments: `POST /tenantmap/add`

at header set-cookie, line 1, column 532, char 531: expected "…ynlO-_AW-54m8.aw⟨3⟩", got "…ynlO-_AW-54m8.aw⟨4⟩A6Q.CskGbWDZJQiD…"

header set-cookie:

```diff
- session=.eJyVkstu2zAQRX9F4DoKRFrvbYIAcdGsWiRNYRBjcWQRkUiFHCVwg_x7aTmq3XaVDcl7MHd4-Xhjsu3Bd-hZ_fONRRQmNqD3sEN2wa7uoys7jGD20e11pH3k8HnSDtUl27xvLhhM1ElvJ9cgq1lvG-jZkf76HzfetZLsE5oAeSJaDhy2QpQJ8DwtuVIFzzJehDFpBC_apMxF8I3ohkO80Fdpqh2CClSF1FsLTi0AjRqtNlSDazr9gufo3xJCT-f61Wk6GDrtybp9rbDHv8BHg5Mktw_aYxOWQb7gfMRFW4LZ7pFIm51f_H_0siGhAUMDjEvFCSwlk0dXD2COLzKruXbzcTMSR9t0rBZ8AZNW4YZRNVUGALHiKcRp0ebxNllBLLI2XaVtUaRVEho62x8eCdSgzZzQe22NnFs83qzvHkHEYyW_eEk_-kzkYHj2sFvFD_m30uB3fn-7LtevX8-snsARKgnhM_GiypOirKrqMhNFmpTHE8jPJDwYDAynlO-_AW-54m8.aw3[..]; HttpOnly; Path=/; SameSite=Lax
+ session=.eJyVkstu2zAQRX9F4DoKRFrvbYIAcdGsWiRNYRBjcWQRkUiFHCVwg_x7aTmq3XaVDcl7MHd4-Xhjsu3Bd-hZ_fONRRQmNqD3sEN2wa7uoys7jGD20e11pH3k8HnSDtUl27xvLhhM1ElvJ9cgq1lvG-jZkf76HzfetZLsE5oAeSJaDhy2QpQJ8DwtuVIFzzJehDFpBC_apMxF8I3ohkO80Fdpqh2CClSF1FsLTi0AjRqtNlSDazr9gufo3xJCT-f61Wk6GDrtybp9rbDHv8BHg5Mktw_aYxOWQb7gfMRFW4LZ7pFIm51f_H_0siGhAUMDjEvFCSwlk0dXD2COLzKruXbzcTMSR9t0rBZ8AZNW4YZRNVUGALHiKcRp0ebxNllBLLI2XaVtUaRVEho62x8eCdSgzZzQe22NnFs83qzvHkHEYyW_eEk_-kzkYHj2sFvFD_m30uB3fn-7LtevX8-snsARKgnhM_GiypOirKrqMhNFmpTHE8jPJDwYDAynlO-_AW-54m8.aw4A6Q.CskGbWDZJQiDvhFkuCd3pyZllw0; HttpOnly; Path=/; SameSite=Lax
```

### 557-add-company-too-long

Arguments: `POST /tenantmap/add`

at header set-cookie, line 1, column 549, char 548: expected "…gOFX59hegvOqE.aw⟨3⟩", got "…gOFX59hegvOqE.aw⟨4⟩A6Q.A1gwgmC3c6z7…"

header set-cookie:

```diff
- session=.eJyVkk1P3DAQhv9K5DNBsTffVxASW8GpFZRqFc3ak43VxI7sCWiL-O_1Zgm70FMvtt9H845nxn5lTduD79Cz-tcriyhsbEDvYYfsgl09RFd2GMHso9vraJg8RdIaAm0ioGiwQWdJJDtwIAmdv2Sbt80Fg4m6xtvJSWQ1662Enh3pn3-x9K5tyP5GEyBPRMuBw1aIMgGepyVXquBZxouwJlLwok3KXATfiG44VB3yKk21Q1CBqtDM1oJTC0CjRqsN1eBkp5_xHH0NIfR0rl-cpoOh056s29cKe_wE3hOcJLl90B5lOAb5jHOLi7YEs90jkTY7v_g_9HIhoQFDA4xLxAksIZNHVw9gjg81qzl28z6ZBkcrO1YLvoBJqzBhVLLKACBWPIU4Ldo83iYriEXWpqu0LYq0SkJCZ_vDI4EatJkr9F5b08wpnm7W908g4rFqvvmGfvaZyMHw7HG3ih_z76XBH_zhdl2uX-7OrJ7AEaoGwh_jRZUnRVlV1WUmijQpjx00_1PhwWBgOFX59hegvOqE.aw3[..]; HttpOnly; Path=/; SameSite=Lax
+ session=.eJyVkk1P3DAQhv9K5DNBsTffVxASW8GpFZRqFc3ak43VxI7sCWiL-O_1Zgm70FMvtt9H845nxn5lTduD79Cz-tcriyhsbEDvYYfsgl09RFd2GMHso9vraJg8RdIaAm0ioGiwQWdJJDtwIAmdv2Sbt80Fg4m6xtvJSWQ1662Enh3pn3-x9K5tyP5GEyBPRMuBw1aIMgGepyVXquBZxouwJlLwok3KXATfiG44VB3yKk21Q1CBqtDM1oJTC0CjRqsN1eBkp5_xHH0NIfR0rl-cpoOh056s29cKe_wE3hOcJLl90B5lOAb5jHOLi7YEs90jkTY7v_g_9HIhoQFDA4xLxAksIZNHVw9gjg81qzl28z6ZBkcrO1YLvoBJqzBhVLLKACBWPIU4Ldo83iYriEXWpqu0LYq0SkJCZ_vDI4EatJkr9F5b08wpnm7W908g4rFqvvmGfvaZyMHw7HG3ih_z76XBH_zhdl2uX-7OrJ7AEaoGwh_jRZUnRVlV1WUmijQpjx00_1PhwWBgOFX59hegvOqE.aw4A6Q.A1gwgmC3c6z76RmaAIZHJHIQF2c; HttpOnly; Path=/; SameSite=Lax
```

### 558-add-description-too-long

Arguments: `POST /tenantmap/add`

at header set-cookie, line 1, column 545, char 544: expected "…YLlW-_AbkEesB.aw⟨3⟩", got "…YLlW-_AbkEesB.aw⟨4⟩A6Q.GpJlLVvvrkJJ…"

header set-cookie:

```diff
- session=.eJyVkk1v2zAMhv-KoXNdWIq_z8OAZdhOG9Z1CAxGomNhtmSITIuu6H-f4tRNtp12kfQ-4EuRlJ5F149AA5JofzyLhOMmJiSCA4ob8Q5JBzuz9S6ZjsSJ9o7BugQ4mXzUqigSPUAAzRjoVuxedjcCjjx05I9Bo2jF6DWM4kx__Ys1hb5j_xNdhDJTvQQJe6XqDGSZ19KYShaFrOKaaSWrPqtLFX0zhulUdMxrLLcBwURqYi97D8GsAJ2ZvXXcQtCDfcBr9HcII_G1fgyWT4bBEvvw1Boc8Q_wmuAiOTxFTajjMcoHXFpctWdY7ITM1h1o9b_p9UJGB44nmNeIC1hDjoShncCd32lRS-zudTIdzl4PolVyBUdr4oTR6KYAgNTIHNK86st0n20gVUWfb_K-qvImiwmDH0-PBGaybqmQKP6Bbklx_377-R5UOjfdR-r4-1ioEpws7g6b9K78Ujv8Kr992Nbbx09XVmIIjKaD-MVk1ZRZVTdNc1uoKs_qcwfd_1R4MjiYLlW-_AbkEesB.aw3[..]; HttpOnly; Path=/; SameSite=Lax
+ session=.eJyVkk1v2zAMhv-KoXNdWIq_z8OAZdhOG9Z1CAxGomNhtmSITIuu6H-f4tRNtp12kfQ-4EuRlJ5F149AA5JofzyLhOMmJiSCA4ob8Q5JBzuz9S6ZjsSJ9o7BugQ4mXzUqigSPUAAzRjoVuxedjcCjjx05I9Bo2jF6DWM4kx__Ys1hb5j_xNdhDJTvQQJe6XqDGSZ19KYShaFrOKaaSWrPqtLFX0zhulUdMxrLLcBwURqYi97D8GsAJ2ZvXXcQtCDfcBr9HcII_G1fgyWT4bBEvvw1Boc8Q_wmuAiOTxFTajjMcoHXFpctWdY7ITM1h1o9b_p9UJGB44nmNeIC1hDjoShncCd32lRS-zudTIdzl4PolVyBUdr4oTR6KYAgNTIHNK86st0n20gVUWfb_K-qvImiwmDH0-PBGaybqmQKP6Bbklx_377-R5UOjfdR-r4-1ioEpws7g6b9K78Ujv8Kr992Nbbx09XVmIIjKaD-MVk1ZRZVTdNc1uoKs_qcwfd_1R4MjiYLlW-_AbkEesB.aw4A6Q.GpJlLVvvrkJJ2R1R9saOK81O724; HttpOnly; Path=/; SameSite=Lax
```

### 559-add-alias-too-long

Arguments: `POST /tenantmap/add`

at header set-cookie, line 1, column 548, char 547: expected "…G8VPn6Gw1M7NU.aw⟨3⟩", got "…G8VPn6Gw1M7NU.aw⟨4⟩A6g.nytuw_0Lv5o-…"

header set-cookie:

```diff
- session=.eJyVkk1v2zAMhv-KoXNdWIq_7xuwFNtpw7oOgcBIdCzUlgyJTtEV_e9TnLrJttMukt4HfCmS0guT3QChx8Dany8sobixEUOAA7Ib9gFUnxBasJQcYZgxGedAiXKWwNgEKBld1KIoEtWDB0Xowy3bve5uGMzUy-Bmr5C1bHAKBnamv_7FKvhOkntEGyHPRMeBw16IOgNe5jXXuuJFwau4ZkrwqsvqUkTfhH48lR7zakOtR9CR6tjR3oHXK0CrJ2csteBVb454jf4OIQx0rZ-8oZOhN4Gcf241DvgHeEtwkeSfow6o4jHKIy4trtoRLPaARMYewup_1-uF57mPMK0RF7CGzAF9O4I9v9ailtjd22QkTk71rBV8BbPRccKoVVMAQKp5DmledWW6zzaQiqLLN3lXVXmTxYTeDadHAj0au1QYgnFWLikePm6_PIBIp0beBUk_hkKUYHlxf9ik9-XX2uI3_v3Ttt4-fb6yBgJPqCXEj8arpsyqumma20JUeVafO5D_U-HJYGG8VPn6Gw1M7NU.aw3[..]; HttpOnly; Path=/; SameSite=Lax
+ session=.eJyVkk1v2zAMhv-KoXNdWIq_7xuwFNtpw7oOgcBIdCzUlgyJTtEV_e9TnLrJttMukt4HfCmS0guT3QChx8Dany8sobixEUOAA7Ib9gFUnxBasJQcYZgxGedAiXKWwNgEKBld1KIoEtWDB0Xowy3bve5uGMzUy-Bmr5C1bHAKBnamv_7FKvhOkntEGyHPRMeBw16IOgNe5jXXuuJFwau4ZkrwqsvqUkTfhH48lR7zakOtR9CR6tjR3oHXK0CrJ2csteBVb454jf4OIQx0rZ-8oZOhN4Gcf241DvgHeEtwkeSfow6o4jHKIy4trtoRLPaARMYewup_1-uF57mPMK0RF7CGzAF9O4I9v9ailtjd22QkTk71rBV8BbPRccKoVVMAQKp5DmledWW6zzaQiqLLN3lXVXmTxYTeDadHAj0au1QYgnFWLikePm6_PIBIp0beBUk_hkKUYHlxf9ik9-XX2uI3_v3Ttt4-fb6yBgJPqCXEj8arpsyqumma20JUeVafO5D_U-HJYGG8VPn6Gw1M7NU.aw4A6g.nytuw_0Lv5o-cfnL7h2lUhtKClY; HttpOnly; Path=/; SameSite=Lax
```

### 560-add-too-many

Arguments: `POST /tenantmap/add`

at header set-cookie, line 1, column 545, char 544: expected "…YL1O-_gZjw-oW.aw⟨3⟩", got "…YL1O-_gZjw-oW.aw⟨4⟩A6g.9hyvGgjyULb0…"

header set-cookie:

```diff
- session=.eJyVks1u2zAQhF9F4DkKRFr_t14K1EF7atE0hUGsyZVFRCIFcuUgDfLupeUodttTL5Lmw85yd6gXJrsBQo-BtT9fWELxxUYMAQ7IbtiHZIRpMvaQKLCJcpbA2AQoGV2gpMgSQguWkiMMM4Zbtnvd3TCYqZfBzV4ha9ngFAzsTH_9i1XwnST3iDZCnomOA4e9EHUGvMxrrnXFi4JX8Zkpwasuq0sRfRP68TRz7KsNtR5BR6rjKnsHXq8ArZ6csdSCV7054jX6u4Qw0LV-8oZOht4Ecv651TjgH-CtwUWSf446oIqfUR5xWXHVjmCxBySKkYbV_67XA8-hxuTXigtYS-aAvh3Bnq9pUUvt7i0ZiZNTPWsFX8FsdEwYtWoKAEg1zyHNq65M99kGUlF0-SbvqipvstjQu-F0SaBHY5cJQzDOyqXFw8ftlwcQ6dTIuyDpx1CIEiwv7g-b9L78Wlv8xr9_2tbbp89X1kDgCbWE-Ifxqimzqm6a5rYQVZ7V5w3k_0x4MlgYL1O-_gZjw-oW.aw3[..]; HttpOnly; Path=/; SameSite=Lax
+ session=.eJyVks1u2zAQhF9F4DkKRFr_t14K1EF7atE0hUGsyZVFRCIFcuUgDfLupeUodttTL5Lmw85yd6gXJrsBQo-BtT9fWELxxUYMAQ7IbtiHZIRpMvaQKLCJcpbA2AQoGV2gpMgSQguWkiMMM4Zbtnvd3TCYqZfBzV4ha9ngFAzsTH_9i1XwnST3iDZCnomOA4e9EHUGvMxrrnXFi4JX8Zkpwasuq0sRfRP68TRz7KsNtR5BR6rjKnsHXq8ArZ6csdSCV7054jX6u4Qw0LV-8oZOht4Ecv651TjgH-CtwUWSf446oIqfUR5xWXHVjmCxBySKkYbV_67XA8-hxuTXigtYS-aAvh3Bnq9pUUvt7i0ZiZNTPWsFX8FsdEwYtWoKAEg1zyHNq65M99kGUlF0-SbvqipvstjQu-F0SaBHY5cJQzDOyqXFw8ftlwcQ6dTIuyDpx1CIEiwv7g-b9L78Wlv8xr9_2tbbp89X1kDgCbWE-Ifxqimzqm6a5rYQVZ7V5w3k_0x4MlgYL1O-_gZjw-oW.aw4A6g.9hyvGgjyULb0M3O5LEMgbxNBmKk; HttpOnly; Path=/; SameSite=Lax
```

### 561-add-conflict

Arguments: `POST /tenantmap/add`

at header set-cookie, line 1, column 540, char 539: expected "…zXlG-_AYw76MA.aw⟨3⟩", got "…zXlG-_AYw76MA.aw⟨4⟩A6w.lmaCIfU0fzEx…"

header set-cookie:

```diff
- session=.eJyVkk1u2zAQha8icB0ZIq3_AxSIi3aVomkKgxiTI0uIRArkyIEb5O6l5Ch221U3kt6HecM3Q70y2fTgW_Ss_vnKIgovNqD3cER2xx7QgKHoBP2EEfQOQZ-jAcYRdR0pa8h6u1F22LD92_6OwUSt9HZyClnNequgZxf661-svGsk2Wc0AfJENBw4HIQoE-B5WnKtC55lvAjPRAleNEmZi-Ab0Q1z2tBXd1TPmQLVYYiDBadXgEaPtjNUg1Ntd8Jb9HcJoadb_eI6mg1t58m6c62xxz_Ae4OrJHcO2qMKn0GecBlx1ZZgsXsk6szRr_4PvR5Iy77DgteKK1hLJo-uHsBcLmhRS-3-fTMSR6taVgu-gqnTYcOoVZUBQKx5CnFaNHl8SLYQi6xJt2lTFGmVhIbO9vMlgR46syT0vrNGLi2ePu2-PoGIx0p-9pJ-9JnIwfDs8biNH_OH0uA3_v1-V-5evtxYPYEj1BLCv8WLKk-KsqqqTSaKNCkvE8j_STgbDAzXlG-_AYw76MA.aw3[..]; HttpOnly; Path=/; SameSite=Lax
+ session=.eJyVkk1u2zAQha8icB0ZIq3_AxSIi3aVomkKgxiTI0uIRArkyIEb5O6l5Ch221U3kt6HecM3Q70y2fTgW_Ss_vnKIgovNqD3cER2xx7QgKHoBP2EEfQOQZ-jAcYRdR0pa8h6u1F22LD92_6OwUSt9HZyClnNequgZxf661-svGsk2Wc0AfJENBw4HIQoE-B5WnKtC55lvAjPRAleNEmZi-Ab0Q1z2tBXd1TPmQLVYYiDBadXgEaPtjNUg1Ntd8Jb9HcJoadb_eI6mg1t58m6c62xxz_Ae4OrJHcO2qMKn0GecBlx1ZZgsXsk6szRr_4PvR5Iy77DgteKK1hLJo-uHsBcLmhRS-3-fTMSR6taVgu-gqnTYcOoVZUBQKx5CnFaNHl8SLYQi6xJt2lTFGmVhIbO9vMlgR46syT0vrNGLi2ePu2-PoGIx0p-9pJ-9JnIwfDs8biNH_OH0uA3_v1-V-5evtxYPYEj1BLCv8WLKk-KsqqqTSaKNCkvE8j_STgbDAzXlG-_AYw76MA.aw4A6w.lmaCIfU0fzExGHSE2WIVDblrCbg; HttpOnly; Path=/; SameSite=Lax
```

### 562-add-conflict-legacy

Arguments: `POST /tenantmap/add`

at header set-cookie, line 1, column 547, char 546: expected "…J9Tvv4DJBbqZQ.aw⟨3⟩", got "…J9Tvv4DJBbqZQ.aw⟨4⟩A6w.2s7nBTzMImh9…"

header set-cookie:

```diff
- session=.eJyVkkFvozAQhf8K8rlE2AEM3Ftps9qeWm23q8ia4CFYBRvZJt1s1f--hpQmbU97Ad6neeM3Y16IaDpwLTpS_X4hkQ8v0qNzsEdyRe5Qg_bRAboRI-gsgjxGPQwDyiq6gZ1VT9Cvrv9AP3S4ItvX7RWB0bfCmdHWSCrSmRo6cqJ_v-La2UZ484Q6QJqwhgKFHWNFAjRPCyolp1lGeXgmNaO8SYqcBd-Atp8ih75S-WoKFqgMk-wMWLkA1HIwSvsKbN2qA16izyUenb_Uz1b5ydAq5409VhI7_ADeGpylt8egHdbhM8gDziMu2niY7Q69V3rvFv-7Xg7089LDlpeKM1hKRoe26kGfbmlWc-32bTMCB1O3pGJ0AaOSYcMo6zIDgFjSFOKUN3m8S9YQs6xJ12nDeVomoaE13XRJIHul54TOKaPF3OLxZnP7CCweSvHdCf-ry1gOmmYP-3X8kN8VGu_pz2-bYvP848LqPFiPUkD4wSgv84QXZVmuMsbTpDhNIP4n4WTQ0J9Tvv4DJBbqZQ.aw3[..]; HttpOnly; Path=/; SameSite=Lax
+ session=.eJyVkkFvozAQhf8K8rlE2AEM3Ftps9qeWm23q8ia4CFYBRvZJt1s1f--hpQmbU97Ad6neeM3Y16IaDpwLTpS_X4hkQ8v0qNzsEdyRe5Qg_bRAboRI-gsgjxGPQwDyiq6gZ1VT9Cvrv9AP3S4ItvX7RWB0bfCmdHWSCrSmRo6cqJ_v-La2UZ484Q6QJqwhgKFHWNFAjRPCyolp1lGeXgmNaO8SYqcBd-Atp8ih75S-WoKFqgMk-wMWLkA1HIwSvsKbN2qA16izyUenb_Uz1b5ydAq5409VhI7_ADeGpylt8egHdbhM8gDziMu2niY7Q69V3rvFv-7Xg7089LDlpeKM1hKRoe26kGfbmlWc-32bTMCB1O3pGJ0AaOSYcMo6zIDgFjSFOKUN3m8S9YQs6xJ12nDeVomoaE13XRJIHul54TOKaPF3OLxZnP7CCweSvHdCf-ry1gOmmYP-3X8kN8VGu_pz2-bYvP848LqPFiPUkD4wSgv84QXZVmuMsbTpDhNIP4n4WTQ0J9Tvv4DJBbqZQ.aw4A6w.2s7nBTzMImh90QnBM1G1bvt_e0s; HttpOnly; Path=/; SameSite=Lax
```

### 563-add-normalised

Arguments: `POST /tenantmap/add`

at header set-cookie, line 1, column 551, char 550: expected "…HCp8u03wUjrsg.aw⟨3⟩", got "…HCp8u03wUjrsg.aw⟨4⟩A7A.m3aIeHwvK_RD…"

header set-cookie:

```diff
- session=.eJyVkt1u2zAMhV_F0NUG1IWl-P8BBjRFe7VhXYfAYCQ6FmpLhkQnyIq--xSnbrLtajeSzgceiqT0ypq2B9-hZ_XPVxZR2NiA3sMO2Q17gHHUZhcdNHVRGhEaMBTtoZ_wk_8cgVKoIj9JGRzt1PfHW7Z529wwmKhrvJ2cRFaz3kro2Zn--hdL79qG7AuaAHkiWg4ctkKUCfA8LblSBc8yXoQ1kYIXbVLmIvhGdMOp7JBXaaodggpUhW62FpxaABo1Wm2oBic7vcdr9HcIoadrfXCaToZOe7LuWCvs8Q_wnuAiyR2D9ijDMcg9zi0u2hLMdo9EYa5-8X_o5cLzpAcYl4gLWEImj64ewJxfalZz7OZ9Mg2OVnasFnwBk1ZhwqhklQFArHgKcVq0ebxNVhCLrE1XaVsUaZWEhM72p0cCNWgzV-i9tqaZUzx_WT8-g4jHqrn3Df3oM5GD4dnTbhU_5V9Lg9_497t1uT48XFk9gSNUDYRPxosqT4qyqqrbTBRpUp47aP6nwpPBwHCp8u03wUjrsg.aw3[..]; HttpOnly; Path=/; SameSite=Lax
+ session=.eJyVkt1u2zAMhV_F0NUG1IWl-P8BBjRFe7VhXYfAYCQ6FmpLhkQnyIq--xSnbrLtajeSzgceiqT0ypq2B9-hZ_XPVxZR2NiA3sMO2Q17gHHUZhcdNHVRGhEaMBTtoZ_wk_8cgVKoIj9JGRzt1PfHW7Z529wwmKhrvJ2cRFaz3kro2Zn--hdL79qG7AuaAHkiWg4ctkKUCfA8LblSBc8yXoQ1kYIXbVLmIvhGdMOp7JBXaaodggpUhW62FpxaABo1Wm2oBic7vcdr9HcIoadrfXCaToZOe7LuWCvs8Q_wnuAiyR2D9ijDMcg9zi0u2hLMdo9EYa5-8X_o5cLzpAcYl4gLWEImj64ewJxfalZz7OZ9Mg2OVnasFnwBk1ZhwqhklQFArHgKcVq0ebxNVhCLrE1XaVsUaZWEhM72p0cCNWgzV-i9tqaZUzx_WT8-g4jHqrn3Df3oM5GD4dnTbhU_5V9Lg9_497t1uT48XFk9gSNUDYRPxosqT4qyqqrbTBRpUp47aP6nwpPBwHCp8u03wUjrsg.aw4A7A.m3aIeHwvK_RDC-71pvFQe-iHs4k; HttpOnly; Path=/; SameSite=Lax
```

### 564-add-single-field

Arguments: `POST /tenantmap/add`

at header set-cookie, line 1, column 551, char 550: expected "…LhU-fYbuWLrrw.aw⟨3⟩", got "…LhU-fYbuWLrrw.aw⟨4⟩A7A.8mj2E5yQwegC…"

header set-cookie:

```diff
- session=.eJyVkt1u2zAMhV_F0NUG1IWl-P8BBjRFe7VhXYfAYCQ6FmpLhkQnyIq--xSnbrLtajeSzgceiqT0ypq2B9-hZ_XPVxZR2NiA3sMO2Q17gHHUZhcdNHURjwgNGIr20E_4yX-OQClUkZ-kDI526vvjLdu8bW4YTNQ13k5OIqtZbyX07Ex__Yuld21D9gVNgDwRLQcOWyHKBHiellypgmcZL8KaSMGLNilzEXwjuuFUdsirNNUOQQWqQjdbC04tAI0arTZUg5Od3uM1-juE0NO1PjhNJ0OnPVl3rBX2-Ad4T3CR5I5Be5ThGOQe5xYXbQlmu0eiMFe_-D_0cuF50gOMS8QFLCGTR1cPYM4vNas5dvM-mQZHKztWC76ASaswYVSyygAgVjyFOC3aPN4mK4hF1qartC2KtEpCQmf70yOBGrSZK_ReW9PMKZ6_rB-fQcRj1dz7hn70mcjB8Oxpt4qf8q-lwW_8-926XB8erqyewBGqBsIn40WVJ0VZVdVtJoo0Kc8dNP9T4clgYLhU-fYbuWLrrw.aw3[..]; HttpOnly; Path=/; SameSite=Lax
+ session=.eJyVkt1u2zAMhV_F0NUG1IWl-P8BBjRFe7VhXYfAYCQ6FmpLhkQnyIq--xSnbrLtajeSzgceiqT0ypq2B9-hZ_XPVxZR2NiA3sMO2Q17gHHUZhcdNHURjwgNGIr20E_4yX-OQClUkZ-kDI526vvjLdu8bW4YTNQ13k5OIqtZbyX07Ex__Yuld21D9gVNgDwRLQcOWyHKBHiellypgmcZL8KaSMGLNilzEXwjuuFUdsirNNUOQQWqQjdbC04tAI0arTZUg5Od3uM1-juE0NO1PjhNJ0OnPVl3rBX2-Ad4T3CR5I5Be5ThGOQe5xYXbQlmu0eiMFe_-D_0cuF50gOMS8QFLCGTR1cPYM4vNas5dvM-mQZHKztWC76ASaswYVSyygAgVjyFOC3aPN4mK4hF1qartC2KtEpCQmf70yOBGrSZK_ReW9PMKZ6_rB-fQcRj1dz7hn70mcjB8Oxpt4qf8q-lwW_8-926XB8erqyewBGqBsIn40WVJ0VZVdVtJoo0Kc8dNP9T4clgYLhU-fYbuWLrrw.aw4A7A.8mj2E5yQwegCkweZ7bt8V6tDS8M; HttpOnly; Path=/; SameSite=Lax
```

### 565-edit-unknown

Arguments: `POST /tenantmap/edit/no-such-mapping`

at header set-cookie, line 1, column 528, char 527: expected "…aGc8q3dy7q4r4.aw⟨3⟩", got "…aGc8q3dy7q4r4.aw⟨4⟩A7Q.p8dIi1mGmGUR…"

header set-cookie:

```diff
- session=.eJyVkt1unDAQhV9l5euwwl7AwAO06lbtVaP8aWXN4mGxCjayh0RJlHePlw3ZbXvVG8z5NGd8PPYrU20PocPA6odXtqK4sAFDgAOyK_a1d3voVwOMo7GHlXW0at1k9Zrt3nZXDCbqVHCTb5DVrHcN9OxEX_7FTfCtIvcbbYQ8FS0HDnshyhR4kZVca8nznMv4TRvBZZuWhYi-Ef1wTBf7akO1R9CR6hh678DrBaDVozOWavBNZx7xEv1dQhjoUj95Q0dDZwI5_1xr7PEP8NHgLMk_Rx2wib9RPuJ8xEU7gtkekCjOLSz-T71sSGjBUhzvUnEGS8kU0NcD2NOFzGqu3X1MRuHomo7Vgi9gMjpOGHVT5QCQaJ5Bksm2SPbpBhKRt9kma6XMqjQ29K4_XhLowdg5YQjGWTW3uP-y_XkPIhkr9T0ouutzUYDl-e1hk9wWv0qL1_zm27bcPv24sAYCT6gVxLfEZVWksqyqap0LmaXl6QTqfxIeDRaGc8q3dy7q4r4.aw3[..]; HttpOnly; Path=/; SameSite=Lax
+ session=.eJyVkt1unDAQhV9l5euwwl7AwAO06lbtVaP8aWXN4mGxCjayh0RJlHePlw3ZbXvVG8z5NGd8PPYrU20PocPA6odXtqK4sAFDgAOyK_a1d3voVwOMo7GHlXW0at1k9Zrt3nZXDCbqVHCTb5DVrHcN9OxEX_7FTfCtIvcbbYQ8FS0HDnshyhR4kZVca8nznMv4TRvBZZuWhYi-Ef1wTBf7akO1R9CR6hh678DrBaDVozOWavBNZx7xEv1dQhjoUj95Q0dDZwI5_1xr7PEP8NHgLMk_Rx2wib9RPuJ8xEU7gtkekCjOLSz-T71sSGjBUhzvUnEGS8kU0NcD2NOFzGqu3X1MRuHomo7Vgi9gMjpOGHVT5QCQaJ5Bksm2SPbpBhKRt9kma6XMqjQ29K4_XhLowdg5YQjGWTW3uP-y_XkPIhkr9T0ouutzUYDl-e1hk9wWv0qL1_zm27bcPv24sAYCT6gVxLfEZVWksqyqap0LmaXl6QTqfxIeDRaGc8q3dy7q4r4.aw4A7Q.p8dIi1mGmGURbwQoAQHlux1uPDE; HttpOnly; Path=/; SameSite=Lax
```

### 566-edit-group-by-alias

Arguments: `POST /tenantmap/edit/map-contoso-0002`

at header set-cookie, line 1, column 553, char 552: expected "…guFT59htauuyl.aw⟨3⟩", got "…guFT59htauuyl.aw⟨4⟩A7Q.N6ElFP16NlvK…"

header set-cookie:

```diff
- session=.eJyVkt1u2zAMhV_F0NUG1IWl-P8BBjRFe7VhXYfAYCQ6FmpLhkQnyIq--xSnbrLtajeSzgceiqT0ypq2B9-hZ_XPVxZR2NiA3sMO2Q17gHHUZhcdNHWRiAgNGIr20E_4yX-OplEBoYr8JGXwtFPfH2_Z5m1zw2CirvF2chJZzXoroWdn-utfLL1rG7IvaALkiWg5cNgKUSbA87TkShU8y3gR1kQKXrRJmYvgG9ENp8JDXqWpdggqUBX62VpwagFo1Gi1oRqc7PQer9HfIYServXBaToZOu3JumOtsMc_wHuCiyR3DNqjDMcg9zi3uGhLMNs9EoXJ-sX_oZcLz7MeYFwiLmAJmTy6egBzfqtZzbGb98k0OFrZsVrwBUxahQmjklUGALHiKcRp0ebxNllBLLI2XaVtUaRVEhI6258eCdSgzVyh99qaZk7x_GX9-AwiHqvm3jf0o89EDoZnT7tV_JR_LQ1-49_v1uX68HBl9QQu_JcGwjfjRZUnRVlV1W0mijQpzx00_1PhyWBguFT59htauuyl.aw3[..]; HttpOnly; Path=/; SameSite=Lax
+ session=.eJyVkt1u2zAMhV_F0NUG1IWl-P8BBjRFe7VhXYfAYCQ6FmpLhkQnyIq--xSnbrLtajeSzgceiqT0ypq2B9-hZ_XPVxZR2NiA3sMO2Q17gHHUZhcdNHWRiAgNGIr20E_4yX-OplEBoYr8JGXwtFPfH2_Z5m1zw2CirvF2chJZzXoroWdn-utfLL1rG7IvaALkiWg5cNgKUSbA87TkShU8y3gR1kQKXrRJmYvgG9ENp8JDXqWpdggqUBX62VpwagFo1Gi1oRqc7PQer9HfIYServXBaToZOu3JumOtsMc_wHuCiyR3DNqjDMcg9zi3uGhLMNs9EoXJ-sX_oZcLz7MeYFwiLmAJmTy6egBzfqtZzbGb98k0OFrZsVrwBUxahQmjklUGALHiKcRp0ebxNllBLLI2XaVtUaRVEhI6258eCdSgzVyh99qaZk7x_GX9-AwiHqvm3jf0o89EDoZnT7tV_JR_LQ1-49_v1uX68HBl9QQu_JcGwjfjRZUnRVlV1W0mijQpzx00_1PhyWBguFT59htauuyl.aw4A7Q.N6ElFP16NlvKq7jsNPIwSp-iBKY; HttpOnly; Path=/; SameSite=Lax
```

### 567-edit-legacy

Arguments: `POST /tenantmap/edit/map-legacy-0001`

at header set-cookie, line 1, column 553, char 552: expected "…guFT59htauuyl.aw⟨3⟩", got "…guFT59htauuyl.aw⟨4⟩A7Q.N6ElFP16NlvK…"

header set-cookie:

```diff
- session=.eJyVkt1u2zAMhV_F0NUG1IWl-P8BBjRFe7VhXYfAYCQ6FmpLhkQnyIq--xSnbrLtajeSzgceiqT0ypq2B9-hZ_XPVxZR2NiA3sMO2Q17gHHUZhcdNHWRiAgNGIr20E_4yX-OplEBoYr8JGXwtFPfH2_Z5m1zw2CirvF2chJZzXoroWdn-utfLL1rG7IvaALkiWg5cNgKUSbA87TkShU8y3gR1kQKXrRJmYvgG9ENp8JDXqWpdggqUBX62VpwagFo1Gi1oRqc7PQer9HfIYServXBaToZOu3JumOtsMc_wHuCiyR3DNqjDMcg9zi3uGhLMNs9EoXJ-sX_oZcLz7MeYFwiLmAJmTy6egBzfqtZzbGb98k0OFrZsVrwBUxahQmjklUGALHiKcRp0ebxNllBLLI2XaVtUaRVEhI6258eCdSgzVyh99qaZk7x_GX9-AwiHqvm3jf0o89EDoZnT7tV_JR_LQ1-49_v1uX68HBl9QQu_JcGwjfjRZUnRVlV1W0mijQpzx00_1PhyWBguFT59htauuyl.aw3[..]; HttpOnly; Path=/; SameSite=Lax
+ session=.eJyVkt1u2zAMhV_F0NUG1IWl-P8BBjRFe7VhXYfAYCQ6FmpLhkQnyIq--xSnbrLtajeSzgceiqT0ypq2B9-hZ_XPVxZR2NiA3sMO2Q17gHHUZhcdNHWRiAgNGIr20E_4yX-OplEBoYr8JGXwtFPfH2_Z5m1zw2CirvF2chJZzXoroWdn-utfLL1rG7IvaALkiWg5cNgKUSbA87TkShU8y3gR1kQKXrRJmYvgG9ENp8JDXqWpdggqUBX62VpwagFo1Gi1oRqc7PQer9HfIYServXBaToZOu3JumOtsMc_wHuCiyR3DNqjDMcg9zi3uGhLMNs9EoXJ-sX_oZcLz7MeYFwiLmAJmTy6egBzfqtZzbGb98k0OFrZsVrwBUxahQmjklUGALHiKcRp0ebxNllBLLI2XaVtUaRVEhI6258eCdSgzVyh99qaZk7x_GX9-AwiHqvm3jf0o89EDoZnT7tV_JR_LQ1-49_v1uX68HBl9QQu_JcGwjfjRZUnRVlV1W0mijQpzx00_1PhyWBguFT59htauuyl.aw4A7Q.N6ElFP16NlvKq7jsNPIwSp-iBKY; HttpOnly; Path=/; SameSite=Lax
```

### 568-edit-conflict

Arguments: `POST /tenantmap/edit/map-legacy-0001`

at header set-cookie, line 1, column 539, char 538: expected "…eGa8u03oD_oyA.aw⟨3⟩", got "…eGa8u03oD_oyA.aw⟨4⟩A7g.vlolswUh0Ckl…"

header set-cookie:

```diff
- session=.eJyVkk1u2zAQha8icB0ZIq3_AxSIi3aVomkKgxiTI0uIRArkyIEb5O6l5Ch221U3kt6HecM3Q70y2fTgW_Ss_vnKIgovNqD3cER2xx7QgKHoBP2EEfQOQZ-jAcYRdR0pa8h6uzFIG7Z_298xmKiV3k5OIatZbxX07EJ__YuVd40k-4wmQJ6IhgOHgxBlAjxPS651wbOMF-GZKMGLJilzEXwjumFOG_rqjuo5U6A6DHGw4PQK0OjRdoZqcKrtTniL_i4h9HSrX1xHs6HtPFl3rjX2-Ad4b3CV5M5Be1ThM8gTLiOu2hIsdo9EnTn61f-h1wNp2XdY8FpxBWvJ5NHVA5jLBS1qqd2_b0biaFXLasFXMHU6bBi1qjIAiDVPIU6LJo8PyRZikTXpNm2KIq2S0NDZfr4k0ENnloTed9bIpcXTp93XJxDxWMnPXtKPPhM5GJ49HrfxY_5QGvzGv9_vyt3LlxurJ3CEWkL4t3hR5UlRVlW1yUSRJuVlAvk_CWeDgeGa8u03oD_oyA.aw3[..]; HttpOnly; Path=/; SameSite=Lax
+ session=.eJyVkk1u2zAQha8icB0ZIq3_AxSIi3aVomkKgxiTI0uIRArkyIEb5O6l5Ch221U3kt6HecM3Q70y2fTgW_Ss_vnKIgovNqD3cER2xx7QgKHoBP2EEfQOQZ-jAcYRdR0pa8h6uzFIG7Z_298xmKiV3k5OIatZbxX07EJ__YuVd40k-4wmQJ6IhgOHgxBlAjxPS651wbOMF-GZKMGLJilzEXwjumFOG_rqjuo5U6A6DHGw4PQK0OjRdoZqcKrtTniL_i4h9HSrX1xHs6HtPFl3rjX2-Ad4b3CV5M5Be1ThM8gTLiOu2hIsdo9EnTn61f-h1wNp2XdY8FpxBWvJ5NHVA5jLBS1qqd2_b0biaFXLasFXMHU6bBi1qjIAiDVPIU6LJo8PyRZikTXpNm2KIq2S0NDZfr4k0ENnloTed9bIpcXTp93XJxDxWMnPXtKPPhM5GJ49HrfxY_5QGvzGv9_vyt3LlxurJ3CEWkL4t3hR5UlRVlW1yUSRJuVlAvk_CWeDgeGa8u03oD_oyA.aw4A7g.vlolswUh0CklIlxFkGegfRG_Ynk; HttpOnly; Path=/; SameSite=Lax
```

### 569-edit-invalid

Arguments: `POST /tenantmap/edit/map-contoso-0001`

at header set-cookie, line 1, column 532, char 531: expected "…ynlO-_AW-54m8.aw⟨3⟩", got "…ynlO-_AW-54m8.aw⟨4⟩A7g.PzhChvd3NbHM…"

header set-cookie:

```diff
- session=.eJyVkstu2zAQRX9F4DoKRFrvbYIAcdGsWiRNYRBjcWQRkUiFHCVwg_x7aTmq3XaVDcl7MHd4-Xhjsu3Bd-hZ_fONRRQmNqD3sEN2wa7uoys7jGD20e11pH3k8HnSDtUl27xvLhhM1ElvJ9cgq1lvG-jZkf76HzfetZLsE5oAeSJaDhy2QpQJ8DwtuVIFzzJehDFpBC_apMxF8I3ohkO80Fdpqh2CClSF1FsLTi0AjRqtNlSDazr9gufo3xJCT-f61Wk6GDrtybp9rbDHv8BHg5Mktw_aYxOWQb7gfMRFW4LZ7pFIm51f_H_0siGhAUMDjEvFCSwlk0dXD2COLzKruXbzcTMSR9t0rBZ8AZNW4YZRNVUGALHiKcRp0ebxNllBLLI2XaVtUaRVEho62x8eCdSgzZzQe22NnFs83qzvHkHEYyW_eEk_-kzkYHj2sFvFD_m30uB3fn-7LtevX8-snsARKgnhM_GiypOirKrqMhNFmpTHE8jPJDwYDAynlO-_AW-54m8.aw3[..]; HttpOnly; Path=/; SameSite=Lax
+ session=.eJyVkstu2zAQRX9F4DoKRFrvbYIAcdGsWiRNYRBjcWQRkUiFHCVwg_x7aTmq3XaVDcl7MHd4-Xhjsu3Bd-hZ_fONRRQmNqD3sEN2wa7uoys7jGD20e11pH3k8HnSDtUl27xvLhhM1ElvJ9cgq1lvG-jZkf76HzfetZLsE5oAeSJaDhy2QpQJ8DwtuVIFzzJehDFpBC_apMxF8I3ohkO80Fdpqh2CClSF1FsLTi0AjRqtNlSDazr9gufo3xJCT-f61Wk6GDrtybp9rbDHv8BHg5Mktw_aYxOWQb7gfMRFW4LZ7pFIm51f_H_0siGhAUMDjEvFCSwlk0dXD2COLzKruXbzcTMSR9t0rBZ8AZNW4YZRNVUGALHiKcRp0ebxNllBLLI2XaVtUaRVEho62x8eCdSgzZzQe22NnFs83qzvHkHEYyW_eEk_-kzkYHj2sFvFD_m30uB3fn-7LtevX8-snsARKgnhM_GiypOirKrqMhNFmpTHE8jPJDwYDAynlO-_AW-54m8.aw4A7g.PzhChvd3NbHM7SUE-BUhatOv4Qw; HttpOnly; Path=/; SameSite=Lax
```

### 570-delete-unknown

Arguments: `POST /tenantmap/delete/no-such-mapping`

at header set-cookie, line 1, column 528, char 527: expected "…aGc8q3dy7q4r4.aw⟨3⟩", got "…aGc8q3dy7q4r4.aw⟨4⟩A7w.-_1PdNZ5bhpI…"

header set-cookie:

```diff
- session=.eJyVkt1unDAQhV9l5euwwl7AwAO06lbtVaP8aWXN4mGxCjayh0RJlHePlw3ZbXvVG8z5NGd8PPYrU20PocPA6odXtqK4sAFDgAOyK_a1d3voVwOMo7GHlXW0at1k9Zrt3nZXDCbqVHCTb5DVrHcN9OxEX_7FTfCtIvcbbYQ8FS0HDnshyhR4kZVca8nznMv4TRvBZZuWhYi-Ef1wTBf7akO1R9CR6hh678DrBaDVozOWavBNZx7xEv1dQhjoUj95Q0dDZwI5_1xr7PEP8NHgLMk_Rx2wib9RPuJ8xEU7gtkekCjOLSz-T71sSGjBUhzvUnEGS8kU0NcD2NOFzGqu3X1MRuHomo7Vgi9gMjpOGHVT5QCQaJ5Bksm2SPbpBhKRt9kma6XMqjQ29K4_XhLowdg5YQjGWTW3uP-y_XkPIhkr9T0ouutzUYDl-e1hk9wWv0qL1_zm27bcPv24sAYCT6gVxLfEZVWksqyqap0LmaXl6QTqfxIeDRaGc8q3dy7q4r4.aw3[..]; HttpOnly; Path=/; SameSite=Lax
+ session=.eJyVkt1unDAQhV9l5euwwl7AwAO06lbtVaP8aWXN4mGxCjayh0RJlHePlw3ZbXvVG8z5NGd8PPYrU20PocPA6odXtqK4sAFDgAOyK_a1d3voVwOMo7GHlXW0at1k9Zrt3nZXDCbqVHCTb5DVrHcN9OxEX_7FTfCtIvcbbYQ8FS0HDnshyhR4kZVca8nznMv4TRvBZZuWhYi-Ef1wTBf7akO1R9CR6hh678DrBaDVozOWavBNZx7xEv1dQhjoUj95Q0dDZwI5_1xr7PEP8NHgLMk_Rx2wib9RPuJ8xEU7gtkekCjOLSz-T71sSGjBUhzvUnEGS8kU0NcD2NOFzGqu3X1MRuHomo7Vgi9gMjpOGHVT5QCQaJ5Bksm2SPbpBhKRt9kma6XMqjQ29K4_XhLowdg5YQjGWTW3uP-y_XkPIhkr9T0ouutzUYDl-e1hk9wWv0qL1_zm27bcPv24sAYCT6gVxLfEZVWksqyqap0LmaXl6QTqfxIeDRaGc8q3dy7q4r4.aw4A7w.-_1PdNZ5bhpIxMjRkZwhJjqi_I0; HttpOnly; Path=/; SameSite=Lax
```

### 572-delete-viewer-denied

Arguments: `POST /tenantmap/delete/map-contoso-0001`

at header set-cookie, line 1, column 389, char 388: expected "…uf_X8_ALNfozv.aw⟨3⟩", got "…uf_X8_ALNfozv.aw⟨4⟩A7w.Q_UwGPgoGiBC…"

header set-cookie:

```diff
- session=.eJyVj0FPxCAUhP8L560pXUqhNzXezKqbqAdjCIXHltgFFqira_zvdlebmHjyON_LzJv5QHLMvUh-jApQiwav5IAWJ3r4i1WKRmT_Am6CROFa07o2YDpCSKcZLQ03VU2ZqTsCuCLAmcaTL0DcJtQ-IS1T33kZdRtB6ukCTgdvXZ51b1P28X2WCXK2bpNmncFJl7cyfIPnn2gBwasetRWewWj1VJFVtVRsWRXSUFqQsiFFp7EuNGVlSSrSYUOn1OiH48pXC3uIp68pWe_EKWP9cI93b2EtiovNzeNypYfrcXclzy85dTasVnvl727xgZiw_2VNWcYMWsiMWtxwWjaMc37GmoYQShZoTBDFfzoeDU5uf_X8_ALNfozv.aw3[..]; HttpOnly; Path=/; SameSite=Lax
+ session=.eJyVj0FPxCAUhP8L560pXUqhNzXezKqbqAdjCIXHltgFFqira_zvdlebmHjyON_LzJv5QHLMvUh-jApQiwav5IAWJ3r4i1WKRmT_Am6CROFa07o2YDpCSKcZLQ03VU2ZqTsCuCLAmcaTL0DcJtQ-IS1T33kZdRtB6ukCTgdvXZ51b1P28X2WCXK2bpNmncFJl7cyfIPnn2gBwasetRWewWj1VJFVtVRsWRXSUFqQsiFFp7EuNGVlSSrSYUOn1OiH48pXC3uIp68pWe_EKWP9cI93b2EtiovNzeNypYfrcXclzy85dTasVnvl727xgZiw_2VNWcYMWsiMWtxwWjaMc37GmoYQShZoTBDFfzoeDU5uf_X8_ALNfozv.aw4A7w.Q_UwGPgoGiBCA5b0-f9HwM98aIU; HttpOnly; Path=/; SameSite=Lax
```

### 573-undo-without-token

Arguments: `POST /tenantmap/delete/undo`

at header set-cookie, line 1, column 552, char 551: expected "…Bwdvn-G-zd7po.aw⟨3⟩", got "…Bwdvn-G-zd7po.aw⟨4⟩A8A.KocqXGSo09At…"

header set-cookie:

```diff
- session=.eJyVUtFunDAQ_BXk5xBhH2DgAyLlquQpUdNUJ7SHl8Mq2Mheck2j_HsNF3qX9qkvwMzurGfWvLG67cF36Fn1_Y1FFF5sQO_hgOyKPXQYTUbZaESnrYo68BH-HLVDdR3NxQHGUZtDdAwFYyly6MnOVbZ7310xmKirvZ1cg6xivW2gZyf21790411bk_2BJpA8ES0HDnshigR4nhZcKcmzjMvwTBrBZZsUuQi64G2Y7Ye5SlPlEFRgVUi1t-DUSqBRo9WGKnBNp1_wkvq7hUKMS3x0mmZBp-d4r5XCHj8RHwPOkNxrwB6b8BngCy4RV2wJFrlHorA-v-r_4PVAQgOGwpbXjjOxtkweXTWAOd3Ygpbe3cdmahxt07FK8JWYtAobRtWUGQDEiqcQp7LN432ygVhkbbpJWynTMgkDne3nSwI1aLM49F5bUy8jnm-2988g4rGsv_iavvWZyMHw7OmwiZ_yh8LgI_96uy22x7sLqSdwhKqG8LNxWeaJLMqyvM6ETJPilKD-H4ezwMBwdvn-G-zd7po.aw3[..]; HttpOnly; Path=/; SameSite=Lax
+ session=.eJyVUtFunDAQ_BXk5xBhH2DgAyLlquQpUdNUJ7SHl8Mq2Mheck2j_HsNF3qX9qkvwMzurGfWvLG67cF36Fn1_Y1FFF5sQO_hgOyKPXQYTUbZaESnrYo68BH-HLVDdR3NxQHGUZtDdAwFYyly6MnOVbZ7310xmKirvZ1cg6xivW2gZyf21790411bk_2BJpA8ES0HDnshigR4nhZcKcmzjMvwTBrBZZsUuQi64G2Y7Ye5SlPlEFRgVUi1t-DUSqBRo9WGKnBNp1_wkvq7hUKMS3x0mmZBp-d4r5XCHj8RHwPOkNxrwB6b8BngCy4RV2wJFrlHorA-v-r_4PVAQgOGwpbXjjOxtkweXTWAOd3Ygpbe3cdmahxt07FK8JWYtAobRtWUGQDEiqcQp7LN432ygVhkbbpJWynTMgkDne3nSwI1aLM49F5bUy8jnm-2988g4rGsv_iavvWZyMHw7OmwiZ_yh8LgI_96uy22x7sLqSdwhKqG8LNxWeaJLMqyvM6ETJPilKD-H4ezwMBwdvn-G-zd7po.aw4A8A.KocqXGSo09AtSSsvddW67a4U4n4; HttpOnly; Path=/; SameSite=Lax
```

### 574-undo-restore

Arguments: `POST /tenantmap/delete/undo`

at header set-cookie, line 1, column 541, char 540: expected "…AcJny-S87xufh.aw⟨3⟩", got "…AcJny-S87xufh.aw⟨4⟩A8A.MkYmkFBiu67n…"

header set-cookie:

```diff
- session=.eJyVktFunDAQRX8F-amVQoS9gIEPqNSt0qdWTVOt0CweFqtgI3vYVRrl32vYkN02T3kB7tHc8dwxT6xue_Adelb9emIRhRcb0Hs4ILthdzCO2hyik6YuEhGhAUPREfoJP_iPkUNP1qG6Zbvn3Q2Dibra28k1yCrW2wZ6dqZ_3uLGu7Ym-xtNgDwRLQcOeyGKBHieFlwpybOMy_BMGsFlmxS5CL4R3TAPG_oqTZVDUIGqkGFvwakVoFGj1YYqcE2nj3iN_i-hEONan5ym2dDpOd5jpbDHf8BLg4sk9xi0xyZ8BnnEJeKqLcFi90gUtulX_6teDzzvd4BxrbiAtWTy6KoBzPl-FrXU7l42U-Nom45Vgq9g0ipsGFVTZgAQK55CnMo2j_fJBmKRtekmbaVMyyQ0dLafLwnUoM0yoffamnpp8fBp-_UBRDyW9Rdf088-EzkYnt0fNvF9_q0w-J3_-Lwttqe7K6sncISqhvBrcVnmiSzKsrzNhEyT4pygfs-Es8HAcJny-S87xufh.aw3[..]; HttpOnly; Path=/; SameSite=Lax
+ session=.eJyVktFunDAQRX8F-amVQoS9gIEPqNSt0qdWTVOt0CweFqtgI3vYVRrl32vYkN02T3kB7tHc8dwxT6xue_Adelb9emIRhRcb0Hs4ILthdzCO2hyik6YuEhGhAUPREfoJP_iPkUNP1qG6Zbvn3Q2Dibra28k1yCrW2wZ6dqZ_3uLGu7Ym-xtNgDwRLQcOeyGKBHieFlwpybOMy_BMGsFlmxS5CL4R3TAPG_oqTZVDUIGqkGFvwakVoFGj1YYqcE2nj3iN_i-hEONan5ym2dDpOd5jpbDHf8BLg4sk9xi0xyZ8BnnEJeKqLcFi90gUtulX_6teDzzvd4BxrbiAtWTy6KoBzPl-FrXU7l42U-Nom45Vgq9g0ipsGFVTZgAQK55CnMo2j_fJBmKRtekmbaVMyyQ0dLafLwnUoM0yoffamnpp8fBp-_UBRDyW9Rdf088-EzkYnt0fNvF9_q0w-J3_-Lwttqe7K6sncISqhvBrcVnmiSzKsrzNhEyT4pygfs-Es8HAcJny-S87xufh.aw4A8A.MkYmkFBiu67nBjtJ4nFu50nXSig; HttpOnly; Path=/; SameSite=Lax
```

### 575-undo-again-expired

Arguments: `POST /tenantmap/delete/undo`

at header set-cookie, line 1, column 552, char 551: expected "…Bwdvn-G-zd7po.aw⟨3⟩", got "…Bwdvn-G-zd7po.aw⟨4⟩A8Q.CUyEUUvkbT9h…"

header set-cookie:

```diff
- session=.eJyVUtFunDAQ_BXk5xBhH2DgAyLlquQpUdNUJ7SHl8Mq2Mheck2j_HsNF3qX9qkvwMzurGfWvLG67cF36Fn1_Y1FFF5sQO_hgOyKPXQYTUbZaESnrYo68BH-HLVDdR3NxQHGUZtDdAwFYyly6MnOVbZ7310xmKirvZ1cg6xivW2gZyf21790411bk_2BJpA8ES0HDnshigR4nhZcKcmzjMvwTBrBZZsUuQi64G2Y7Ye5SlPlEFRgVUi1t-DUSqBRo9WGKnBNp1_wkvq7hUKMS3x0mmZBp-d4r5XCHj8RHwPOkNxrwB6b8BngCy4RV2wJFrlHorA-v-r_4PVAQgOGwpbXjjOxtkweXTWAOd3Ygpbe3cdmahxt07FK8JWYtAobRtWUGQDEiqcQp7LN432ygVhkbbpJWynTMgkDne3nSwI1aLM49F5bUy8jnm-2988g4rGsv_iavvWZyMHw7OmwiZ_yh8LgI_96uy22x7sLqSdwhKqG8LNxWeaJLMqyvM6ETJPilKD-H4ezwMBwdvn-G-zd7po.aw3[..]; HttpOnly; Path=/; SameSite=Lax
+ session=.eJyVUtFunDAQ_BXk5xBhH2DgAyLlquQpUdNUJ7SHl8Mq2Mheck2j_HsNF3qX9qkvwMzurGfWvLG67cF36Fn1_Y1FFF5sQO_hgOyKPXQYTUbZaESnrYo68BH-HLVDdR3NxQHGUZtDdAwFYyly6MnOVbZ7310xmKirvZ1cg6xivW2gZyf21790411bk_2BJpA8ES0HDnshigR4nhZcKcmzjMvwTBrBZZsUuQi64G2Y7Ye5SlPlEFRgVUi1t-DUSqBRo9WGKnBNp1_wkvq7hUKMS3x0mmZBp-d4r5XCHj8RHwPOkNxrwB6b8BngCy4RV2wJFrlHorA-v-r_4PVAQgOGwpbXjjOxtkweXTWAOd3Ygpbe3cdmahxt07FK8JWYtAobRtWUGQDEiqcQp7LN432ygVhkbbpJWynTMgkDne3nSwI1aLM49F5bUy8jnm-2988g4rGsv_iavvWZyMHw7OmwiZ_yh8LgI_96uy22x7sLqSdwhKqG8LNxWeaJLMqyvM6ETJPilKD-H4ezwMBwdvn-G-zd7po.aw4A8Q.CUyEUUvkbT9hWHdBea_N4IjhB4c; HttpOnly; Path=/; SameSite=Lax
```

### 576-undo-viewer-denied

Arguments: `POST /tenantmap/delete/undo`

at header set-cookie, line 1, column 389, char 388: expected "…uf_X8_ALNfozv.aw⟨3⟩", got "…uf_X8_ALNfozv.aw⟨4⟩A8Q.VgZQtGoEj-I-…"

header set-cookie:

```diff
- session=.eJyVj0FPxCAUhP8L560pXUqhNzXezKqbqAdjCIXHltgFFqira_zvdlebmHjyON_LzJv5QHLMvUh-jApQiwav5IAWJ3r4i1WKRmT_Am6CROFa07o2YDpCSKcZLQ03VU2ZqTsCuCLAmcaTL0DcJtQ-IS1T33kZdRtB6ukCTgdvXZ51b1P28X2WCXK2bpNmncFJl7cyfIPnn2gBwasetRWewWj1VJFVtVRsWRXSUFqQsiFFp7EuNGVlSSrSYUOn1OiH48pXC3uIp68pWe_EKWP9cI93b2EtiovNzeNypYfrcXclzy85dTasVnvl727xgZiw_2VNWcYMWsiMWtxwWjaMc37GmoYQShZoTBDFfzoeDU5uf_X8_ALNfozv.aw3[..]; HttpOnly; Path=/; SameSite=Lax
+ session=.eJyVj0FPxCAUhP8L560pXUqhNzXezKqbqAdjCIXHltgFFqira_zvdlebmHjyON_LzJv5QHLMvUh-jApQiwav5IAWJ3r4i1WKRmT_Am6CROFa07o2YDpCSKcZLQ03VU2ZqTsCuCLAmcaTL0DcJtQ-IS1T33kZdRtB6ukCTgdvXZ51b1P28X2WCXK2bpNmncFJl7cyfIPnn2gBwasetRWewWj1VJFVtVRsWRXSUFqQsiFFp7EuNGVlSSrSYUOn1OiH48pXC3uIp68pWe_EKWP9cI93b2EtiovNzeNypYfrcXclzy85dTasVnvl727xgZiw_2VNWcYMWsiMWtxwWjaMc37GmoYQShZoTBDFfzoeDU5uf_X8_ALNfozv.aw4A8Q.VgZQtGoEj-I-BvGOhixZ7hEA82g; HttpOnly; Path=/; SameSite=Lax
```

### 577-add-operator

Arguments: `POST /tenantmap/add`

at header set-cookie, line 1, column 536, char 535: expected "…CEWNnTPyac2fY.aw⟨3⟩", got "…CEWNnTPyac2fY.aw⟨4⟩A8g.nMvsDNa2MNFd…"

header set-cookie:

```diff
- session=.eJyVUsFq3DAQ_RWjUwvrINe2vPath3ZbSqGQNiGUxYylUSzitVxp7GUb8u-VvTFdklNO0nvMm3nzpEdW6w58i55Vvx9ZROFgB_Qe7pFt2HcYBtPfR0dDbZREhD30FE3QjfjOv49AKVSRH6UMCj123emK7Z_2GwYjtbW3o5PIKtZZCR07s39f09I7XZN9wD6Q27JUXJYgUyk46iZLy1TpQgvIRKNB6FSqMlEi6AZ0h9l26KsMVQ5BBVaFbRoLTq0E9mqwpqcKnGzNhJfUyxJCT5f46AzNgtZ4su601v-H5E4Be5ThGuCEy0YrtgSL3CNRiNGv-nOOBxheE-eJ--ftahysbFn1IVmJ0aiQEhc5JDpXsdimeZxxjnHJlY4bnTdp1uhEZXlo62w3Bz16dIsL743t66XD7uuuOz7c_sTtTnzBm8l9vLve3cG36-am-PXjD58-06dY3OZ54S-knsARqhrCP0mKUvAivFd5VSR8m4tis0yq3-JwFvRwmF3asCCEWNnTPyac2fY.aw3[..]; HttpOnly; Path=/; SameSite=Lax
+ session=.eJyVUsFq3DAQ_RWjUwvrINe2vPath3ZbSqGQNiGUxYylUSzitVxp7GUb8u-VvTFdklNO0nvMm3nzpEdW6w58i55Vvx9ZROFgB_Qe7pFt2HcYBtPfR0dDbZREhD30FE3QjfjOv49AKVSRH6UMCj123emK7Z_2GwYjtbW3o5PIKtZZCR07s39f09I7XZN9wD6Q27JUXJYgUyk46iZLy1TpQgvIRKNB6FSqMlEi6AZ0h9l26KsMVQ5BBVaFbRoLTq0E9mqwpqcKnGzNhJfUyxJCT5f46AzNgtZ4su601v-H5E4Be5ThGuCEy0YrtgSL3CNRiNGv-nOOBxheE-eJ--ftahysbFn1IVmJ0aiQEhc5JDpXsdimeZxxjnHJlY4bnTdp1uhEZXlo62w3Bz16dIsL743t66XD7uuuOz7c_sTtTnzBm8l9vLve3cG36-am-PXjD58-06dY3OZ54S-knsARqhrCP0mKUvAivFd5VSR8m4tis0yq3-JwFvRwmF3asCCEWNnTPyac2fY.aw4A8g.nMvsDNa2MNFdnyErfkH9ASMkSC8; HttpOnly; Path=/; SameSite=Lax
```

### 578-tenantmap-after

Arguments: `GET /tenantmap`

at header set-cookie, line 1, column 467, char 466: expected "…J-6_PgEvufOhA.aw⟨3⟩", got "…J-6_PgEvufOhA.aw⟨4⟩A8g.kkomA-dgNgRI…"

header set-cookie:

```diff
- session=.eJyVkUFOwzAQRe-SNUGxm8RJDoBEEaxAlCJkTeNJY5HYkT1tVRB3xw0NLbBiY_k__T-eGb9HsKFWertxNUZV1NkauuhipG9_ce1dI8m-ogmQJbxhwGDFeZEAy9OCKSVYljERzqTmTDRJkfOQG9D1PqqeQ12lqXIIKlAFvl1ZcGoCaNRgtaEKXN3qLZ6j3xZCT-d65zQdAq32ZN2-UtjhD3AscJLk9kF7rMM1yC2OI07aEoxxj0TarP2U_9bTg4QGDPUwTI4TmCwbj67qwcD6W43el-NmJA62bqOKswlstAobRlWXGQDEiqUQp6LJ41Uyg5hnTTpLGyHSMgkFne0OnwSq12bs0HttjRxLLK_md0vg8VDKGy_pqct4DoZli_UsXuT3hcEH9ng9L-a727OoJ3CESgJFFRNlnoiiLMvLjIs0Kb4mkP_p8BAw0J-6_PgEvufOhA.aw3[..]; HttpOnly; Path=/; SameSite=Lax
+ session=.eJyVkUFOwzAQRe-SNUGxm8RJDoBEEaxAlCJkTeNJY5HYkT1tVRB3xw0NLbBiY_k__T-eGb9HsKFWertxNUZV1NkauuhipG9_ce1dI8m-ogmQJbxhwGDFeZEAy9OCKSVYljERzqTmTDRJkfOQG9D1PqqeQ12lqXIIKlAFvl1ZcGoCaNRgtaEKXN3qLZ6j3xZCT-d65zQdAq32ZN2-UtjhD3AscJLk9kF7rMM1yC2OI07aEoxxj0TarP2U_9bTg4QGDPUwTI4TmCwbj67qwcD6W43el-NmJA62bqOKswlstAobRlWXGQDEiqUQp6LJ41Uyg5hnTTpLGyHSMgkFne0OnwSq12bs0HttjRxLLK_md0vg8VDKGy_pqct4DoZli_UsXuT3hcEH9ng9L-a727OoJ3CESgJFFRNlnoiiLMvLjIs0Kb4mkP_p8BAw0J-6_PgEvufOhA.aw4A8g.kkomA-dgNgRIpzlIBHS99CU5V-4; HttpOnly; Path=/; SameSite=Lax
```

at body, line 23, column 97, char 1403: expected "…jMjE3ZjA4NjIi.aw⟨3⟩", got "…jMjE3ZjA4NjIi.aw⟨4⟩A8g.J4ud2JbeeYcL…"

body:

```diff
  ⋮
      <link href="/static/css/hookwise-console.css?v=5eb33b94e179" rel="stylesheet">
      <meta name="hookwise-logo-url" content="/static/img/logo.png?v=6bac096cb166">
      <meta name="hookwise-ticket-url-template" content="http://127.0.0.1:38923/v4_6_release/services/system_io/Service/fv_sr100_request.rails?service_recid={ticket_id}">
-     <meta name="csrf-token" content="IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw3[..]">
+     <meta name="csrf-token" content="IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw4A8g.J4ud2JbeeYcLVyXiCCZ7wuWeNdo">
      <meta name="hw-account" content="[..]">
      
      <meta name="hw-perms" content="audit:read dashboard:read endpoint:archive endpoint:read endpoint:test endpoint:write history:delete history:read history:retry secret:reveal secret:rotate settings:read settings:write tenantmap:read tenantmap:write user:manage user:read">
  ⋮
  </head>
  
  <body class="" hx-boost="true"
-     hx-headers='{"X-CSRFToken": "IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw3[..]"}'>
+     hx-headers='{"X-CSRFToken": "IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw4A8g.J4ud2JbeeYcLVyXiCCZ7wuWeNdo"}'>
      
      
  <svg xmlns="http://www.w3.org/2000/svg" class="hw-sprite" aria-hidden="true" focusable="false">
  ⋮
                  </a>
                  
                  <form action="/logout" method="POST" hx-boost="false" style="display: contents">
-                     <input type="hidden" name="csrf_token" value="IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw3[..]">
+                     <input type="hidden" name="csrf_token" value="IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw4A8g.J4ud2JbeeYcLVyXiCCZ7wuWeNdo">
                      <button type="submit" class="nav-link nav-logout">
                          
  <svg class="nav-icon" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true" focusable="false">
  ⋮
                          <form action="/tenantmap/delete/[..]" method="POST" hx-boost="false"
                              class="d-inline hw-confirm-mapping-delete"
                              data-mapping-label="abc corp, mail.example, strasse.example, sub.example.com">
-                             <input type="hidden" name="csrf_token" value="IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw3[..]">
+                             <input type="hidden" name="csrf_token" value="IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw4A8g.J4ud2JbeeYcLVyXiCCZ7wuWeNdo">
                              <button type="button" class="btn btn-sm btn-link text-danger p-0 text-decoration-none" data-braucht="tenantmap:write"
                                  data-tooltip="Delete Mapping" aria-label="Delete mapping" onclick="confirmMappingDelete(this)">
                                  <svg class="hw-icon" width="16" height="16" aria-hidden="true" focusable="false"><use href="#i-trash-fill"></use></svg>
  ⋮
                          <form action="/tenantmap/delete/map-contoso-0001" method="POST" hx-boost="false"
                              class="d-inline hw-confirm-mapping-delete"
                              data-mapping-label="contoso.com, contoso.net">
-                             <input type="hidden" name="csrf_token" value="IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw3[..]">
+                             <input type="hidden" name="csrf_token" value="IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw4A8g.J4ud2JbeeYcLVyXiCCZ7wuWeNdo">
                              <button type="button" class="btn btn-sm btn-link text-danger p-0 text-decoration-none" data-braucht="tenantmap:write"
                                  data-tooltip="Delete Mapping" aria-label="Delete mapping" onclick="confirmMappingDelete(this)">
                                  <svg class="hw-icon" width="16" height="16" aria-hidden="true" focusable="false"><use href="#i-trash-fill"></use></svg>
  ⋮
                          <form action="/tenantmap/delete/map-northwind-0001" method="POST" hx-boost="false"
                              class="d-inline hw-confirm-mapping-delete"
                              data-mapping-label="northwind.example, northwind.onmicrosoft.com">
-                             <input type="hidden" name="csrf_token" value="IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw3[..]">
+                             <input type="hidden" name="csrf_token" value="IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw4A8g.J4ud2JbeeYcLVyXiCCZ7wuWeNdo">
                              <button type="button" class="btn btn-sm btn-link text-danger p-0 text-decoration-none" data-braucht="tenantmap:write"
                                  data-tooltip="Delete Mapping" aria-label="Delete mapping" onclick="confirmMappingDelete(this)">
                                  <svg class="hw-icon" width="16" height="16" aria-hidden="true" focusable="false"><use href="#i-trash-fill"></use></svg>
  ⋮
                          <form action="/tenantmap/delete/[..]" method="POST" hx-boost="false"
                              class="d-inline hw-confirm-mapping-delete"
                              data-mapping-label="op.example">
-                             <input type="hidden" name="csrf_token" value="IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw3[..]">
+                             <input type="hidden" name="csrf_token" value="IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw4A8g.J4ud2JbeeYcLVyXiCCZ7wuWeNdo">
                              <button type="button" class="btn btn-sm btn-link text-danger p-0 text-decoration-none" data-braucht="tenantmap:write"
                                  data-tooltip="Delete Mapping" aria-label="Delete mapping" onclick="confirmMappingDelete(this)">
                                  <svg class="hw-icon" width="16" height="16" aria-hidden="true" focusable="false"><use href="#i-trash-fill"></use></svg>
  ⋮
                          <form action="/tenantmap/delete/map-restored-0001" method="POST" hx-boost="false"
                              class="d-inline hw-confirm-mapping-delete"
                              data-mapping-label="restored.example">
-                             <input type="hidden" name="csrf_token" value="IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw3[..]">
+                             <input type="hidden" name="csrf_token" value="IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw4A8g.J4ud2JbeeYcLVyXiCCZ7wuWeNdo">
                              <button type="button" class="btn btn-sm btn-link text-danger p-0 text-decoration-none" data-braucht="tenantmap:write"
                                  data-tooltip="Delete Mapping" aria-label="Delete mapping" onclick="confirmMappingDelete(this)">
                                  <svg class="hw-icon" width="16" height="16" aria-hidden="true" focusable="false"><use href="#i-trash-fill"></use></svg>
  ⋮
                          <form action="/tenantmap/delete/[..]" method="POST" hx-boost="false"
                              class="d-inline hw-confirm-mapping-delete"
                              data-mapping-label="single.example">
-                             <input type="hidden" name="csrf_token" value="IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw3[..]">
+                             <input type="hidden" name="csrf_token" value="IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw4A8g.J4ud2JbeeYcLVyXiCCZ7wuWeNdo">
                              <button type="button" class="btn btn-sm btn-link text-danger p-0 text-decoration-none" data-braucht="tenantmap:write"
                                  data-tooltip="Delete Mapping" aria-label="Delete mapping" onclick="confirmMappingDelete(this)">
                                  <svg class="hw-icon" width="16" height="16" aria-hidden="true" focusable="false"><use href="#i-trash-fill"></use></svg>
  ⋮
                  <button type="button" class="btn-close btn-close-white" data-bs-dismiss="modal" aria-label="Close add mapping dialog"></button>
              </div>
              <form action="/tenantmap/add" method="POST" hx-boost="false">
-                     <input type="hidden" name="csrf_token" value="IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw3[..]">
+                     <input type="hidden" name="csrf_token" value="IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw4A8g.J4ud2JbeeYcLVyXiCCZ7wuWeNdo">
                      <div class="mb-3">
                          <label for="add_tenant_values" class="small text-secondary fw-bold text-uppercase ls-1 mb-2">Tenant Values</label>
                          <textarea id="add_tenant_values" name="tenant_values" rows="6"
  ⋮
                  <button type="button" class="btn-close btn-close-white" data-bs-dismiss="modal" aria-label="Close edit mapping dialog"></button>
              </div>
              <form id="editMappingForm" method="POST" action="/tenantmap/edit/0" hx-boost="false">
-                     <input type="hidden" name="csrf_token" value="IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw3[..]">
+                     <input type="hidden" name="csrf_token" value="IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw4A8g.J4ud2JbeeYcLVyXiCCZ7wuWeNdo">
                      <div class="mb-3">
                          <label for="edit_tenant_values" class="small text-secondary fw-bold text-uppercase ls-1 mb-2">Tenant Values</label>
                          <textarea id="edit_tenant_values" name="tenant_values" rows="6"
  ⋮
```

### 601-fwd-list-admin

Arguments: `GET /customer-webhooks`

at header set-cookie, line 1, column 467, char 466: expected "…J-6_PgEvufOhA.aw⟨3⟩", got "…J-6_PgEvufOhA.aw⟨4⟩A8w.EkE_RCe7IRRA…"

header set-cookie:

```diff
- session=.eJyVkUFOwzAQRe-SNUGxm8RJDoBEEaxAlCJkTeNJY5HYkT1tVRB3xw0NLbBiY_k__T-eGb9HsKFWertxNUZV1NkauuhipG9_ce1dI8m-ogmQJbxhwGDFeZEAy9OCKSVYljERzqTmTDRJkfOQG9D1PqqeQ12lqXIIKlAFvl1ZcGoCaNRgtaEKXN3qLZ6j3xZCT-d65zQdAq32ZN2-UtjhD3AscJLk9kF7rMM1yC2OI07aEoxxj0TarP2U_9bTg4QGDPUwTI4TmCwbj67qwcD6W43el-NmJA62bqOKswlstAobRlWXGQDEiqUQp6LJ41Uyg5hnTTpLGyHSMgkFne0OnwSq12bs0HttjRxLLK_md0vg8VDKGy_pqct4DoZli_UsXuT3hcEH9ng9L-a727OoJ3CESgJFFRNlnoiiLMvLjIs0Kb4mkP_p8BAw0J-6_PgEvufOhA.aw3[..]; HttpOnly; Path=/; SameSite=Lax
+ session=.eJyVkUFOwzAQRe-SNUGxm8RJDoBEEaxAlCJkTeNJY5HYkT1tVRB3xw0NLbBiY_k__T-eGb9HsKFWertxNUZV1NkauuhipG9_ce1dI8m-ogmQJbxhwGDFeZEAy9OCKSVYljERzqTmTDRJkfOQG9D1PqqeQ12lqXIIKlAFvl1ZcGoCaNRgtaEKXN3qLZ6j3xZCT-d65zQdAq32ZN2-UtjhD3AscJLk9kF7rMM1yC2OI07aEoxxj0TarP2U_9bTg4QGDPUwTI4TmCwbj67qwcD6W43el-NmJA62bqOKswlstAobRlWXGQDEiqUQp6LJ41Uyg5hnTTpLGyHSMgkFne0OnwSq12bs0HttjRxLLK_md0vg8VDKGy_pqct4DoZli_UsXuT3hcEH9ng9L-a727OoJ3CESgJFFRNlnoiiLMvLjIs0Kb4mkP_p8BAw0J-6_PgEvufOhA.aw4A8w.EkE_RCe7IRRAdM5VTLZwd6T7oeM; HttpOnly; Path=/; SameSite=Lax
```

at body, line 23, column 97, char 1404: expected "…jMjE3ZjA4NjIi.aw⟨3⟩", got "…jMjE3ZjA4NjIi.aw⟨4⟩A8w.KnGnUmt0zBUh…"

body:

```diff
  ⋮
      <link href="/static/css/hookwise-console.css?v=5eb33b94e179" rel="stylesheet">
      <meta name="hookwise-logo-url" content="/static/img/logo.png?v=6bac096cb166">
      <meta name="hookwise-ticket-url-template" content="http://127.0.0.1:38923/v4_6_release/services/system_io/Service/fv_sr100_request.rails?service_recid={ticket_id}">
-     <meta name="csrf-token" content="IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw3[..]">
+     <meta name="csrf-token" content="IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw4A8w.KnGnUmt0zBUh09luA87jo_kuxQ8">
      <meta name="hw-account" content="[..]">
      
      <meta name="hw-perms" content="audit:read dashboard:read endpoint:archive endpoint:read endpoint:test endpoint:write history:delete history:read history:retry secret:reveal secret:rotate settings:read settings:write tenantmap:read tenantmap:write user:manage user:read">
  ⋮
  </head>
  
  <body class="" hx-boost="true"
-     hx-headers='{"X-CSRFToken": "IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw3[..]"}'>
+     hx-headers='{"X-CSRFToken": "IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw4A8w.KnGnUmt0zBUh09luA87jo_kuxQ8"}'>
      
      
  <svg xmlns="http://www.w3.org/2000/svg" class="hw-sprite" aria-hidden="true" focusable="false">
  ⋮
                  </a>
                  
                  <form action="/logout" method="POST" hx-boost="false" style="display: contents">
-                     <input type="hidden" name="csrf_token" value="IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw3[..]">
+                     <input type="hidden" name="csrf_token" value="IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw4A8w.KnGnUmt0zBUh09luA87jo_kuxQ8">
                      <button type="submit" class="nav-link nav-logout">
                          
  <svg class="nav-icon" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true" focusable="false">
  ⋮
            
            <a class="btn btn-sm btn-outline-primary" href="/customer-webhooks/cwh-restored-0001/edit">Bearbeiten</a>
            <form method="post" action="/customer-webhooks/cwh-restored-0001/toggle" hx-boost="false">
-             <input type="hidden" name="csrf_token" value="IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw3[..]">
+             <input type="hidden" name="csrf_token" value="IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw4A8w.KnGnUmt0zBUh09luA87jo_kuxQ8">
              <button class="btn btn-sm btn-outline-secondary" type="submit">Pausieren</button>
            </form>
            <a class="btn btn-sm btn-outline-secondary" href="/customer-webhooks/cwh-restored-0001/deliveries">Zustellungen</a>
  ⋮
            
            <a class="btn btn-sm btn-outline-primary" href="/customer-webhooks/cwh-bravo-0001/edit">Bearbeiten</a>
            <form method="post" action="/customer-webhooks/cwh-bravo-0001/toggle" hx-boost="false">
-             <input type="hidden" name="csrf_token" value="IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw3[..]">
+             <input type="hidden" name="csrf_token" value="IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw4A8w.KnGnUmt0zBUh09luA87jo_kuxQ8">
              <button class="btn btn-sm btn-outline-secondary" type="submit">Aktivieren</button>
            </form>
            <a class="btn btn-sm btn-outline-secondary" href="/customer-webhooks/cwh-bravo-0001/deliveries">Zustellungen</a>
  ⋮
            
            <a class="btn btn-sm btn-outline-primary" href="/customer-webhooks/[..]/edit">Bearbeiten</a>
            <form method="post" action="/customer-webhooks/[..]/toggle" hx-boost="false">
-             <input type="hidden" name="csrf_token" value="IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw3[..]">
+             <input type="hidden" name="csrf_token" value="IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw4A8w.KnGnUmt0zBUh09luA87jo_kuxQ8">
              <button class="btn btn-sm btn-outline-secondary" type="submit">Pausieren</button>
            </form>
            <a class="btn btn-sm btn-outline-secondary" href="/customer-webhooks/[..]/deliveries">Zustellungen</a>
  ⋮
            
            <a class="btn btn-sm btn-outline-primary" href="/customer-webhooks/[..]/edit">Bearbeiten</a>
            <form method="post" action="/customer-webhooks/[..]/toggle" hx-boost="false">
-             <input type="hidden" name="csrf_token" value="IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw3[..]">
+             <input type="hidden" name="csrf_token" value="IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw4A8w.KnGnUmt0zBUh09luA87jo_kuxQ8">
              <button class="btn btn-sm btn-outline-secondary" type="submit">Pausieren</button>
            </form>
            <a class="btn btn-sm btn-outline-secondary" href="/customer-webhooks/[..]/deliveries">Zustellungen</a>
  ⋮
            
            <a class="btn btn-sm btn-outline-primary" href="/customer-webhooks/[..]/edit">Bearbeiten</a>
            <form method="post" action="/customer-webhooks/[..]/toggle" hx-boost="false">
-             <input type="hidden" name="csrf_token" value="IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw3[..]">
+             <input type="hidden" name="csrf_token" value="IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw4A8w.KnGnUmt0zBUh09luA87jo_kuxQ8">
              <button class="btn btn-sm btn-outline-secondary" type="submit">Pausieren</button>
            </form>
            <a class="btn btn-sm btn-outline-secondary" href="/customer-webhooks/[..]/deliveries">Zustellungen</a>
  ⋮
            
            <a class="btn btn-sm btn-outline-primary" href="/customer-webhooks/[..]/edit">Bearbeiten</a>
            <form method="post" action="/customer-webhooks/[..]/toggle" hx-boost="false">
-             <input type="hidden" name="csrf_token" value="IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw3[..]">
+             <input type="hidden" name="csrf_token" value="IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw4A8w.KnGnUmt0zBUh09luA87jo_kuxQ8">
              <button class="btn btn-sm btn-outline-secondary" type="submit">Aktivieren</button>
            </form>
            <a class="btn btn-sm btn-outline-secondary" href="/customer-webhooks/[..]/deliveries">Zustellungen</a>
  ⋮
            
            <a class="btn btn-sm btn-outline-primary" href="/customer-webhooks/[..]/edit">Bearbeiten</a>
            <form method="post" action="/customer-webhooks/[..]/toggle" hx-boost="false">
-             <input type="hidden" name="csrf_token" value="IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw3[..]">
+             <input type="hidden" name="csrf_token" value="IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw4A8w.KnGnUmt0zBUh09luA87jo_kuxQ8">
              <button class="btn btn-sm btn-outline-secondary" type="submit">Pausieren</button>
            </form>
            <a class="btn btn-sm btn-outline-secondary" href="/customer-webhooks/[..]/deliveries">Zustellungen</a>
  ⋮
```

### 602-fwd-list-viewer

Arguments: `GET /customer-webhooks`

at header set-cookie, line 1, column 389, char 388: expected "…uf_X8_ALNfozv.aw⟨3⟩", got "…uf_X8_ALNfozv.aw⟨4⟩A8w.bn3cH2Kn4NYH…"

header set-cookie:

```diff
- session=.eJyVj0FPxCAUhP8L560pXUqhNzXezKqbqAdjCIXHltgFFqira_zvdlebmHjyON_LzJv5QHLMvUh-jApQiwav5IAWJ3r4i1WKRmT_Am6CROFa07o2YDpCSKcZLQ03VU2ZqTsCuCLAmcaTL0DcJtQ-IS1T33kZdRtB6ukCTgdvXZ51b1P28X2WCXK2bpNmncFJl7cyfIPnn2gBwasetRWewWj1VJFVtVRsWRXSUFqQsiFFp7EuNGVlSSrSYUOn1OiH48pXC3uIp68pWe_EKWP9cI93b2EtiovNzeNypYfrcXclzy85dTasVnvl727xgZiw_2VNWcYMWsiMWtxwWjaMc37GmoYQShZoTBDFfzoeDU5uf_X8_ALNfozv.aw3[..]; HttpOnly; Path=/; SameSite=Lax
+ session=.eJyVj0FPxCAUhP8L560pXUqhNzXezKqbqAdjCIXHltgFFqira_zvdlebmHjyON_LzJv5QHLMvUh-jApQiwav5IAWJ3r4i1WKRmT_Am6CROFa07o2YDpCSKcZLQ03VU2ZqTsCuCLAmcaTL0DcJtQ-IS1T33kZdRtB6ukCTgdvXZ51b1P28X2WCXK2bpNmncFJl7cyfIPnn2gBwasetRWewWj1VJFVtVRsWRXSUFqQsiFFp7EuNGVlSSrSYUOn1OiH48pXC3uIp68pWe_EKWP9cI93b2EtiovNzeNypYfrcXclzy85dTasVnvl727xgZiw_2VNWcYMWsiMWtxwWjaMc37GmoYQShZoTBDFfzoeDU5uf_X8_ALNfozv.aw4A8w.bn3cH2Kn4NYHo9J5KQoXbLn3V9M; HttpOnly; Path=/; SameSite=Lax
```

at body, line 23, column 97, char 1404: expected "…lMTI0ZTk4ZDEi.aw⟨3⟩", got "…lMTI0ZTk4ZDEi.aw⟨4⟩A8w.jxutMFdzZol4…"

body:

```diff
  ⋮
      <link href="/static/css/hookwise-console.css?v=5eb33b94e179" rel="stylesheet">
      <meta name="hookwise-logo-url" content="/static/img/logo.png?v=6bac096cb166">
      <meta name="hookwise-ticket-url-template" content="http://127.0.0.1:38923/v4_6_release/services/system_io/Service/fv_sr100_request.rails?service_recid={ticket_id}">
-     <meta name="csrf-token" content="IjRjMTVkNjU1ZmVmYjQ0NGJkODYwZjlmMjU2OGY1YjRlMTI0ZTk4ZDEi.aw3[..]">
+     <meta name="csrf-token" content="IjRjMTVkNjU1ZmVmYjQ0NGJkODYwZjlmMjU2OGY1YjRlMTI0ZTk4ZDEi.aw4A8w.jxutMFdzZol4u9yR9cseM5ZUxZw">
      <meta name="hw-account" content="[..]">
      
      <meta name="hw-perms" content="dashboard:read endpoint:read history:read settings:read tenantmap:read">
  ⋮
  </head>
  
  <body class="" hx-boost="true"
-     hx-headers='{"X-CSRFToken": "IjRjMTVkNjU1ZmVmYjQ0NGJkODYwZjlmMjU2OGY1YjRlMTI0ZTk4ZDEi.aw3[..]"}'>
+     hx-headers='{"X-CSRFToken": "IjRjMTVkNjU1ZmVmYjQ0NGJkODYwZjlmMjU2OGY1YjRlMTI0ZTk4ZDEi.aw4A8w.jxutMFdzZol4u9yR9cseM5ZUxZw"}'>
      
      
  <svg xmlns="http://www.w3.org/2000/svg" class="hw-sprite" aria-hidden="true" focusable="false">
  ⋮
                  </a>
                  
                  <form action="/logout" method="POST" hx-boost="false" style="display: contents">
-                     <input type="hidden" name="csrf_token" value="IjRjMTVkNjU1ZmVmYjQ0NGJkODYwZjlmMjU2OGY1YjRlMTI0ZTk4ZDEi.aw3[..]">
+                     <input type="hidden" name="csrf_token" value="IjRjMTVkNjU1ZmVmYjQ0NGJkODYwZjlmMjU2OGY1YjRlMTI0ZTk4ZDEi.aw4A8w.jxutMFdzZol4u9yR9cseM5ZUxZw">
                      <button type="submit" class="nav-link nav-logout">
                          
  <svg class="nav-icon" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true" focusable="false">
  ⋮
```

### 603-fwd-list-operator

Arguments: `GET /customer-webhooks`

at header set-cookie, line 1, column 453, char 452: expected "…wZ_U-vwCrDrzL.aw⟨3⟩", got "…wZ_U-vwCrDrzL.aw⟨4⟩A8w.cBrVhy5ygfam…"

header set-cookie:

```diff
- session=.eJyVkU9PwzAMxb9LzytKaZv-uXGAgrggDTZNCFVu4tBqXVMSt9NAfHeyQsXETtzyfvKzn50PDwaqS6sHI9DLvVYLaL3FRN_PsbBGlaS32DmYZplkIgMRCs5QVVGYhVIlikPEKwVchUJmgeTO16PZWS9_dn1lQ7lBkI5KsHWlwcgZYCd73XSUgxF1M-Ip-ltCaOlU701DR0PdWNLmMNf_SjIHpy0K93RyxGmjWWuCyW6RqOle7ewn7KCjHfTn4Hviy892JfZa1F5-GcxgaKS7EuMxBCqWPk_D2I8YQz9jUvmViqswqlQgo9i1Nbo9HnqwaKYU1ja6K6cOxV3R7rfrR0wLfour0VxtlsUG7pfVKnl6eGPjDV37fB3HiT2xWgJDKEsgLw-SjLPE_Vd2kQQsjXmymCaV_0l4NHSwO6bUbkFwZ_U-vwCrDrzL.aw3[..]; HttpOnly; Path=/; SameSite=Lax
+ session=.eJyVkU9PwzAMxb9LzytKaZv-uXGAgrggDTZNCFVu4tBqXVMSt9NAfHeyQsXETtzyfvKzn50PDwaqS6sHI9DLvVYLaL3FRN_PsbBGlaS32DmYZplkIgMRCs5QVVGYhVIlikPEKwVchUJmgeTO16PZWS9_dn1lQ7lBkI5KsHWlwcgZYCd73XSUgxF1M-Ip-ltCaOlU701DR0PdWNLmMNf_SjIHpy0K93RyxGmjWWuCyW6RqOle7ewn7KCjHfTn4Hviy892JfZa1F5-GcxgaKS7EuMxBCqWPk_D2I8YQz9jUvmViqswqlQgo9i1Nbo9HnqwaKYU1ja6K6cOxV3R7rfrR0wLfour0VxtlsUG7pfVKnl6eGPjDV37fB3HiT2xWgJDKEsgLw-SjLPE_Vd2kQQsjXmymCaV_0l4NHSwO6bUbkFwZ_U-vwCrDrzL.aw4A8w.cBrVhy5ygfamQuXVNeYrA_ImjjI; HttpOnly; Path=/; SameSite=Lax
```

at body, line 23, column 97, char 1404: expected "…2ZjNjZDkxZDYi.aw⟨3⟩", got "…2ZjNjZDkxZDYi.aw⟨4⟩A8w.BgscywL1Updx…"

body:

```diff
  ⋮
      <link href="/static/css/hookwise-console.css?v=5eb33b94e179" rel="stylesheet">
      <meta name="hookwise-logo-url" content="/static/img/logo.png?v=6bac096cb166">
      <meta name="hookwise-ticket-url-template" content="http://127.0.0.1:38923/v4_6_release/services/system_io/Service/fv_sr100_request.rails?service_recid={ticket_id}">
-     <meta name="csrf-token" content="Ijg5OWQwYzlhYzNjNjBlZmI0MzkzZGY3ZjZhNDZiZmE2ZjNjZDkxZDYi.aw3[..]">
+     <meta name="csrf-token" content="Ijg5OWQwYzlhYzNjNjBlZmI0MzkzZGY3ZjZhNDZiZmE2ZjNjZDkxZDYi.aw4A8w.BgscywL1UpdxCC7rWoyzgDqZSRs">
      <meta name="hw-account" content="[..]">
      
      <meta name="hw-perms" content="audit:read dashboard:read endpoint:archive endpoint:read endpoint:test endpoint:write history:read history:retry secret:reveal secret:rotate settings:read tenantmap:read tenantmap:write">
  ⋮
  </head>
  
  <body class="" hx-boost="true"
-     hx-headers='{"X-CSRFToken": "Ijg5OWQwYzlhYzNjNjBlZmI0MzkzZGY3ZjZhNDZiZmE2ZjNjZDkxZDYi.aw3[..]"}'>
+     hx-headers='{"X-CSRFToken": "Ijg5OWQwYzlhYzNjNjBlZmI0MzkzZGY3ZjZhNDZiZmE2ZjNjZDkxZDYi.aw4A8w.BgscywL1UpdxCC7rWoyzgDqZSRs"}'>
      
      
  <svg xmlns="http://www.w3.org/2000/svg" class="hw-sprite" aria-hidden="true" focusable="false">
  ⋮
                  </a>
                  
                  <form action="/logout" method="POST" hx-boost="false" style="display: contents">
-                     <input type="hidden" name="csrf_token" value="Ijg5OWQwYzlhYzNjNjBlZmI0MzkzZGY3ZjZhNDZiZmE2ZjNjZDkxZDYi.aw3[..]">
+                     <input type="hidden" name="csrf_token" value="Ijg5OWQwYzlhYzNjNjBlZmI0MzkzZGY3ZjZhNDZiZmE2ZjNjZDkxZDYi.aw4A8w.BgscywL1UpdxCC7rWoyzgDqZSRs">
                      <button type="submit" class="nav-link nav-logout">
                          
  <svg class="nav-icon" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true" focusable="false">
  ⋮
            
            <a class="btn btn-sm btn-outline-primary" href="/customer-webhooks/cwh-restored-0001/edit">Bearbeiten</a>
            <form method="post" action="/customer-webhooks/cwh-restored-0001/toggle" hx-boost="false">
-             <input type="hidden" name="csrf_token" value="Ijg5OWQwYzlhYzNjNjBlZmI0MzkzZGY3ZjZhNDZiZmE2ZjNjZDkxZDYi.aw3[..]">
+             <input type="hidden" name="csrf_token" value="Ijg5OWQwYzlhYzNjNjBlZmI0MzkzZGY3ZjZhNDZiZmE2ZjNjZDkxZDYi.aw4A8w.BgscywL1UpdxCC7rWoyzgDqZSRs">
              <button class="btn btn-sm btn-outline-secondary" type="submit">Pausieren</button>
            </form>
            <a class="btn btn-sm btn-outline-secondary" href="/customer-webhooks/cwh-restored-0001/deliveries">Zustellungen</a>
  ⋮
            
            <a class="btn btn-sm btn-outline-primary" href="/customer-webhooks/cwh-bravo-0001/edit">Bearbeiten</a>
            <form method="post" action="/customer-webhooks/cwh-bravo-0001/toggle" hx-boost="false">
-             <input type="hidden" name="csrf_token" value="Ijg5OWQwYzlhYzNjNjBlZmI0MzkzZGY3ZjZhNDZiZmE2ZjNjZDkxZDYi.aw3[..]">
+             <input type="hidden" name="csrf_token" value="Ijg5OWQwYzlhYzNjNjBlZmI0MzkzZGY3ZjZhNDZiZmE2ZjNjZDkxZDYi.aw4A8w.BgscywL1UpdxCC7rWoyzgDqZSRs">
              <button class="btn btn-sm btn-outline-secondary" type="submit">Aktivieren</button>
            </form>
            <a class="btn btn-sm btn-outline-secondary" href="/customer-webhooks/cwh-bravo-0001/deliveries">Zustellungen</a>
  ⋮
            
            <a class="btn btn-sm btn-outline-primary" href="/customer-webhooks/[..]/edit">Bearbeiten</a>
            <form method="post" action="/customer-webhooks/[..]/toggle" hx-boost="false">
-             <input type="hidden" name="csrf_token" value="Ijg5OWQwYzlhYzNjNjBlZmI0MzkzZGY3ZjZhNDZiZmE2ZjNjZDkxZDYi.aw3[..]">
+             <input type="hidden" name="csrf_token" value="Ijg5OWQwYzlhYzNjNjBlZmI0MzkzZGY3ZjZhNDZiZmE2ZjNjZDkxZDYi.aw4A8w.BgscywL1UpdxCC7rWoyzgDqZSRs">
              <button class="btn btn-sm btn-outline-secondary" type="submit">Pausieren</button>
            </form>
            <a class="btn btn-sm btn-outline-secondary" href="/customer-webhooks/[..]/deliveries">Zustellungen</a>
  ⋮
            
            <a class="btn btn-sm btn-outline-primary" href="/customer-webhooks/[..]/edit">Bearbeiten</a>
            <form method="post" action="/customer-webhooks/[..]/toggle" hx-boost="false">
-             <input type="hidden" name="csrf_token" value="Ijg5OWQwYzlhYzNjNjBlZmI0MzkzZGY3ZjZhNDZiZmE2ZjNjZDkxZDYi.aw3[..]">
+             <input type="hidden" name="csrf_token" value="Ijg5OWQwYzlhYzNjNjBlZmI0MzkzZGY3ZjZhNDZiZmE2ZjNjZDkxZDYi.aw4A8w.BgscywL1UpdxCC7rWoyzgDqZSRs">
              <button class="btn btn-sm btn-outline-secondary" type="submit">Pausieren</button>
            </form>
            <a class="btn btn-sm btn-outline-secondary" href="/customer-webhooks/[..]/deliveries">Zustellungen</a>
  ⋮
            
            <a class="btn btn-sm btn-outline-primary" href="/customer-webhooks/[..]/edit">Bearbeiten</a>
            <form method="post" action="/customer-webhooks/[..]/toggle" hx-boost="false">
-             <input type="hidden" name="csrf_token" value="Ijg5OWQwYzlhYzNjNjBlZmI0MzkzZGY3ZjZhNDZiZmE2ZjNjZDkxZDYi.aw3[..]">
+             <input type="hidden" name="csrf_token" value="Ijg5OWQwYzlhYzNjNjBlZmI0MzkzZGY3ZjZhNDZiZmE2ZjNjZDkxZDYi.aw4A8w.BgscywL1UpdxCC7rWoyzgDqZSRs">
              <button class="btn btn-sm btn-outline-secondary" type="submit">Pausieren</button>
            </form>
            <a class="btn btn-sm btn-outline-secondary" href="/customer-webhooks/[..]/deliveries">Zustellungen</a>
  ⋮
            
            <a class="btn btn-sm btn-outline-primary" href="/customer-webhooks/[..]/edit">Bearbeiten</a>
            <form method="post" action="/customer-webhooks/[..]/toggle" hx-boost="false">
-             <input type="hidden" name="csrf_token" value="Ijg5OWQwYzlhYzNjNjBlZmI0MzkzZGY3ZjZhNDZiZmE2ZjNjZDkxZDYi.aw3[..]">
+             <input type="hidden" name="csrf_token" value="Ijg5OWQwYzlhYzNjNjBlZmI0MzkzZGY3ZjZhNDZiZmE2ZjNjZDkxZDYi.aw4A8w.BgscywL1UpdxCC7rWoyzgDqZSRs">
              <button class="btn btn-sm btn-outline-secondary" type="submit">Aktivieren</button>
            </form>
            <a class="btn btn-sm btn-outline-secondary" href="/customer-webhooks/[..]/deliveries">Zustellungen</a>
  ⋮
            
            <a class="btn btn-sm btn-outline-primary" href="/customer-webhooks/[..]/edit">Bearbeiten</a>
            <form method="post" action="/customer-webhooks/[..]/toggle" hx-boost="false">
-             <input type="hidden" name="csrf_token" value="Ijg5OWQwYzlhYzNjNjBlZmI0MzkzZGY3ZjZhNDZiZmE2ZjNjZDkxZDYi.aw3[..]">
+             <input type="hidden" name="csrf_token" value="Ijg5OWQwYzlhYzNjNjBlZmI0MzkzZGY3ZjZhNDZiZmE2ZjNjZDkxZDYi.aw4A8w.BgscywL1UpdxCC7rWoyzgDqZSRs">
              <button class="btn btn-sm btn-outline-secondary" type="submit">Pausieren</button>
            </form>
            <a class="btn btn-sm btn-outline-secondary" href="/customer-webhooks/[..]/deliveries">Zustellungen</a>
  ⋮
```

### 604-fwd-reveal-admin

Arguments: `POST /customer-webhooks/00000000-0000-4000-8000-000000000601/targets/1/reveal`

at header set-cookie, line 1, column 467, char 466: expected "…J-6_PgEvufOhA.aw⟨3⟩", got "…J-6_PgEvufOhA.aw⟨4⟩A9A.vJfaIVDkn9rW…"

header set-cookie:

```diff
- session=.eJyVkUFOwzAQRe-SNUGxm8RJDoBEEaxAlCJkTeNJY5HYkT1tVRB3xw0NLbBiY_k__T-eGb9HsKFWertxNUZV1NkauuhipG9_ce1dI8m-ogmQJbxhwGDFeZEAy9OCKSVYljERzqTmTDRJkfOQG9D1PqqeQ12lqXIIKlAFvl1ZcGoCaNRgtaEKXN3qLZ6j3xZCT-d65zQdAq32ZN2-UtjhD3AscJLk9kF7rMM1yC2OI07aEoxxj0TarP2U_9bTg4QGDPUwTI4TmCwbj67qwcD6W43el-NmJA62bqOKswlstAobRlWXGQDEiqUQp6LJ41Uyg5hnTTpLGyHSMgkFne0OnwSq12bs0HttjRxLLK_md0vg8VDKGy_pqct4DoZli_UsXuT3hcEH9ng9L-a727OoJ3CESgJFFRNlnoiiLMvLjIs0Kb4mkP_p8BAw0J-6_PgEvufOhA.aw3[..]; HttpOnly; Path=/; SameSite=Lax
+ session=.eJyVkUFOwzAQRe-SNUGxm8RJDoBEEaxAlCJkTeNJY5HYkT1tVRB3xw0NLbBiY_k__T-eGb9HsKFWertxNUZV1NkauuhipG9_ce1dI8m-ogmQJbxhwGDFeZEAy9OCKSVYljERzqTmTDRJkfOQG9D1PqqeQ12lqXIIKlAFvl1ZcGoCaNRgtaEKXN3qLZ6j3xZCT-d65zQdAq32ZN2-UtjhD3AscJLk9kF7rMM1yC2OI07aEoxxj0TarP2U_9bTg4QGDPUwTI4TmCwbj67qwcD6W43el-NmJA62bqOKswlstAobRlWXGQDEiqUQp6LJ41Uyg5hnTTpLGyHSMgkFne0OnwSq12bs0HttjRxLLK_md0vg8VDKGy_pqct4DoZli_UsXuT3hcEH9ng9L-a727OoJ3CESgJFFRNlnoiiLMvLjIs0Kb4mkP_p8BAw0J-6_PgEvufOhA.aw4A9A.vJfaIVDkn9rWoTVX_8UsrAymYQQ; HttpOnly; Path=/; SameSite=Lax
```

### 605-fwd-reveal-out-of-range

Arguments: `POST /customer-webhooks/00000000-0000-4000-8000-000000000601/targets/5/reveal`

at header set-cookie, line 1, column 467, char 466: expected "…J-6_PgEvufOhA.aw⟨3⟩", got "…J-6_PgEvufOhA.aw⟨4⟩A9A.vJfaIVDkn9rW…"

header set-cookie:

```diff
- session=.eJyVkUFOwzAQRe-SNUGxm8RJDoBEEaxAlCJkTeNJY5HYkT1tVRB3xw0NLbBiY_k__T-eGb9HsKFWertxNUZV1NkauuhipG9_ce1dI8m-ogmQJbxhwGDFeZEAy9OCKSVYljERzqTmTDRJkfOQG9D1PqqeQ12lqXIIKlAFvl1ZcGoCaNRgtaEKXN3qLZ6j3xZCT-d65zQdAq32ZN2-UtjhD3AscJLk9kF7rMM1yC2OI07aEoxxj0TarP2U_9bTg4QGDPUwTI4TmCwbj67qwcD6W43el-NmJA62bqOKswlstAobRlWXGQDEiqUQp6LJ41Uyg5hnTTpLGyHSMgkFne0OnwSq12bs0HttjRxLLK_md0vg8VDKGy_pqct4DoZli_UsXuT3hcEH9ng9L-a727OoJ3CESgJFFRNlnoiiLMvLjIs0Kb4mkP_p8BAw0J-6_PgEvufOhA.aw3[..]; HttpOnly; Path=/; SameSite=Lax
+ session=.eJyVkUFOwzAQRe-SNUGxm8RJDoBEEaxAlCJkTeNJY5HYkT1tVRB3xw0NLbBiY_k__T-eGb9HsKFWertxNUZV1NkauuhipG9_ce1dI8m-ogmQJbxhwGDFeZEAy9OCKSVYljERzqTmTDRJkfOQG9D1PqqeQ12lqXIIKlAFvl1ZcGoCaNRgtaEKXN3qLZ6j3xZCT-d65zQdAq32ZN2-UtjhD3AscJLk9kF7rMM1yC2OI07aEoxxj0TarP2U_9bTg4QGDPUwTI4TmCwbj67qwcD6W43el-NmJA62bqOKswlstAobRlWXGQDEiqUQp6LJ41Uyg5hnTTpLGyHSMgkFne0OnwSq12bs0HttjRxLLK_md0vg8VDKGy_pqct4DoZli_UsXuT3hcEH9ng9L-a727OoJ3CESgJFFRNlnoiiLMvLjIs0Kb4mkP_p8BAw0J-6_PgEvufOhA.aw4A9A.vJfaIVDkn9rWoTVX_8UsrAymYQQ; HttpOnly; Path=/; SameSite=Lax
```

### 606-fwd-reveal-operator

Arguments: `POST /customer-webhooks/00000000-0000-4000-8000-000000000601/targets/0/reveal`

at header set-cookie, line 1, column 453, char 452: expected "…wZ_U-vwCrDrzL.aw⟨3⟩", got "…wZ_U-vwCrDrzL.aw⟨4⟩A9Q.HQAGOi1c_6g9…"

header set-cookie:

```diff
- session=.eJyVkU9PwzAMxb9LzytKaZv-uXGAgrggDTZNCFVu4tBqXVMSt9NAfHeyQsXETtzyfvKzn50PDwaqS6sHI9DLvVYLaL3FRN_PsbBGlaS32DmYZplkIgMRCs5QVVGYhVIlikPEKwVchUJmgeTO16PZWS9_dn1lQ7lBkI5KsHWlwcgZYCd73XSUgxF1M-Ip-ltCaOlU701DR0PdWNLmMNf_SjIHpy0K93RyxGmjWWuCyW6RqOle7ewn7KCjHfTn4Hviy892JfZa1F5-GcxgaKS7EuMxBCqWPk_D2I8YQz9jUvmViqswqlQgo9i1Nbo9HnqwaKYU1ja6K6cOxV3R7rfrR0wLfour0VxtlsUG7pfVKnl6eGPjDV37fB3HiT2xWgJDKEsgLw-SjLPE_Vd2kQQsjXmymCaV_0l4NHSwO6bUbkFwZ_U-vwCrDrzL.aw3[..]; HttpOnly; Path=/; SameSite=Lax
+ session=.eJyVkU9PwzAMxb9LzytKaZv-uXGAgrggDTZNCFVu4tBqXVMSt9NAfHeyQsXETtzyfvKzn50PDwaqS6sHI9DLvVYLaL3FRN_PsbBGlaS32DmYZplkIgMRCs5QVVGYhVIlikPEKwVchUJmgeTO16PZWS9_dn1lQ7lBkI5KsHWlwcgZYCd73XSUgxF1M-Ip-ltCaOlU701DR0PdWNLmMNf_SjIHpy0K93RyxGmjWWuCyW6RqOle7ewn7KCjHfTn4Hviy892JfZa1F5-GcxgaKS7EuMxBCqWPk_D2I8YQz9jUvmViqswqlQgo9i1Nbo9HnqwaKYU1ja6K6cOxV3R7rfrR0wLfour0VxtlsUG7pfVKnl6eGPjDV37fB3HiT2xWgJDKEsgLw-SjLPE_Vd2kQQsjXmymCaV_0l4NHSwO6bUbkFwZ_U-vwCrDrzL.aw4A9Q.HQAGOi1c_6g9henEtPoviadVvgA; HttpOnly; Path=/; SameSite=Lax
```

### 607-fwd-reveal-viewer

Arguments: `POST /customer-webhooks/00000000-0000-4000-8000-000000000601/targets/0/reveal`

at header set-cookie, line 1, column 389, char 388: expected "…uf_X8_ALNfozv.aw⟨3⟩", got "…uf_X8_ALNfozv.aw⟨4⟩A9Q.kFjl9242xGQp…"

header set-cookie:

```diff
- session=.eJyVj0FPxCAUhP8L560pXUqhNzXezKqbqAdjCIXHltgFFqira_zvdlebmHjyON_LzJv5QHLMvUh-jApQiwav5IAWJ3r4i1WKRmT_Am6CROFa07o2YDpCSKcZLQ03VU2ZqTsCuCLAmcaTL0DcJtQ-IS1T33kZdRtB6ukCTgdvXZ51b1P28X2WCXK2bpNmncFJl7cyfIPnn2gBwasetRWewWj1VJFVtVRsWRXSUFqQsiFFp7EuNGVlSSrSYUOn1OiH48pXC3uIp68pWe_EKWP9cI93b2EtiovNzeNypYfrcXclzy85dTasVnvl727xgZiw_2VNWcYMWsiMWtxwWjaMc37GmoYQShZoTBDFfzoeDU5uf_X8_ALNfozv.aw3[..]; HttpOnly; Path=/; SameSite=Lax
+ session=.eJyVj0FPxCAUhP8L560pXUqhNzXezKqbqAdjCIXHltgFFqira_zvdlebmHjyON_LzJv5QHLMvUh-jApQiwav5IAWJ3r4i1WKRmT_Am6CROFa07o2YDpCSKcZLQ03VU2ZqTsCuCLAmcaTL0DcJtQ-IS1T33kZdRtB6ukCTgdvXZ51b1P28X2WCXK2bpNmncFJl7cyfIPnn2gBwasetRWewWj1VJFVtVRsWRXSUFqQsiFFp7EuNGVlSSrSYUOn1OiH48pXC3uIp68pWe_EKWP9cI93b2EtiovNzeNypYfrcXclzy85dTasVnvl727xgZiw_2VNWcYMWsiMWtxwWjaMc37GmoYQShZoTBDFfzoeDU5uf_X8_ALNfozv.aw4A9Q.kFjl9242xGQpl8z0b_FCCMzJjx4; HttpOnly; Path=/; SameSite=Lax
```

### 609-fwd-reveal-missing

Arguments: `POST /customer-webhooks/00000000-0000-4000-8000-000000000699/targets/0/reveal`

at header set-cookie, line 1, column 467, char 466: expected "…J-6_PgEvufOhA.aw⟨3⟩", got "…J-6_PgEvufOhA.aw⟨4⟩A9g.PywInvJlmZg0…"

header set-cookie:

```diff
- session=.eJyVkUFOwzAQRe-SNUGxm8RJDoBEEaxAlCJkTeNJY5HYkT1tVRB3xw0NLbBiY_k__T-eGb9HsKFWertxNUZV1NkauuhipG9_ce1dI8m-ogmQJbxhwGDFeZEAy9OCKSVYljERzqTmTDRJkfOQG9D1PqqeQ12lqXIIKlAFvl1ZcGoCaNRgtaEKXN3qLZ6j3xZCT-d65zQdAq32ZN2-UtjhD3AscJLk9kF7rMM1yC2OI07aEoxxj0TarP2U_9bTg4QGDPUwTI4TmCwbj67qwcD6W43el-NmJA62bqOKswlstAobRlWXGQDEiqUQp6LJ41Uyg5hnTTpLGyHSMgkFne0OnwSq12bs0HttjRxLLK_md0vg8VDKGy_pqct4DoZli_UsXuT3hcEH9ng9L-a727OoJ3CESgJFFRNlnoiiLMvLjIs0Kb4mkP_p8BAw0J-6_PgEvufOhA.aw3[..]; HttpOnly; Path=/; SameSite=Lax
+ session=.eJyVkUFOwzAQRe-SNUGxm8RJDoBEEaxAlCJkTeNJY5HYkT1tVRB3xw0NLbBiY_k__T-eGb9HsKFWertxNUZV1NkauuhipG9_ce1dI8m-ogmQJbxhwGDFeZEAy9OCKSVYljERzqTmTDRJkfOQG9D1PqqeQ12lqXIIKlAFvl1ZcGoCaNRgtaEKXN3qLZ6j3xZCT-d65zQdAq32ZN2-UtjhD3AscJLk9kF7rMM1yC2OI07aEoxxj0TarP2U_9bTg4QGDPUwTI4TmCwbj67qwcD6W43el-NmJA62bqOKswlstAobRlWXGQDEiqUQp6LJ41Uyg5hnTTpLGyHSMgkFne0OnwSq12bs0HttjRxLLK_md0vg8VDKGy_pqct4DoZli_UsXuT3hcEH9ng9L-a727OoJ3CESgJFFRNlnoiiLMvLjIs0Kb4mkP_p8BAw0J-6_PgEvufOhA.aw4A9g.PywInvJlmZg0tIhxZ6LBSa30frM; HttpOnly; Path=/; SameSite=Lax
```

at body, line 23, column 97, char 1402: expected "…jMjE3ZjA4NjIi.aw⟨3⟩", got "…jMjE3ZjA4NjIi.aw⟨4⟩A9g.euNud0Brdm-0…"

body:

```diff
  ⋮
      <link href="/static/css/hookwise-console.css?v=5eb33b94e179" rel="stylesheet">
      <meta name="hookwise-logo-url" content="/static/img/logo.png?v=6bac096cb166">
      <meta name="hookwise-ticket-url-template" content="http://127.0.0.1:38923/v4_6_release/services/system_io/Service/fv_sr100_request.rails?service_recid={ticket_id}">
-     <meta name="csrf-token" content="IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw3[..]">
+     <meta name="csrf-token" content="IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw4A9g.euNud0Brdm-0P2btzhbF9914ICc">
      <meta name="hw-account" content="[..]">
      
      <meta name="hw-perms" content="audit:read dashboard:read endpoint:archive endpoint:read endpoint:test endpoint:write history:delete history:read history:retry secret:reveal secret:rotate settings:read settings:write tenantmap:read tenantmap:write user:manage user:read">
  ⋮
  </head>
  
  <body class="" hx-boost="true"
-     hx-headers='{"X-CSRFToken": "IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw3[..]"}'>
+     hx-headers='{"X-CSRFToken": "IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw4A9g.euNud0Brdm-0P2btzhbF9914ICc"}'>
      
      
  <svg xmlns="http://www.w3.org/2000/svg" class="hw-sprite" aria-hidden="true" focusable="false">
  ⋮
                  </a>
                  
                  <form action="/logout" method="POST" hx-boost="false" style="display: contents">
-                     <input type="hidden" name="csrf_token" value="IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw3[..]">
+                     <input type="hidden" name="csrf_token" value="IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw4A9g.euNud0Brdm-0P2btzhbF9914ICc">
                      <button type="submit" class="nav-link nav-logout">
                          
  <svg class="nav-icon" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true" focusable="false">
  ⋮
```

### 610-fwd-deliveries-admin

Arguments: `GET /customer-webhooks/00000000-0000-4000-8000-000000000601/deliveries`

at header set-cookie, line 1, column 467, char 466: expected "…J-6_PgEvufOhA.aw⟨3⟩", got "…J-6_PgEvufOhA.aw⟨4⟩A9g.PywInvJlmZg0…"

header set-cookie:

```diff
- session=.eJyVkUFOwzAQRe-SNUGxm8RJDoBEEaxAlCJkTeNJY5HYkT1tVRB3xw0NLbBiY_k__T-eGb9HsKFWertxNUZV1NkauuhipG9_ce1dI8m-ogmQJbxhwGDFeZEAy9OCKSVYljERzqTmTDRJkfOQG9D1PqqeQ12lqXIIKlAFvl1ZcGoCaNRgtaEKXN3qLZ6j3xZCT-d65zQdAq32ZN2-UtjhD3AscJLk9kF7rMM1yC2OI07aEoxxj0TarP2U_9bTg4QGDPUwTI4TmCwbj67qwcD6W43el-NmJA62bqOKswlstAobRlWXGQDEiqUQp6LJ41Uyg5hnTTpLGyHSMgkFne0OnwSq12bs0HttjRxLLK_md0vg8VDKGy_pqct4DoZli_UsXuT3hcEH9ng9L-a727OoJ3CESgJFFRNlnoiiLMvLjIs0Kb4mkP_p8BAw0J-6_PgEvufOhA.aw3[..]; HttpOnly; Path=/; SameSite=Lax
+ session=.eJyVkUFOwzAQRe-SNUGxm8RJDoBEEaxAlCJkTeNJY5HYkT1tVRB3xw0NLbBiY_k__T-eGb9HsKFWertxNUZV1NkauuhipG9_ce1dI8m-ogmQJbxhwGDFeZEAy9OCKSVYljERzqTmTDRJkfOQG9D1PqqeQ12lqXIIKlAFvl1ZcGoCaNRgtaEKXN3qLZ6j3xZCT-d65zQdAq32ZN2-UtjhD3AscJLk9kF7rMM1yC2OI07aEoxxj0TarP2U_9bTg4QGDPUwTI4TmCwbj67qwcD6W43el-NmJA62bqOKswlstAobRlWXGQDEiqUQp6LJ41Uyg5hnTTpLGyHSMgkFne0OnwSq12bs0HttjRxLLK_md0vg8VDKGy_pqct4DoZli_UsXuT3hcEH9ng9L-a727OoJ3CESgJFFRNlnoiiLMvLjIs0Kb4mkP_p8BAw0J-6_PgEvufOhA.aw4A9g.PywInvJlmZg0tIhxZ6LBSa30frM; HttpOnly; Path=/; SameSite=Lax
```

at body, line 23, column 97, char 1415: expected "…jMjE3ZjA4NjIi.aw⟨3⟩", got "…jMjE3ZjA4NjIi.aw⟨4⟩A9g.euNud0Brdm-0…"

body:

```diff
  ⋮
      <link href="/static/css/hookwise-console.css?v=5eb33b94e179" rel="stylesheet">
      <meta name="hookwise-logo-url" content="/static/img/logo.png?v=6bac096cb166">
      <meta name="hookwise-ticket-url-template" content="http://127.0.0.1:38923/v4_6_release/services/system_io/Service/fv_sr100_request.rails?service_recid={ticket_id}">
-     <meta name="csrf-token" content="IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw3[..]">
+     <meta name="csrf-token" content="IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw4A9g.euNud0Brdm-0P2btzhbF9914ICc">
      <meta name="hw-account" content="[..]">
      
      <meta name="hw-perms" content="audit:read dashboard:read endpoint:archive endpoint:read endpoint:test endpoint:write history:delete history:read history:retry secret:reveal secret:rotate settings:read settings:write tenantmap:read tenantmap:write user:manage user:read">
  ⋮
  </head>
  
  <body class="" hx-boost="true"
-     hx-headers='{"X-CSRFToken": "IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw3[..]"}'>
+     hx-headers='{"X-CSRFToken": "IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw4A9g.euNud0Brdm-0P2btzhbF9914ICc"}'>
      
      
  <svg xmlns="http://www.w3.org/2000/svg" class="hw-sprite" aria-hidden="true" focusable="false">
  ⋮
                  </a>
                  
                  <form action="/logout" method="POST" hx-boost="false" style="display: contents">
-                     <input type="hidden" name="csrf_token" value="IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw3[..]">
+                     <input type="hidden" name="csrf_token" value="IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw4A9g.euNud0Brdm-0P2btzhbF9914ICc">
                      <button type="submit" class="nav-link nav-logout">
                          
  <svg class="nav-icon" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true" focusable="false">
  ⋮
  <div class="glass-card p-4">
    
    <form method="post" action="/customer-webhooks/[..]/deliveries/clear" class="mb-3" hx-boost="false">
-     <input type="hidden" name="csrf_token" value="IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw3[..]">
+     <input type="hidden" name="csrf_token" value="IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw4A9g.euNud0Brdm-0P2btzhbF9914ICc">
      <button type="submit" class="btn btn-outline-danger btn-sm">Clear completed history</button>
      <span class="text-secondary small ms-2">Pending deliveries are kept. Cleared alerts may be forwarded again.</span>
    </form>
  ⋮
```

### 611-fwd-deliveries-page2

Arguments: `GET '/customer-webhooks/00000000-0000-4000-8000-000000000601/deliveries?page=2'`

at header set-cookie, line 1, column 389, char 388: expected "…uf_X8_ALNfozv.aw⟨3⟩", got "…uf_X8_ALNfozv.aw⟨4⟩A9w.8vKUcbZvqm3l…"

header set-cookie:

```diff
- session=.eJyVj0FPxCAUhP8L560pXUqhNzXezKqbqAdjCIXHltgFFqira_zvdlebmHjyON_LzJv5QHLMvUh-jApQiwav5IAWJ3r4i1WKRmT_Am6CROFa07o2YDpCSKcZLQ03VU2ZqTsCuCLAmcaTL0DcJtQ-IS1T33kZdRtB6ukCTgdvXZ51b1P28X2WCXK2bpNmncFJl7cyfIPnn2gBwasetRWewWj1VJFVtVRsWRXSUFqQsiFFp7EuNGVlSSrSYUOn1OiH48pXC3uIp68pWe_EKWP9cI93b2EtiovNzeNypYfrcXclzy85dTasVnvl727xgZiw_2VNWcYMWsiMWtxwWjaMc37GmoYQShZoTBDFfzoeDU5uf_X8_ALNfozv.aw3[..]; HttpOnly; Path=/; SameSite=Lax
+ session=.eJyVj0FPxCAUhP8L560pXUqhNzXezKqbqAdjCIXHltgFFqira_zvdlebmHjyON_LzJv5QHLMvUh-jApQiwav5IAWJ3r4i1WKRmT_Am6CROFa07o2YDpCSKcZLQ03VU2ZqTsCuCLAmcaTL0DcJtQ-IS1T33kZdRtB6ukCTgdvXZ51b1P28X2WCXK2bpNmncFJl7cyfIPnn2gBwasetRWewWj1VJFVtVRsWRXSUFqQsiFFp7EuNGVlSSrSYUOn1OiH48pXC3uIp68pWe_EKWP9cI93b2EtiovNzeNypYfrcXclzy85dTasVnvl727xgZiw_2VNWcYMWsiMWtxwWjaMc37GmoYQShZoTBDFfzoeDU5uf_X8_ALNfozv.aw4A9w.8vKUcbZvqm3l7sPHkA2WvjpbhXU; HttpOnly; Path=/; SameSite=Lax
```

at body, line 23, column 97, char 1415: expected "…lMTI0ZTk4ZDEi.aw⟨3⟩", got "…lMTI0ZTk4ZDEi.aw⟨4⟩A9w._qvr7FzeMa-1…"

body:

```diff
  ⋮
      <link href="/static/css/hookwise-console.css?v=5eb33b94e179" rel="stylesheet">
      <meta name="hookwise-logo-url" content="/static/img/logo.png?v=6bac096cb166">
      <meta name="hookwise-ticket-url-template" content="http://127.0.0.1:38923/v4_6_release/services/system_io/Service/fv_sr100_request.rails?service_recid={ticket_id}">
-     <meta name="csrf-token" content="IjRjMTVkNjU1ZmVmYjQ0NGJkODYwZjlmMjU2OGY1YjRlMTI0ZTk4ZDEi.aw3[..]">
+     <meta name="csrf-token" content="IjRjMTVkNjU1ZmVmYjQ0NGJkODYwZjlmMjU2OGY1YjRlMTI0ZTk4ZDEi.aw4A9w._qvr7FzeMa-1yhmUcwzYSmO-Lxs">
      <meta name="hw-account" content="[..]">
      
      <meta name="hw-perms" content="dashboard:read endpoint:read history:read settings:read tenantmap:read">
  ⋮
  </head>
  
  <body class="" hx-boost="true"
-     hx-headers='{"X-CSRFToken": "IjRjMTVkNjU1ZmVmYjQ0NGJkODYwZjlmMjU2OGY1YjRlMTI0ZTk4ZDEi.aw3[..]"}'>
+     hx-headers='{"X-CSRFToken": "IjRjMTVkNjU1ZmVmYjQ0NGJkODYwZjlmMjU2OGY1YjRlMTI0ZTk4ZDEi.aw4A9w._qvr7FzeMa-1yhmUcwzYSmO-Lxs"}'>
      
      
  <svg xmlns="http://www.w3.org/2000/svg" class="hw-sprite" aria-hidden="true" focusable="false">
  ⋮
                  </a>
                  
                  <form action="/logout" method="POST" hx-boost="false" style="display: contents">
-                     <input type="hidden" name="csrf_token" value="IjRjMTVkNjU1ZmVmYjQ0NGJkODYwZjlmMjU2OGY1YjRlMTI0ZTk4ZDEi.aw3[..]">
+                     <input type="hidden" name="csrf_token" value="IjRjMTVkNjU1ZmVmYjQ0NGJkODYwZjlmMjU2OGY1YjRlMTI0ZTk4ZDEi.aw4A9w._qvr7FzeMa-1yhmUcwzYSmO-Lxs">
                      <button type="submit" class="nav-link nav-logout">
                          
  <svg class="nav-icon" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true" focusable="false">
  ⋮
```

### 612-fwd-deliveries-bad-page

Arguments: `GET '/customer-webhooks/00000000-0000-4000-8000-000000000601/deliveries?page=abc'`

at header set-cookie, line 1, column 453, char 452: expected "…wZ_U-vwCrDrzL.aw⟨3⟩", got "…wZ_U-vwCrDrzL.aw⟨4⟩A9w.C-FhmvjfgYa6…"

header set-cookie:

```diff
- session=.eJyVkU9PwzAMxb9LzytKaZv-uXGAgrggDTZNCFVu4tBqXVMSt9NAfHeyQsXETtzyfvKzn50PDwaqS6sHI9DLvVYLaL3FRN_PsbBGlaS32DmYZplkIgMRCs5QVVGYhVIlikPEKwVchUJmgeTO16PZWS9_dn1lQ7lBkI5KsHWlwcgZYCd73XSUgxF1M-Ip-ltCaOlU701DR0PdWNLmMNf_SjIHpy0K93RyxGmjWWuCyW6RqOle7ewn7KCjHfTn4Hviy892JfZa1F5-GcxgaKS7EuMxBCqWPk_D2I8YQz9jUvmViqswqlQgo9i1Nbo9HnqwaKYU1ja6K6cOxV3R7rfrR0wLfour0VxtlsUG7pfVKnl6eGPjDV37fB3HiT2xWgJDKEsgLw-SjLPE_Vd2kQQsjXmymCaV_0l4NHSwO6bUbkFwZ_U-vwCrDrzL.aw3[..]; HttpOnly; Path=/; SameSite=Lax
+ session=.eJyVkU9PwzAMxb9LzytKaZv-uXGAgrggDTZNCFVu4tBqXVMSt9NAfHeyQsXETtzyfvKzn50PDwaqS6sHI9DLvVYLaL3FRN_PsbBGlaS32DmYZplkIgMRCs5QVVGYhVIlikPEKwVchUJmgeTO16PZWS9_dn1lQ7lBkI5KsHWlwcgZYCd73XSUgxF1M-Ip-ltCaOlU701DR0PdWNLmMNf_SjIHpy0K93RyxGmjWWuCyW6RqOle7ewn7KCjHfTn4Hviy892JfZa1F5-GcxgaKS7EuMxBCqWPk_D2I8YQz9jUvmViqswqlQgo9i1Nbo9HnqwaKYU1ja6K6cOxV3R7rfrR0wLfour0VxtlsUG7pfVKnl6eGPjDV37fB3HiT2xWgJDKEsgLw-SjLPE_Vd2kQQsjXmymCaV_0l4NHSwO6bUbkFwZ_U-vwCrDrzL.aw4A9w.C-FhmvjfgYa6_RFBFVDbshzdNc8; HttpOnly; Path=/; SameSite=Lax
```

at body, line 23, column 97, char 1415: expected "…2ZjNjZDkxZDYi.aw⟨3⟩", got "…2ZjNjZDkxZDYi.aw⟨4⟩A9w.3prw0rkcvmuM…"

body:

```diff
  ⋮
      <link href="/static/css/hookwise-console.css?v=5eb33b94e179" rel="stylesheet">
      <meta name="hookwise-logo-url" content="/static/img/logo.png?v=6bac096cb166">
      <meta name="hookwise-ticket-url-template" content="http://127.0.0.1:38923/v4_6_release/services/system_io/Service/fv_sr100_request.rails?service_recid={ticket_id}">
-     <meta name="csrf-token" content="Ijg5OWQwYzlhYzNjNjBlZmI0MzkzZGY3ZjZhNDZiZmE2ZjNjZDkxZDYi.aw3[..]">
+     <meta name="csrf-token" content="Ijg5OWQwYzlhYzNjNjBlZmI0MzkzZGY3ZjZhNDZiZmE2ZjNjZDkxZDYi.aw4A9w.3prw0rkcvmuM1hvA380JEpRh4sI">
      <meta name="hw-account" content="[..]">
      
      <meta name="hw-perms" content="audit:read dashboard:read endpoint:archive endpoint:read endpoint:test endpoint:write history:read history:retry secret:reveal secret:rotate settings:read tenantmap:read tenantmap:write">
  ⋮
  </head>
  
  <body class="" hx-boost="true"
-     hx-headers='{"X-CSRFToken": "Ijg5OWQwYzlhYzNjNjBlZmI0MzkzZGY3ZjZhNDZiZmE2ZjNjZDkxZDYi.aw3[..]"}'>
+     hx-headers='{"X-CSRFToken": "Ijg5OWQwYzlhYzNjNjBlZmI0MzkzZGY3ZjZhNDZiZmE2ZjNjZDkxZDYi.aw4A9w.3prw0rkcvmuM1hvA380JEpRh4sI"}'>
      
      
  <svg xmlns="http://www.w3.org/2000/svg" class="hw-sprite" aria-hidden="true" focusable="false">
  ⋮
                  </a>
                  
                  <form action="/logout" method="POST" hx-boost="false" style="display: contents">
-                     <input type="hidden" name="csrf_token" value="Ijg5OWQwYzlhYzNjNjBlZmI0MzkzZGY3ZjZhNDZiZmE2ZjNjZDkxZDYi.aw3[..]">
+                     <input type="hidden" name="csrf_token" value="Ijg5OWQwYzlhYzNjNjBlZmI0MzkzZGY3ZjZhNDZiZmE2ZjNjZDkxZDYi.aw4A9w.3prw0rkcvmuM1hvA380JEpRh4sI">
                      <button type="submit" class="nav-link nav-logout">
                          
  <svg class="nav-icon" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true" focusable="false">
  ⋮
```

### 613-fwd-deliveries-empty

Arguments: `GET '/customer-webhooks/00000000-0000-4000-8000-000000000602/deliveries?page=0'`

at header set-cookie, line 1, column 467, char 466: expected "…J-6_PgEvufOhA.aw⟨3⟩", got "…J-6_PgEvufOhA.aw⟨4⟩A9w.w20FBkau4uCm…"

header set-cookie:

```diff
- session=.eJyVkUFOwzAQRe-SNUGxm8RJDoBEEaxAlCJkTeNJY5HYkT1tVRB3xw0NLbBiY_k__T-eGb9HsKFWertxNUZV1NkauuhipG9_ce1dI8m-ogmQJbxhwGDFeZEAy9OCKSVYljERzqTmTDRJkfOQG9D1PqqeQ12lqXIIKlAFvl1ZcGoCaNRgtaEKXN3qLZ6j3xZCT-d65zQdAq32ZN2-UtjhD3AscJLk9kF7rMM1yC2OI07aEoxxj0TarP2U_9bTg4QGDPUwTI4TmCwbj67qwcD6W43el-NmJA62bqOKswlstAobRlWXGQDEiqUQp6LJ41Uyg5hnTTpLGyHSMgkFne0OnwSq12bs0HttjRxLLK_md0vg8VDKGy_pqct4DoZli_UsXuT3hcEH9ng9L-a727OoJ3CESgJFFRNlnoiiLMvLjIs0Kb4mkP_p8BAw0J-6_PgEvufOhA.aw3[..]; HttpOnly; Path=/; SameSite=Lax
+ session=.eJyVkUFOwzAQRe-SNUGxm8RJDoBEEaxAlCJkTeNJY5HYkT1tVRB3xw0NLbBiY_k__T-eGb9HsKFWertxNUZV1NkauuhipG9_ce1dI8m-ogmQJbxhwGDFeZEAy9OCKSVYljERzqTmTDRJkfOQG9D1PqqeQ12lqXIIKlAFvl1ZcGoCaNRgtaEKXN3qLZ6j3xZCT-d65zQdAq32ZN2-UtjhD3AscJLk9kF7rMM1yC2OI07aEoxxj0TarP2U_9bTg4QGDPUwTI4TmCwbj67qwcD6W43el-NmJA62bqOKswlstAobRlWXGQDEiqUQp6LJ41Uyg5hnTTpLGyHSMgkFne0OnwSq12bs0HttjRxLLK_md0vg8VDKGy_pqct4DoZli_UsXuT3hcEH9ng9L-a727OoJ3CESgJFFRNlnoiiLMvLjIs0Kb4mkP_p8BAw0J-6_PgEvufOhA.aw4A9w.w20FBkau4uCmq3ZKfpEmrbkItpE; HttpOnly; Path=/; SameSite=Lax
```

at body, line 23, column 97, char 1415: expected "…jMjE3ZjA4NjIi.aw⟨3⟩", got "…jMjE3ZjA4NjIi.aw⟨4⟩A9w.ecBopV9o06Z2…"

body:

```diff
  ⋮
      <link href="/static/css/hookwise-console.css?v=5eb33b94e179" rel="stylesheet">
      <meta name="hookwise-logo-url" content="/static/img/logo.png?v=6bac096cb166">
      <meta name="hookwise-ticket-url-template" content="http://127.0.0.1:38923/v4_6_release/services/system_io/Service/fv_sr100_request.rails?service_recid={ticket_id}">
-     <meta name="csrf-token" content="IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw3[..]">
+     <meta name="csrf-token" content="IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw4A9w.ecBopV9o06Z2uj8UpKYIthAmjms">
      <meta name="hw-account" content="[..]">
      
      <meta name="hw-perms" content="audit:read dashboard:read endpoint:archive endpoint:read endpoint:test endpoint:write history:delete history:read history:retry secret:reveal secret:rotate settings:read settings:write tenantmap:read tenantmap:write user:manage user:read">
  ⋮
  </head>
  
  <body class="" hx-boost="true"
-     hx-headers='{"X-CSRFToken": "IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw3[..]"}'>
+     hx-headers='{"X-CSRFToken": "IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw4A9w.ecBopV9o06Z2uj8UpKYIthAmjms"}'>
      
      
  <svg xmlns="http://www.w3.org/2000/svg" class="hw-sprite" aria-hidden="true" focusable="false">
  ⋮
                  </a>
                  
                  <form action="/logout" method="POST" hx-boost="false" style="display: contents">
-                     <input type="hidden" name="csrf_token" value="IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw3[..]">
+                     <input type="hidden" name="csrf_token" value="IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw4A9w.ecBopV9o06Z2uj8UpKYIthAmjms">
                      <button type="submit" class="nav-link nav-logout">
                          
  <svg class="nav-icon" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true" focusable="false">
  ⋮
  <div class="glass-card p-4">
    
    <form method="post" action="/customer-webhooks/[..]/deliveries/clear" class="mb-3" hx-boost="false">
-     <input type="hidden" name="csrf_token" value="IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw3[..]">
+     <input type="hidden" name="csrf_token" value="IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw4A9w.ecBopV9o06Z2uj8UpKYIthAmjms">
      <button type="submit" class="btn btn-outline-danger btn-sm">Clear completed history</button>
      <span class="text-secondary small ms-2">Pending deliveries are kept. Cleared alerts may be forwarded again.</span>
    </form>
  ⋮
```

### 614-fwd-deliveries-missing

Arguments: `GET /customer-webhooks/00000000-0000-4000-8000-000000000699/deliveries`

at header set-cookie, line 1, column 467, char 466: expected "…J-6_PgEvufOhA.aw⟨3⟩", got "…J-6_PgEvufOhA.aw⟨4⟩A-A.7LgcaRfm1YQB…"

header set-cookie:

```diff
- session=.eJyVkUFOwzAQRe-SNUGxm8RJDoBEEaxAlCJkTeNJY5HYkT1tVRB3xw0NLbBiY_k__T-eGb9HsKFWertxNUZV1NkauuhipG9_ce1dI8m-ogmQJbxhwGDFeZEAy9OCKSVYljERzqTmTDRJkfOQG9D1PqqeQ12lqXIIKlAFvl1ZcGoCaNRgtaEKXN3qLZ6j3xZCT-d65zQdAq32ZN2-UtjhD3AscJLk9kF7rMM1yC2OI07aEoxxj0TarP2U_9bTg4QGDPUwTI4TmCwbj67qwcD6W43el-NmJA62bqOKswlstAobRlWXGQDEiqUQp6LJ41Uyg5hnTTpLGyHSMgkFne0OnwSq12bs0HttjRxLLK_md0vg8VDKGy_pqct4DoZli_UsXuT3hcEH9ng9L-a727OoJ3CESgJFFRNlnoiiLMvLjIs0Kb4mkP_p8BAw0J-6_PgEvufOhA.aw3[..]; HttpOnly; Path=/; SameSite=Lax
+ session=.eJyVkUFOwzAQRe-SNUGxm8RJDoBEEaxAlCJkTeNJY5HYkT1tVRB3xw0NLbBiY_k__T-eGb9HsKFWertxNUZV1NkauuhipG9_ce1dI8m-ogmQJbxhwGDFeZEAy9OCKSVYljERzqTmTDRJkfOQG9D1PqqeQ12lqXIIKlAFvl1ZcGoCaNRgtaEKXN3qLZ6j3xZCT-d65zQdAq32ZN2-UtjhD3AscJLk9kF7rMM1yC2OI07aEoxxj0TarP2U_9bTg4QGDPUwTI4TmCwbj67qwcD6W43el-NmJA62bqOKswlstAobRlWXGQDEiqUQp6LJ41Uyg5hnTTpLGyHSMgkFne0OnwSq12bs0HttjRxLLK_md0vg8VDKGy_pqct4DoZli_UsXuT3hcEH9ng9L-a727OoJ3CESgJFFRNlnoiiLMvLjIs0Kb4mkP_p8BAw0J-6_PgEvufOhA.aw4A-A.7LgcaRfm1YQB5gYYB3EAog83s_0; HttpOnly; Path=/; SameSite=Lax
```

at body, line 23, column 97, char 1415: expected "…jMjE3ZjA4NjIi.aw⟨3⟩", got "…jMjE3ZjA4NjIi.aw⟨4⟩A-A.d488cw6iamRV…"

body:

```diff
  ⋮
      <link href="/static/css/hookwise-console.css?v=5eb33b94e179" rel="stylesheet">
      <meta name="hookwise-logo-url" content="/static/img/logo.png?v=6bac096cb166">
      <meta name="hookwise-ticket-url-template" content="http://127.0.0.1:38923/v4_6_release/services/system_io/Service/fv_sr100_request.rails?service_recid={ticket_id}">
-     <meta name="csrf-token" content="IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw3[..]">
+     <meta name="csrf-token" content="IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw4A-A.d488cw6iamRVE4dznejDIx5ucRk">
      <meta name="hw-account" content="[..]">
      
      <meta name="hw-perms" content="audit:read dashboard:read endpoint:archive endpoint:read endpoint:test endpoint:write history:delete history:read history:retry secret:reveal secret:rotate settings:read settings:write tenantmap:read tenantmap:write user:manage user:read">
  ⋮
  </head>
  
  <body class="" hx-boost="true"
-     hx-headers='{"X-CSRFToken": "IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw3[..]"}'>
+     hx-headers='{"X-CSRFToken": "IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw4A-A.d488cw6iamRVE4dznejDIx5ucRk"}'>
      
      
  <svg xmlns="http://www.w3.org/2000/svg" class="hw-sprite" aria-hidden="true" focusable="false">
  ⋮
                  </a>
                  
                  <form action="/logout" method="POST" hx-boost="false" style="display: contents">
-                     <input type="hidden" name="csrf_token" value="IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw3[..]">
+                     <input type="hidden" name="csrf_token" value="IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw4A-A.d488cw6iamRVE4dznejDIx5ucRk">
                      <button type="submit" class="nav-link nav-logout">
                          
  <svg class="nav-icon" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true" focusable="false">
  ⋮
```

### 620-fwd-test-form-admin

Arguments: `GET /customer-webhooks/00000000-0000-4000-8000-000000000601/test`

at body, line 23, column 97, char 1406: expected "…jMjE3ZjA4NjIi.aw⟨3⟩", got "…jMjE3ZjA4NjIi.aw⟨4⟩A-Q.OZJsSJjjICAy…"

body:

```diff
  ⋮
      <link href="/static/css/hookwise-console.css?v=5eb33b94e179" rel="stylesheet">
      <meta name="hookwise-logo-url" content="/static/img/logo.png?v=6bac096cb166">
      <meta name="hookwise-ticket-url-template" content="http://127.0.0.1:38923/v4_6_release/services/system_io/Service/fv_sr100_request.rails?service_recid={ticket_id}">
-     <meta name="csrf-token" content="IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw3[..]">
+     <meta name="csrf-token" content="IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw4A-Q.OZJsSJjjICAyUnKAtzeXIyHhOLM">
      <meta name="hw-account" content="[..]">
      
      <meta name="hw-perms" content="audit:read dashboard:read endpoint:archive endpoint:read endpoint:test endpoint:write history:delete history:read history:retry secret:reveal secret:rotate settings:read settings:write tenantmap:read tenantmap:write user:manage user:read">
  ⋮
  </head>
  
  <body class="" hx-boost="true"
-     hx-headers='{"X-CSRFToken": "IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw3[..]"}'>
+     hx-headers='{"X-CSRFToken": "IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw4A-Q.OZJsSJjjICAyUnKAtzeXIyHhOLM"}'>
      
      
  <svg xmlns="http://www.w3.org/2000/svg" class="hw-sprite" aria-hidden="true" focusable="false">
  ⋮
                  </a>
                  
                  <form action="/logout" method="POST" hx-boost="false" style="display: contents">
-                     <input type="hidden" name="csrf_token" value="IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw3[..]">
+                     <input type="hidden" name="csrf_token" value="IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw4A-Q.OZJsSJjjICAyUnKAtzeXIyHhOLM">
                      <button type="submit" class="nav-link nav-logout">
                          
  <svg class="nav-icon" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true" focusable="false">
  ⋮
  </section>
  
  <form method="post" hx-boost="false" class="glass-card p-4 mb-4">
-   <input type="hidden" name="csrf_token" value="IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw3[..]">
+   <input type="hidden" name="csrf_token" value="IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw4A-Q.OZJsSJjjICAyUnKAtzeXIyHhOLM">
    <input type="hidden" name="test_token" value="5169dc2df749ae8ad01fc5d45877bdb8">
    <div class="d-flex flex-wrap justify-content-between align-items-center gap-2 mb-2">
      <label for="test-payload" class="form-label mb-0">Eingehende JSON-Payload</label>
  ⋮
```

### 621-fwd-test-latest-operator

Arguments: `GET '/customer-webhooks/00000000-0000-4000-8000-000000000601/test?latest=1'`

at body, line 23, column 97, char 1406: expected "…2ZjNjZDkxZDYi.aw⟨3⟩", got "…2ZjNjZDkxZDYi.aw⟨4⟩A-Q.qDgoC-pw0XNd…"

body:

```diff
  ⋮
      <link href="/static/css/hookwise-console.css?v=5eb33b94e179" rel="stylesheet">
      <meta name="hookwise-logo-url" content="/static/img/logo.png?v=6bac096cb166">
      <meta name="hookwise-ticket-url-template" content="http://127.0.0.1:38923/v4_6_release/services/system_io/Service/fv_sr100_request.rails?service_recid={ticket_id}">
-     <meta name="csrf-token" content="Ijg5OWQwYzlhYzNjNjBlZmI0MzkzZGY3ZjZhNDZiZmE2ZjNjZDkxZDYi.aw3[..]">
+     <meta name="csrf-token" content="Ijg5OWQwYzlhYzNjNjBlZmI0MzkzZGY3ZjZhNDZiZmE2ZjNjZDkxZDYi.aw4A-Q.qDgoC-pw0XNdbYnLXalpFTlmzm8">
      <meta name="hw-account" content="[..]">
      
      <meta name="hw-perms" content="audit:read dashboard:read endpoint:archive endpoint:read endpoint:test endpoint:write history:read history:retry secret:reveal secret:rotate settings:read tenantmap:read tenantmap:write">
  ⋮
  </head>
  
  <body class="" hx-boost="true"
-     hx-headers='{"X-CSRFToken": "Ijg5OWQwYzlhYzNjNjBlZmI0MzkzZGY3ZjZhNDZiZmE2ZjNjZDkxZDYi.aw3[..]"}'>
+     hx-headers='{"X-CSRFToken": "Ijg5OWQwYzlhYzNjNjBlZmI0MzkzZGY3ZjZhNDZiZmE2ZjNjZDkxZDYi.aw4A-Q.qDgoC-pw0XNdbYnLXalpFTlmzm8"}'>
      
      
  <svg xmlns="http://www.w3.org/2000/svg" class="hw-sprite" aria-hidden="true" focusable="false">
  ⋮
                  </a>
                  
                  <form action="/logout" method="POST" hx-boost="false" style="display: contents">
-                     <input type="hidden" name="csrf_token" value="Ijg5OWQwYzlhYzNjNjBlZmI0MzkzZGY3ZjZhNDZiZmE2ZjNjZDkxZDYi.aw3[..]">
+                     <input type="hidden" name="csrf_token" value="Ijg5OWQwYzlhYzNjNjBlZmI0MzkzZGY3ZjZhNDZiZmE2ZjNjZDkxZDYi.aw4A-Q.qDgoC-pw0XNdbYnLXalpFTlmzm8">
                      <button type="submit" class="nav-link nav-logout">
                          
  <svg class="nav-icon" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true" focusable="false">
  ⋮
  </section>
  
  <form method="post" hx-boost="false" class="glass-card p-4 mb-4">
-   <input type="hidden" name="csrf_token" value="Ijg5OWQwYzlhYzNjNjBlZmI0MzkzZGY3ZjZhNDZiZmE2ZjNjZDkxZDYi.aw3[..]">
+   <input type="hidden" name="csrf_token" value="Ijg5OWQwYzlhYzNjNjBlZmI0MzkzZGY3ZjZhNDZiZmE2ZjNjZDkxZDYi.aw4A-Q.qDgoC-pw0XNdbYnLXalpFTlmzm8">
    <input type="hidden" name="test_token" value="f1b53a4d190d80c38354593f3fec2d21">
    <div class="d-flex flex-wrap justify-content-between align-items-center gap-2 mb-2">
      <label for="test-payload" class="form-label mb-0">Eingehende JSON-Payload</label>
  ⋮
```

### 622-fwd-test-log-missing

Arguments: `GET '/customer-webhooks/00000000-0000-4000-8000-000000000601/test?log_id=nope'`

at body, line 23, column 97, char 1406: expected "…jMjE3ZjA4NjIi.aw⟨3⟩", got "…jMjE3ZjA4NjIi.aw⟨4⟩A-Q.OZJsSJjjICAy…"

body:

```diff
  ⋮
      <link href="/static/css/hookwise-console.css?v=5eb33b94e179" rel="stylesheet">
      <meta name="hookwise-logo-url" content="/static/img/logo.png?v=6bac096cb166">
      <meta name="hookwise-ticket-url-template" content="http://127.0.0.1:38923/v4_6_release/services/system_io/Service/fv_sr100_request.rails?service_recid={ticket_id}">
-     <meta name="csrf-token" content="IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw3[..]">
+     <meta name="csrf-token" content="IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw4A-Q.OZJsSJjjICAyUnKAtzeXIyHhOLM">
      <meta name="hw-account" content="[..]">
      
      <meta name="hw-perms" content="audit:read dashboard:read endpoint:archive endpoint:read endpoint:test endpoint:write history:delete history:read history:retry secret:reveal secret:rotate settings:read settings:write tenantmap:read tenantmap:write user:manage user:read">
  ⋮
  </head>
  
  <body class="" hx-boost="true"
-     hx-headers='{"X-CSRFToken": "IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw3[..]"}'>
+     hx-headers='{"X-CSRFToken": "IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw4A-Q.OZJsSJjjICAyUnKAtzeXIyHhOLM"}'>
      
      
  <svg xmlns="http://www.w3.org/2000/svg" class="hw-sprite" aria-hidden="true" focusable="false">
  ⋮
                  </a>
                  
                  <form action="/logout" method="POST" hx-boost="false" style="display: contents">
-                     <input type="hidden" name="csrf_token" value="IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw3[..]">
+                     <input type="hidden" name="csrf_token" value="IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw4A-Q.OZJsSJjjICAyUnKAtzeXIyHhOLM">
                      <button type="submit" class="nav-link nav-logout">
                          
  <svg class="nav-icon" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true" focusable="false">
  ⋮
```

### 623-fwd-test-viewer

Arguments: `GET /customer-webhooks/00000000-0000-4000-8000-000000000601/test`

at body, line 23, column 97, char 1406: expected "…lMTI0ZTk4ZDEi.aw⟨3⟩", got "…lMTI0ZTk4ZDEi.aw⟨4⟩A-g.i7MzNwc4zKrC…"

body:

```diff
  ⋮
      <link href="/static/css/hookwise-console.css?v=5eb33b94e179" rel="stylesheet">
      <meta name="hookwise-logo-url" content="/static/img/logo.png?v=6bac096cb166">
      <meta name="hookwise-ticket-url-template" content="http://127.0.0.1:38923/v4_6_release/services/system_io/Service/fv_sr100_request.rails?service_recid={ticket_id}">
-     <meta name="csrf-token" content="IjRjMTVkNjU1ZmVmYjQ0NGJkODYwZjlmMjU2OGY1YjRlMTI0ZTk4ZDEi.aw3[..]">
+     <meta name="csrf-token" content="IjRjMTVkNjU1ZmVmYjQ0NGJkODYwZjlmMjU2OGY1YjRlMTI0ZTk4ZDEi.aw4A-g.i7MzNwc4zKrCjK1EnnWIzzq7Hk4">
      <meta name="hw-account" content="[..]">
      
      <meta name="hw-perms" content="dashboard:read endpoint:read history:read settings:read tenantmap:read">
  ⋮
  </head>
  
  <body class="" hx-boost="true"
-     hx-headers='{"X-CSRFToken": "IjRjMTVkNjU1ZmVmYjQ0NGJkODYwZjlmMjU2OGY1YjRlMTI0ZTk4ZDEi.aw3[..]"}'>
+     hx-headers='{"X-CSRFToken": "IjRjMTVkNjU1ZmVmYjQ0NGJkODYwZjlmMjU2OGY1YjRlMTI0ZTk4ZDEi.aw4A-g.i7MzNwc4zKrCjK1EnnWIzzq7Hk4"}'>
      
      
  <svg xmlns="http://www.w3.org/2000/svg" class="hw-sprite" aria-hidden="true" focusable="false">
  ⋮
                  </a>
                  
                  <form action="/logout" method="POST" hx-boost="false" style="display: contents">
-                     <input type="hidden" name="csrf_token" value="IjRjMTVkNjU1ZmVmYjQ0NGJkODYwZjlmMjU2OGY1YjRlMTI0ZTk4ZDEi.aw3[..]">
+                     <input type="hidden" name="csrf_token" value="IjRjMTVkNjU1ZmVmYjQ0NGJkODYwZjlmMjU2OGY1YjRlMTI0ZTk4ZDEi.aw4A-g.i7MzNwc4zKrCjK1EnnWIzzq7Hk4">
                      <button type="submit" class="nav-link nav-logout">
                          
  <svg class="nav-icon" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true" focusable="false">
  ⋮
```

### 625-fwd-test-missing

Arguments: `GET /customer-webhooks/00000000-0000-4000-8000-000000000699/test`

at body, line 23, column 97, char 1406: expected "…jMjE3ZjA4NjIi.aw⟨3⟩", got "…jMjE3ZjA4NjIi.aw⟨4⟩A-g.S_Ch7VdARtVZ…"

body:

```diff
  ⋮
      <link href="/static/css/hookwise-console.css?v=5eb33b94e179" rel="stylesheet">
      <meta name="hookwise-logo-url" content="/static/img/logo.png?v=6bac096cb166">
      <meta name="hookwise-ticket-url-template" content="http://127.0.0.1:38923/v4_6_release/services/system_io/Service/fv_sr100_request.rails?service_recid={ticket_id}">
-     <meta name="csrf-token" content="IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw3[..]">
+     <meta name="csrf-token" content="IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw4A-g.S_Ch7VdARtVZFjZW-7CG5HeZn0M">
      <meta name="hw-account" content="[..]">
      
      <meta name="hw-perms" content="audit:read dashboard:read endpoint:archive endpoint:read endpoint:test endpoint:write history:delete history:read history:retry secret:reveal secret:rotate settings:read settings:write tenantmap:read tenantmap:write user:manage user:read">
  ⋮
  </head>
  
  <body class="" hx-boost="true"
-     hx-headers='{"X-CSRFToken": "IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw3[..]"}'>
+     hx-headers='{"X-CSRFToken": "IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw4A-g.S_Ch7VdARtVZFjZW-7CG5HeZn0M"}'>
      
      
  <svg xmlns="http://www.w3.org/2000/svg" class="hw-sprite" aria-hidden="true" focusable="false">
  ⋮
                  </a>
                  
                  <form action="/logout" method="POST" hx-boost="false" style="display: contents">
-                     <input type="hidden" name="csrf_token" value="IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw3[..]">
+                     <input type="hidden" name="csrf_token" value="IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw4A-g.S_Ch7VdARtVZFjZW-7CG5HeZn0M">
                      <button type="submit" class="nav-link nav-logout">
                          
  <svg class="nav-icon" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true" focusable="false">
  ⋮
```

### 626-fwd-test-form-status-hook

Arguments: `GET /customer-webhooks/00000000-0000-4000-8000-000000000603/test`

at body, line 23, column 97, char 1406: expected "…2ZjNjZDkxZDYi.aw⟨3⟩", got "…2ZjNjZDkxZDYi.aw⟨4⟩A-w.Vc6DLeapqGda…"

body:

```diff
  ⋮
      <link href="/static/css/hookwise-console.css?v=5eb33b94e179" rel="stylesheet">
      <meta name="hookwise-logo-url" content="/static/img/logo.png?v=6bac096cb166">
      <meta name="hookwise-ticket-url-template" content="http://127.0.0.1:38923/v4_6_release/services/system_io/Service/fv_sr100_request.rails?service_recid={ticket_id}">
-     <meta name="csrf-token" content="Ijg5OWQwYzlhYzNjNjBlZmI0MzkzZGY3ZjZhNDZiZmE2ZjNjZDkxZDYi.aw3[..]">
+     <meta name="csrf-token" content="Ijg5OWQwYzlhYzNjNjBlZmI0MzkzZGY3ZjZhNDZiZmE2ZjNjZDkxZDYi.aw4A-w.Vc6DLeapqGda2VWKAlXC_yJcFag">
      <meta name="hw-account" content="[..]">
      
      <meta name="hw-perms" content="audit:read dashboard:read endpoint:archive endpoint:read endpoint:test endpoint:write history:read history:retry secret:reveal secret:rotate settings:read tenantmap:read tenantmap:write">
  ⋮
  </head>
  
  <body class="" hx-boost="true"
-     hx-headers='{"X-CSRFToken": "Ijg5OWQwYzlhYzNjNjBlZmI0MzkzZGY3ZjZhNDZiZmE2ZjNjZDkxZDYi.aw3[..]"}'>
+     hx-headers='{"X-CSRFToken": "Ijg5OWQwYzlhYzNjNjBlZmI0MzkzZGY3ZjZhNDZiZmE2ZjNjZDkxZDYi.aw4A-w.Vc6DLeapqGda2VWKAlXC_yJcFag"}'>
      
      
  <svg xmlns="http://www.w3.org/2000/svg" class="hw-sprite" aria-hidden="true" focusable="false">
  ⋮
                  </a>
                  
                  <form action="/logout" method="POST" hx-boost="false" style="display: contents">
-                     <input type="hidden" name="csrf_token" value="Ijg5OWQwYzlhYzNjNjBlZmI0MzkzZGY3ZjZhNDZiZmE2ZjNjZDkxZDYi.aw3[..]">
+                     <input type="hidden" name="csrf_token" value="Ijg5OWQwYzlhYzNjNjBlZmI0MzkzZGY3ZjZhNDZiZmE2ZjNjZDkxZDYi.aw4A-w.Vc6DLeapqGda2VWKAlXC_yJcFag">
                      <button type="submit" class="nav-link nav-logout">
                          
  <svg class="nav-icon" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true" focusable="false">
  ⋮
  </section>
  
  <form method="post" hx-boost="false" class="glass-card p-4 mb-4">
-   <input type="hidden" name="csrf_token" value="Ijg5OWQwYzlhYzNjNjBlZmI0MzkzZGY3ZjZhNDZiZmE2ZjNjZDkxZDYi.aw3[..]">
+   <input type="hidden" name="csrf_token" value="Ijg5OWQwYzlhYzNjNjBlZmI0MzkzZGY3ZjZhNDZiZmE2ZjNjZDkxZDYi.aw4A-w.Vc6DLeapqGda2VWKAlXC_yJcFag">
    <input type="hidden" name="test_token" value="5cd647c87bd88c6affb3a47bc5ba9d79">
    <div class="d-flex flex-wrap justify-content-between align-items-center gap-2 mb-2">
      <label for="test-payload" class="form-label mb-0">Eingehende JSON-Payload</label>
  ⋮
```

### 627-fwd-test-batch-admin

Arguments: `GET '/customer-webhooks/00000000-0000-4000-8000-000000000601/test?batch=0123456789abcdef0123456789abcdef'`

at body, line 23, column 97, char 1406: expected "…jMjE3ZjA4NjIi.aw⟨3⟩", got "…jMjE3ZjA4NjIi.aw⟨4⟩A-w.v2-T9UYwoQxY…"

body:

```diff
  ⋮
      <link href="/static/css/hookwise-console.css?v=5eb33b94e179" rel="stylesheet">
      <meta name="hookwise-logo-url" content="/static/img/logo.png?v=6bac096cb166">
      <meta name="hookwise-ticket-url-template" content="http://127.0.0.1:38923/v4_6_release/services/system_io/Service/fv_sr100_request.rails?service_recid={ticket_id}">
-     <meta name="csrf-token" content="IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw3[..]">
+     <meta name="csrf-token" content="IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw4A-w.v2-T9UYwoQxYOjm54SVwaQ3ZZTY">
      <meta name="hw-account" content="[..]">
      
      <meta name="hw-perms" content="audit:read dashboard:read endpoint:archive endpoint:read endpoint:test endpoint:write history:delete history:read history:retry secret:reveal secret:rotate settings:read settings:write tenantmap:read tenantmap:write user:manage user:read">
  ⋮
  </head>
  
  <body class="" hx-boost="true"
-     hx-headers='{"X-CSRFToken": "IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw3[..]"}'>
+     hx-headers='{"X-CSRFToken": "IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw4A-w.v2-T9UYwoQxYOjm54SVwaQ3ZZTY"}'>
      
      
  <svg xmlns="http://www.w3.org/2000/svg" class="hw-sprite" aria-hidden="true" focusable="false">
  ⋮
                  </a>
                  
                  <form action="/logout" method="POST" hx-boost="false" style="display: contents">
-                     <input type="hidden" name="csrf_token" value="IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw3[..]">
+                     <input type="hidden" name="csrf_token" value="IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw4A-w.v2-T9UYwoQxYOjm54SVwaQ3ZZTY">
                      <button type="submit" class="nav-link nav-logout">
                          
  <svg class="nav-icon" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true" focusable="false">
  ⋮
  </section>
  
  <form method="post" hx-boost="false" class="glass-card p-4 mb-4">
-   <input type="hidden" name="csrf_token" value="IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw3[..]">
+   <input type="hidden" name="csrf_token" value="IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw4A-w.v2-T9UYwoQxYOjm54SVwaQ3ZZTY">
    <input type="hidden" name="test_token" value="e7fea7e470e9ec5caab2e203157c1fa2">
    <div class="d-flex flex-wrap justify-content-between align-items-center gap-2 mb-2">
      <label for="test-payload" class="form-label mb-0">Eingehende JSON-Payload</label>
  ⋮
```

### 628-fwd-test-preview

Arguments: `POST /customer-webhooks/00000000-0000-4000-8000-000000000601/test`

at header set-cookie, line 1, column 467, char 466: expected "…J-6_PgEvufOhA.aw⟨3⟩", got "…J-6_PgEvufOhA.aw⟨4⟩A_A.jsGpaDaL8nz8…"

header set-cookie:

```diff
- session=.eJyVkUFOwzAQRe-SNUGxm8RJDoBEEaxAlCJkTeNJY5HYkT1tVRB3xw0NLbBiY_k__T-eGb9HsKFWertxNUZV1NkauuhipG9_ce1dI8m-ogmQJbxhwGDFeZEAy9OCKSVYljERzqTmTDRJkfOQG9D1PqqeQ12lqXIIKlAFvl1ZcGoCaNRgtaEKXN3qLZ6j3xZCT-d65zQdAq32ZN2-UtjhD3AscJLk9kF7rMM1yC2OI07aEoxxj0TarP2U_9bTg4QGDPUwTI4TmCwbj67qwcD6W43el-NmJA62bqOKswlstAobRlWXGQDEiqUQp6LJ41Uyg5hnTTpLGyHSMgkFne0OnwSq12bs0HttjRxLLK_md0vg8VDKGy_pqct4DoZli_UsXuT3hcEH9ng9L-a727OoJ3CESgJFFRNlnoiiLMvLjIs0Kb4mkP_p8BAw0J-6_PgEvufOhA.aw3[..]; HttpOnly; Path=/; SameSite=Lax
+ session=.eJyVkUFOwzAQRe-SNUGxm8RJDoBEEaxAlCJkTeNJY5HYkT1tVRB3xw0NLbBiY_k__T-eGb9HsKFWertxNUZV1NkauuhipG9_ce1dI8m-ogmQJbxhwGDFeZEAy9OCKSVYljERzqTmTDRJkfOQG9D1PqqeQ12lqXIIKlAFvl1ZcGoCaNRgtaEKXN3qLZ6j3xZCT-d65zQdAq32ZN2-UtjhD3AscJLk9kF7rMM1yC2OI07aEoxxj0TarP2U_9bTg4QGDPUwTI4TmCwbj67qwcD6W43el-NmJA62bqOKswlstAobRlWXGQDEiqUQp6LJ41Uyg5hnTTpLGyHSMgkFne0OnwSq12bs0HttjRxLLK_md0vg8VDKGy_pqct4DoZli_UsXuT3hcEH9ng9L-a727OoJ3CESgJFFRNlnoiiLMvLjIs0Kb4mkP_p8BAw0J-6_PgEvufOhA.aw4A_A.jsGpaDaL8nz8VmQfaqiLxApONoI; HttpOnly; Path=/; SameSite=Lax
```

at body, line 23, column 97, char 1406: expected "…jMjE3ZjA4NjIi.aw⟨3⟩", got "…jMjE3ZjA4NjIi.aw⟨4⟩A_A.unqloCYQ0pWM…"

body:

```diff
  ⋮
      <link href="/static/css/hookwise-console.css?v=5eb33b94e179" rel="stylesheet">
      <meta name="hookwise-logo-url" content="/static/img/logo.png?v=6bac096cb166">
      <meta name="hookwise-ticket-url-template" content="http://127.0.0.1:38923/v4_6_release/services/system_io/Service/fv_sr100_request.rails?service_recid={ticket_id}">
-     <meta name="csrf-token" content="IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw3[..]">
+     <meta name="csrf-token" content="IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw4A_A.unqloCYQ0pWMsUufV0fLsi5VK2M">
      <meta name="hw-account" content="[..]">
      
      <meta name="hw-perms" content="audit:read dashboard:read endpoint:archive endpoint:read endpoint:test endpoint:write history:delete history:read history:retry secret:reveal secret:rotate settings:read settings:write tenantmap:read tenantmap:write user:manage user:read">
  ⋮
  </head>
  
  <body class="" hx-boost="true"
-     hx-headers='{"X-CSRFToken": "IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw3[..]"}'>
+     hx-headers='{"X-CSRFToken": "IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw4A_A.unqloCYQ0pWMsUufV0fLsi5VK2M"}'>
      
      
  <svg xmlns="http://www.w3.org/2000/svg" class="hw-sprite" aria-hidden="true" focusable="false">
  ⋮
                  </a>
                  
                  <form action="/logout" method="POST" hx-boost="false" style="display: contents">
-                     <input type="hidden" name="csrf_token" value="IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw3[..]">
+                     <input type="hidden" name="csrf_token" value="IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw4A_A.unqloCYQ0pWMsUufV0fLsi5VK2M">
                      <button type="submit" class="nav-link nav-logout">
                          
  <svg class="nav-icon" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true" focusable="false">
  ⋮
  </section>
  
  <form method="post" hx-boost="false" class="glass-card p-4 mb-4">
-   <input type="hidden" name="csrf_token" value="IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw3[..]">
+   <input type="hidden" name="csrf_token" value="IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw4A_A.unqloCYQ0pWMsUufV0fLsi5VK2M">
    <input type="hidden" name="test_token" value="">
    <div class="d-flex flex-wrap justify-content-between align-items-center gap-2 mb-2">
      <label for="test-payload" class="form-label mb-0">Eingehende JSON-Payload</label>
  ⋮
```

### 629-fwd-test-preview-pagerduty

Arguments: `POST /customer-webhooks/00000000-0000-4000-8000-000000000603/test`

at header set-cookie, line 1, column 453, char 452: expected "…wZ_U-vwCrDrzL.aw⟨3⟩", got "…wZ_U-vwCrDrzL.aw⟨4⟩A_A.hHMIWyXr98_E…"

header set-cookie:

```diff
- session=.eJyVkU9PwzAMxb9LzytKaZv-uXGAgrggDTZNCFVu4tBqXVMSt9NAfHeyQsXETtzyfvKzn50PDwaqS6sHI9DLvVYLaL3FRN_PsbBGlaS32DmYZplkIgMRCs5QVVGYhVIlikPEKwVchUJmgeTO16PZWS9_dn1lQ7lBkI5KsHWlwcgZYCd73XSUgxF1M-Ip-ltCaOlU701DR0PdWNLmMNf_SjIHpy0K93RyxGmjWWuCyW6RqOle7ewn7KCjHfTn4Hviy892JfZa1F5-GcxgaKS7EuMxBCqWPk_D2I8YQz9jUvmViqswqlQgo9i1Nbo9HnqwaKYU1ja6K6cOxV3R7rfrR0wLfour0VxtlsUG7pfVKnl6eGPjDV37fB3HiT2xWgJDKEsgLw-SjLPE_Vd2kQQsjXmymCaV_0l4NHSwO6bUbkFwZ_U-vwCrDrzL.aw3[..]; HttpOnly; Path=/; SameSite=Lax
+ session=.eJyVkU9PwzAMxb9LzytKaZv-uXGAgrggDTZNCFVu4tBqXVMSt9NAfHeyQsXETtzyfvKzn50PDwaqS6sHI9DLvVYLaL3FRN_PsbBGlaS32DmYZplkIgMRCs5QVVGYhVIlikPEKwVchUJmgeTO16PZWS9_dn1lQ7lBkI5KsHWlwcgZYCd73XSUgxF1M-Ip-ltCaOlU701DR0PdWNLmMNf_SjIHpy0K93RyxGmjWWuCyW6RqOle7ewn7KCjHfTn4Hviy892JfZa1F5-GcxgaKS7EuMxBCqWPk_D2I8YQz9jUvmViqswqlQgo9i1Nbo9HnqwaKYU1ja6K6cOxV3R7rfrR0wLfour0VxtlsUG7pfVKnl6eGPjDV37fB3HiT2xWgJDKEsgLw-SjLPE_Vd2kQQsjXmymCaV_0l4NHSwO6bUbkFwZ_U-vwCrDrzL.aw4A_A.hHMIWyXr98_EE_mdCjmKCigOuS0; HttpOnly; Path=/; SameSite=Lax
```

at body, line 23, column 97, char 1406: expected "…2ZjNjZDkxZDYi.aw⟨3⟩", got "…2ZjNjZDkxZDYi.aw⟨4⟩A_A.KkOkD3oF_vR9…"

body:

```diff
  ⋮
      <link href="/static/css/hookwise-console.css?v=5eb33b94e179" rel="stylesheet">
      <meta name="hookwise-logo-url" content="/static/img/logo.png?v=6bac096cb166">
      <meta name="hookwise-ticket-url-template" content="http://127.0.0.1:38923/v4_6_release/services/system_io/Service/fv_sr100_request.rails?service_recid={ticket_id}">
-     <meta name="csrf-token" content="Ijg5OWQwYzlhYzNjNjBlZmI0MzkzZGY3ZjZhNDZiZmE2ZjNjZDkxZDYi.aw3[..]">
+     <meta name="csrf-token" content="Ijg5OWQwYzlhYzNjNjBlZmI0MzkzZGY3ZjZhNDZiZmE2ZjNjZDkxZDYi.aw4A_A.KkOkD3oF_vR95vY6sbO2sWNtPvE">
      <meta name="hw-account" content="[..]">
      
      <meta name="hw-perms" content="audit:read dashboard:read endpoint:archive endpoint:read endpoint:test endpoint:write history:read history:retry secret:reveal secret:rotate settings:read tenantmap:read tenantmap:write">
  ⋮
  </head>
  
  <body class="" hx-boost="true"
-     hx-headers='{"X-CSRFToken": "Ijg5OWQwYzlhYzNjNjBlZmI0MzkzZGY3ZjZhNDZiZmE2ZjNjZDkxZDYi.aw3[..]"}'>
+     hx-headers='{"X-CSRFToken": "Ijg5OWQwYzlhYzNjNjBlZmI0MzkzZGY3ZjZhNDZiZmE2ZjNjZDkxZDYi.aw4A_A.KkOkD3oF_vR95vY6sbO2sWNtPvE"}'>
      
      
  <svg xmlns="http://www.w3.org/2000/svg" class="hw-sprite" aria-hidden="true" focusable="false">
  ⋮
                  </a>
                  
                  <form action="/logout" method="POST" hx-boost="false" style="display: contents">
-                     <input type="hidden" name="csrf_token" value="Ijg5OWQwYzlhYzNjNjBlZmI0MzkzZGY3ZjZhNDZiZmE2ZjNjZDkxZDYi.aw3[..]">
+                     <input type="hidden" name="csrf_token" value="Ijg5OWQwYzlhYzNjNjBlZmI0MzkzZGY3ZjZhNDZiZmE2ZjNjZDkxZDYi.aw4A_A.KkOkD3oF_vR95vY6sbO2sWNtPvE">
                      <button type="submit" class="nav-link nav-logout">
                          
  <svg class="nav-icon" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true" focusable="false">
  ⋮
  </section>
  
  <form method="post" hx-boost="false" class="glass-card p-4 mb-4">
-   <input type="hidden" name="csrf_token" value="Ijg5OWQwYzlhYzNjNjBlZmI0MzkzZGY3ZjZhNDZiZmE2ZjNjZDkxZDYi.aw3[..]">
+   <input type="hidden" name="csrf_token" value="Ijg5OWQwYzlhYzNjNjBlZmI0MzkzZGY3ZjZhNDZiZmE2ZjNjZDkxZDYi.aw4A_A.KkOkD3oF_vR95vY6sbO2sWNtPvE">
    <input type="hidden" name="test_token" value="">
    <div class="d-flex flex-wrap justify-content-between align-items-center gap-2 mb-2">
      <label for="test-payload" class="form-label mb-0">Eingehende JSON-Payload</label>
  ⋮
```

### 630-fwd-test-below-threshold

Arguments: `POST /customer-webhooks/00000000-0000-4000-8000-000000000601/test`

at header set-cookie, line 1, column 467, char 466: expected "…J-6_PgEvufOhA.aw⟨3⟩", got "…J-6_PgEvufOhA.aw⟨4⟩A_A.jsGpaDaL8nz8…"

header set-cookie:

```diff
- session=.eJyVkUFOwzAQRe-SNUGxm8RJDoBEEaxAlCJkTeNJY5HYkT1tVRB3xw0NLbBiY_k__T-eGb9HsKFWertxNUZV1NkauuhipG9_ce1dI8m-ogmQJbxhwGDFeZEAy9OCKSVYljERzqTmTDRJkfOQG9D1PqqeQ12lqXIIKlAFvl1ZcGoCaNRgtaEKXN3qLZ6j3xZCT-d65zQdAq32ZN2-UtjhD3AscJLk9kF7rMM1yC2OI07aEoxxj0TarP2U_9bTg4QGDPUwTI4TmCwbj67qwcD6W43el-NmJA62bqOKswlstAobRlWXGQDEiqUQp6LJ41Uyg5hnTTpLGyHSMgkFne0OnwSq12bs0HttjRxLLK_md0vg8VDKGy_pqct4DoZli_UsXuT3hcEH9ng9L-a727OoJ3CESgJFFRNlnoiiLMvLjIs0Kb4mkP_p8BAw0J-6_PgEvufOhA.aw3[..]; HttpOnly; Path=/; SameSite=Lax
+ session=.eJyVkUFOwzAQRe-SNUGxm8RJDoBEEaxAlCJkTeNJY5HYkT1tVRB3xw0NLbBiY_k__T-eGb9HsKFWertxNUZV1NkauuhipG9_ce1dI8m-ogmQJbxhwGDFeZEAy9OCKSVYljERzqTmTDRJkfOQG9D1PqqeQ12lqXIIKlAFvl1ZcGoCaNRgtaEKXN3qLZ6j3xZCT-d65zQdAq32ZN2-UtjhD3AscJLk9kF7rMM1yC2OI07aEoxxj0TarP2U_9bTg4QGDPUwTI4TmCwbj67qwcD6W43el-NmJA62bqOKswlstAobRlWXGQDEiqUQp6LJ41Uyg5hnTTpLGyHSMgkFne0OnwSq12bs0HttjRxLLK_md0vg8VDKGy_pqct4DoZli_UsXuT3hcEH9ng9L-a727OoJ3CESgJFFRNlnoiiLMvLjIs0Kb4mkP_p8BAw0J-6_PgEvufOhA.aw4A_A.jsGpaDaL8nz8VmQfaqiLxApONoI; HttpOnly; Path=/; SameSite=Lax
```

at body, line 23, column 97, char 1406: expected "…jMjE3ZjA4NjIi.aw⟨3⟩", got "…jMjE3ZjA4NjIi.aw⟨4⟩A_A.unqloCYQ0pWM…"

body:

```diff
  ⋮
      <link href="/static/css/hookwise-console.css?v=5eb33b94e179" rel="stylesheet">
      <meta name="hookwise-logo-url" content="/static/img/logo.png?v=6bac096cb166">
      <meta name="hookwise-ticket-url-template" content="http://127.0.0.1:38923/v4_6_release/services/system_io/Service/fv_sr100_request.rails?service_recid={ticket_id}">
-     <meta name="csrf-token" content="IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw3[..]">
+     <meta name="csrf-token" content="IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw4A_A.unqloCYQ0pWMsUufV0fLsi5VK2M">
      <meta name="hw-account" content="[..]">
      
      <meta name="hw-perms" content="audit:read dashboard:read endpoint:archive endpoint:read endpoint:test endpoint:write history:delete history:read history:retry secret:reveal secret:rotate settings:read settings:write tenantmap:read tenantmap:write user:manage user:read">
  ⋮
  </head>
  
  <body class="" hx-boost="true"
-     hx-headers='{"X-CSRFToken": "IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw3[..]"}'>
+     hx-headers='{"X-CSRFToken": "IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw4A_A.unqloCYQ0pWMsUufV0fLsi5VK2M"}'>
      
      
  <svg xmlns="http://www.w3.org/2000/svg" class="hw-sprite" aria-hidden="true" focusable="false">
  ⋮
                  </a>
                  
                  <form action="/logout" method="POST" hx-boost="false" style="display: contents">
-                     <input type="hidden" name="csrf_token" value="IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw3[..]">
+                     <input type="hidden" name="csrf_token" value="IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw4A_A.unqloCYQ0pWMsUufV0fLsi5VK2M">
                      <button type="submit" class="nav-link nav-logout">
                          
  <svg class="nav-icon" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true" focusable="false">
  ⋮
  </section>
  
  <form method="post" hx-boost="false" class="glass-card p-4 mb-4">
-   <input type="hidden" name="csrf_token" value="IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw3[..]">
+   <input type="hidden" name="csrf_token" value="IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw4A_A.unqloCYQ0pWMsUufV0fLsi5VK2M">
    <input type="hidden" name="test_token" value="">
    <div class="d-flex flex-wrap justify-content-between align-items-center gap-2 mb-2">
      <label for="test-payload" class="form-label mb-0">Eingehende JSON-Payload</label>
  ⋮
```

### 631-fwd-test-invalid-json

Arguments: `POST /customer-webhooks/00000000-0000-4000-8000-000000000601/test`

at header set-cookie, line 1, column 467, char 466: expected "…J-6_PgEvufOhA.aw⟨3⟩", got "…J-6_PgEvufOhA.aw⟨4⟩A_Q.B_lhaLo3ZyPn…"

header set-cookie:

```diff
- session=.eJyVkUFOwzAQRe-SNUGxm8RJDoBEEaxAlCJkTeNJY5HYkT1tVRB3xw0NLbBiY_k__T-eGb9HsKFWertxNUZV1NkauuhipG9_ce1dI8m-ogmQJbxhwGDFeZEAy9OCKSVYljERzqTmTDRJkfOQG9D1PqqeQ12lqXIIKlAFvl1ZcGoCaNRgtaEKXN3qLZ6j3xZCT-d65zQdAq32ZN2-UtjhD3AscJLk9kF7rMM1yC2OI07aEoxxj0TarP2U_9bTg4QGDPUwTI4TmCwbj67qwcD6W43el-NmJA62bqOKswlstAobRlWXGQDEiqUQp6LJ41Uyg5hnTTpLGyHSMgkFne0OnwSq12bs0HttjRxLLK_md0vg8VDKGy_pqct4DoZli_UsXuT3hcEH9ng9L-a727OoJ3CESgJFFRNlnoiiLMvLjIs0Kb4mkP_p8BAw0J-6_PgEvufOhA.aw3[..]; HttpOnly; Path=/; SameSite=Lax
+ session=.eJyVkUFOwzAQRe-SNUGxm8RJDoBEEaxAlCJkTeNJY5HYkT1tVRB3xw0NLbBiY_k__T-eGb9HsKFWertxNUZV1NkauuhipG9_ce1dI8m-ogmQJbxhwGDFeZEAy9OCKSVYljERzqTmTDRJkfOQG9D1PqqeQ12lqXIIKlAFvl1ZcGoCaNRgtaEKXN3qLZ6j3xZCT-d65zQdAq32ZN2-UtjhD3AscJLk9kF7rMM1yC2OI07aEoxxj0TarP2U_9bTg4QGDPUwTI4TmCwbj67qwcD6W43el-NmJA62bqOKswlstAobRlWXGQDEiqUQp6LJ41Uyg5hnTTpLGyHSMgkFne0OnwSq12bs0HttjRxLLK_md0vg8VDKGy_pqct4DoZli_UsXuT3hcEH9ng9L-a727OoJ3CESgJFFRNlnoiiLMvLjIs0Kb4mkP_p8BAw0J-6_PgEvufOhA.aw4A_Q.B_lhaLo3ZyPnGEIlUMyx-f4qkA0; HttpOnly; Path=/; SameSite=Lax
```

at body, line 23, column 97, char 1406: expected "…jMjE3ZjA4NjIi.aw⟨3⟩", got "…jMjE3ZjA4NjIi.aw⟨4⟩A_Q.smOwIPVLmFzE…"

body:

```diff
  ⋮
      <link href="/static/css/hookwise-console.css?v=5eb33b94e179" rel="stylesheet">
      <meta name="hookwise-logo-url" content="/static/img/logo.png?v=6bac096cb166">
      <meta name="hookwise-ticket-url-template" content="http://127.0.0.1:38923/v4_6_release/services/system_io/Service/fv_sr100_request.rails?service_recid={ticket_id}">
-     <meta name="csrf-token" content="IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw3[..]">
+     <meta name="csrf-token" content="IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw4A_Q.smOwIPVLmFzE1ATu4U9pOnv-DMU">
      <meta name="hw-account" content="[..]">
      
      <meta name="hw-perms" content="audit:read dashboard:read endpoint:archive endpoint:read endpoint:test endpoint:write history:delete history:read history:retry secret:reveal secret:rotate settings:read settings:write tenantmap:read tenantmap:write user:manage user:read">
  ⋮
  </head>
  
  <body class="" hx-boost="true"
-     hx-headers='{"X-CSRFToken": "IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw3[..]"}'>
+     hx-headers='{"X-CSRFToken": "IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw4A_Q.smOwIPVLmFzE1ATu4U9pOnv-DMU"}'>
      
      
  <svg xmlns="http://www.w3.org/2000/svg" class="hw-sprite" aria-hidden="true" focusable="false">
  ⋮
                  </a>
                  
                  <form action="/logout" method="POST" hx-boost="false" style="display: contents">
-                     <input type="hidden" name="csrf_token" value="IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw3[..]">
+                     <input type="hidden" name="csrf_token" value="IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw4A_Q.smOwIPVLmFzE1ATu4U9pOnv-DMU">
                      <button type="submit" class="nav-link nav-logout">
                          
  <svg class="nav-icon" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true" focusable="false">
  ⋮
  </section>
  
  <form method="post" hx-boost="false" class="glass-card p-4 mb-4">
-   <input type="hidden" name="csrf_token" value="IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw3[..]">
+   <input type="hidden" name="csrf_token" value="IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw4A_Q.smOwIPVLmFzE1ATu4U9pOnv-DMU">
    <input type="hidden" name="test_token" value="">
    <div class="d-flex flex-wrap justify-content-between align-items-center gap-2 mb-2">
      <label for="test-payload" class="form-label mb-0">Eingehende JSON-Payload</label>
  ⋮
```

### 632-fwd-test-not-object

Arguments: `POST /customer-webhooks/00000000-0000-4000-8000-000000000601/test`

at header set-cookie, line 1, column 467, char 466: expected "…J-6_PgEvufOhA.aw⟨3⟩", got "…J-6_PgEvufOhA.aw⟨4⟩A_Q.B_lhaLo3ZyPn…"

header set-cookie:

```diff
- session=.eJyVkUFOwzAQRe-SNUGxm8RJDoBEEaxAlCJkTeNJY5HYkT1tVRB3xw0NLbBiY_k__T-eGb9HsKFWertxNUZV1NkauuhipG9_ce1dI8m-ogmQJbxhwGDFeZEAy9OCKSVYljERzqTmTDRJkfOQG9D1PqqeQ12lqXIIKlAFvl1ZcGoCaNRgtaEKXN3qLZ6j3xZCT-d65zQdAq32ZN2-UtjhD3AscJLk9kF7rMM1yC2OI07aEoxxj0TarP2U_9bTg4QGDPUwTI4TmCwbj67qwcD6W43el-NmJA62bqOKswlstAobRlWXGQDEiqUQp6LJ41Uyg5hnTTpLGyHSMgkFne0OnwSq12bs0HttjRxLLK_md0vg8VDKGy_pqct4DoZli_UsXuT3hcEH9ng9L-a727OoJ3CESgJFFRNlnoiiLMvLjIs0Kb4mkP_p8BAw0J-6_PgEvufOhA.aw3[..]; HttpOnly; Path=/; SameSite=Lax
+ session=.eJyVkUFOwzAQRe-SNUGxm8RJDoBEEaxAlCJkTeNJY5HYkT1tVRB3xw0NLbBiY_k__T-eGb9HsKFWertxNUZV1NkauuhipG9_ce1dI8m-ogmQJbxhwGDFeZEAy9OCKSVYljERzqTmTDRJkfOQG9D1PqqeQ12lqXIIKlAFvl1ZcGoCaNRgtaEKXN3qLZ6j3xZCT-d65zQdAq32ZN2-UtjhD3AscJLk9kF7rMM1yC2OI07aEoxxj0TarP2U_9bTg4QGDPUwTI4TmCwbj67qwcD6W43el-NmJA62bqOKswlstAobRlWXGQDEiqUQp6LJ41Uyg5hnTTpLGyHSMgkFne0OnwSq12bs0HttjRxLLK_md0vg8VDKGy_pqct4DoZli_UsXuT3hcEH9ng9L-a727OoJ3CESgJFFRNlnoiiLMvLjIs0Kb4mkP_p8BAw0J-6_PgEvufOhA.aw4A_Q.B_lhaLo3ZyPnGEIlUMyx-f4qkA0; HttpOnly; Path=/; SameSite=Lax
```

at body, line 23, column 97, char 1406: expected "…jMjE3ZjA4NjIi.aw⟨3⟩", got "…jMjE3ZjA4NjIi.aw⟨4⟩A_Q.smOwIPVLmFzE…"

body:

```diff
  ⋮
      <link href="/static/css/hookwise-console.css?v=5eb33b94e179" rel="stylesheet">
      <meta name="hookwise-logo-url" content="/static/img/logo.png?v=6bac096cb166">
      <meta name="hookwise-ticket-url-template" content="http://127.0.0.1:38923/v4_6_release/services/system_io/Service/fv_sr100_request.rails?service_recid={ticket_id}">
-     <meta name="csrf-token" content="IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw3[..]">
+     <meta name="csrf-token" content="IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw4A_Q.smOwIPVLmFzE1ATu4U9pOnv-DMU">
      <meta name="hw-account" content="[..]">
      
      <meta name="hw-perms" content="audit:read dashboard:read endpoint:archive endpoint:read endpoint:test endpoint:write history:delete history:read history:retry secret:reveal secret:rotate settings:read settings:write tenantmap:read tenantmap:write user:manage user:read">
  ⋮
  </head>
  
  <body class="" hx-boost="true"
-     hx-headers='{"X-CSRFToken": "IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw3[..]"}'>
+     hx-headers='{"X-CSRFToken": "IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw4A_Q.smOwIPVLmFzE1ATu4U9pOnv-DMU"}'>
      
      
  <svg xmlns="http://www.w3.org/2000/svg" class="hw-sprite" aria-hidden="true" focusable="false">
  ⋮
                  </a>
                  
                  <form action="/logout" method="POST" hx-boost="false" style="display: contents">
-                     <input type="hidden" name="csrf_token" value="IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw3[..]">
+                     <input type="hidden" name="csrf_token" value="IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw4A_Q.smOwIPVLmFzE1ATu4U9pOnv-DMU">
                      <button type="submit" class="nav-link nav-logout">
                          
  <svg class="nav-icon" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true" focusable="false">
  ⋮
  </section>
  
  <form method="post" hx-boost="false" class="glass-card p-4 mb-4">
-   <input type="hidden" name="csrf_token" value="IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw3[..]">
+   <input type="hidden" name="csrf_token" value="IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw4A_Q.smOwIPVLmFzE1ATu4U9pOnv-DMU">
    <input type="hidden" name="test_token" value="">
    <div class="d-flex flex-wrap justify-content-between align-items-center gap-2 mb-2">
      <label for="test-payload" class="form-label mb-0">Eingehende JSON-Payload</label>
  ⋮
```

### 633-fwd-test-nan

Arguments: `POST /customer-webhooks/00000000-0000-4000-8000-000000000601/test`

at header set-cookie, line 1, column 467, char 466: expected "…J-6_PgEvufOhA.aw⟨3⟩", got "…J-6_PgEvufOhA.aw⟨4⟩A_g.paQKdoTE7PyM…"

header set-cookie:

```diff
- session=.eJyVkUFOwzAQRe-SNUGxm8RJDoBEEaxAlCJkTeNJY5HYkT1tVRB3xw0NLbBiY_k__T-eGb9HsKFWertxNUZV1NkauuhipG9_ce1dI8m-ogmQJbxhwGDFeZEAy9OCKSVYljERzqTmTDRJkfOQG9D1PqqeQ12lqXIIKlAFvl1ZcGoCaNRgtaEKXN3qLZ6j3xZCT-d65zQdAq32ZN2-UtjhD3AscJLk9kF7rMM1yC2OI07aEoxxj0TarP2U_9bTg4QGDPUwTI4TmCwbj67qwcD6W43el-NmJA62bqOKswlstAobRlWXGQDEiqUQp6LJ41Uyg5hnTTpLGyHSMgkFne0OnwSq12bs0HttjRxLLK_md0vg8VDKGy_pqct4DoZli_UsXuT3hcEH9ng9L-a727OoJ3CESgJFFRNlnoiiLMvLjIs0Kb4mkP_p8BAw0J-6_PgEvufOhA.aw3[..]; HttpOnly; Path=/; SameSite=Lax
+ session=.eJyVkUFOwzAQRe-SNUGxm8RJDoBEEaxAlCJkTeNJY5HYkT1tVRB3xw0NLbBiY_k__T-eGb9HsKFWertxNUZV1NkauuhipG9_ce1dI8m-ogmQJbxhwGDFeZEAy9OCKSVYljERzqTmTDRJkfOQG9D1PqqeQ12lqXIIKlAFvl1ZcGoCaNRgtaEKXN3qLZ6j3xZCT-d65zQdAq32ZN2-UtjhD3AscJLk9kF7rMM1yC2OI07aEoxxj0TarP2U_9bTg4QGDPUwTI4TmCwbj67qwcD6W43el-NmJA62bqOKswlstAobRlWXGQDEiqUQp6LJ41Uyg5hnTTpLGyHSMgkFne0OnwSq12bs0HttjRxLLK_md0vg8VDKGy_pqct4DoZli_UsXuT3hcEH9ng9L-a727OoJ3CESgJFFRNlnoiiLMvLjIs0Kb4mkP_p8BAw0J-6_PgEvufOhA.aw4A_g.paQKdoTE7PyM_DXb74wZjjUgdvk; HttpOnly; Path=/; SameSite=Lax
```

at body, line 23, column 97, char 1406: expected "…jMjE3ZjA4NjIi.aw⟨3⟩", got "…jMjE3ZjA4NjIi.aw⟨4⟩A_g.kXK_3lbtGMH9…"

body:

```diff
  ⋮
      <link href="/static/css/hookwise-console.css?v=5eb33b94e179" rel="stylesheet">
      <meta name="hookwise-logo-url" content="/static/img/logo.png?v=6bac096cb166">
      <meta name="hookwise-ticket-url-template" content="http://127.0.0.1:38923/v4_6_release/services/system_io/Service/fv_sr100_request.rails?service_recid={ticket_id}">
-     <meta name="csrf-token" content="IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw3[..]">
+     <meta name="csrf-token" content="IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw4A_g.kXK_3lbtGMH95XoO2BI6I4zJiwU">
      <meta name="hw-account" content="[..]">
      
      <meta name="hw-perms" content="audit:read dashboard:read endpoint:archive endpoint:read endpoint:test endpoint:write history:delete history:read history:retry secret:reveal secret:rotate settings:read settings:write tenantmap:read tenantmap:write user:manage user:read">
  ⋮
  </head>
  
  <body class="" hx-boost="true"
-     hx-headers='{"X-CSRFToken": "IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw3[..]"}'>
+     hx-headers='{"X-CSRFToken": "IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw4A_g.kXK_3lbtGMH95XoO2BI6I4zJiwU"}'>
      
      
  <svg xmlns="http://www.w3.org/2000/svg" class="hw-sprite" aria-hidden="true" focusable="false">
  ⋮
                  </a>
                  
                  <form action="/logout" method="POST" hx-boost="false" style="display: contents">
-                     <input type="hidden" name="csrf_token" value="IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw3[..]">
+                     <input type="hidden" name="csrf_token" value="IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw4A_g.kXK_3lbtGMH95XoO2BI6I4zJiwU">
                      <button type="submit" class="nav-link nav-logout">
                          
  <svg class="nav-icon" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true" focusable="false">
  ⋮
  </section>
  
  <form method="post" hx-boost="false" class="glass-card p-4 mb-4">
-   <input type="hidden" name="csrf_token" value="IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw3[..]">
+   <input type="hidden" name="csrf_token" value="IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw4A_g.kXK_3lbtGMH95XoO2BI6I4zJiwU">
    <input type="hidden" name="test_token" value="">
    <div class="d-flex flex-wrap justify-content-between align-items-center gap-2 mb-2">
      <label for="test-payload" class="form-label mb-0">Eingehende JSON-Payload</label>
  ⋮
```

### 634-fwd-test-bad-action

Arguments: `POST /customer-webhooks/00000000-0000-4000-8000-000000000601/test`

at header set-cookie, line 1, column 467, char 466: expected "…J-6_PgEvufOhA.aw⟨3⟩", got "…J-6_PgEvufOhA.aw⟨4⟩A_g.paQKdoTE7PyM…"

header set-cookie:

```diff
- session=.eJyVkUFOwzAQRe-SNUGxm8RJDoBEEaxAlCJkTeNJY5HYkT1tVRB3xw0NLbBiY_k__T-eGb9HsKFWertxNUZV1NkauuhipG9_ce1dI8m-ogmQJbxhwGDFeZEAy9OCKSVYljERzqTmTDRJkfOQG9D1PqqeQ12lqXIIKlAFvl1ZcGoCaNRgtaEKXN3qLZ6j3xZCT-d65zQdAq32ZN2-UtjhD3AscJLk9kF7rMM1yC2OI07aEoxxj0TarP2U_9bTg4QGDPUwTI4TmCwbj67qwcD6W43el-NmJA62bqOKswlstAobRlWXGQDEiqUQp6LJ41Uyg5hnTTpLGyHSMgkFne0OnwSq12bs0HttjRxLLK_md0vg8VDKGy_pqct4DoZli_UsXuT3hcEH9ng9L-a727OoJ3CESgJFFRNlnoiiLMvLjIs0Kb4mkP_p8BAw0J-6_PgEvufOhA.aw3[..]; HttpOnly; Path=/; SameSite=Lax
+ session=.eJyVkUFOwzAQRe-SNUGxm8RJDoBEEaxAlCJkTeNJY5HYkT1tVRB3xw0NLbBiY_k__T-eGb9HsKFWertxNUZV1NkauuhipG9_ce1dI8m-ogmQJbxhwGDFeZEAy9OCKSVYljERzqTmTDRJkfOQG9D1PqqeQ12lqXIIKlAFvl1ZcGoCaNRgtaEKXN3qLZ6j3xZCT-d65zQdAq32ZN2-UtjhD3AscJLk9kF7rMM1yC2OI07aEoxxj0TarP2U_9bTg4QGDPUwTI4TmCwbj67qwcD6W43el-NmJA62bqOKswlstAobRlWXGQDEiqUQp6LJ41Uyg5hnTTpLGyHSMgkFne0OnwSq12bs0HttjRxLLK_md0vg8VDKGy_pqct4DoZli_UsXuT3hcEH9ng9L-a727OoJ3CESgJFFRNlnoiiLMvLjIs0Kb4mkP_p8BAw0J-6_PgEvufOhA.aw4A_g.paQKdoTE7PyM_DXb74wZjjUgdvk; HttpOnly; Path=/; SameSite=Lax
```

at body, line 23, column 97, char 1406: expected "…jMjE3ZjA4NjIi.aw⟨3⟩", got "…jMjE3ZjA4NjIi.aw⟨4⟩A_g.kXK_3lbtGMH9…"

body:

```diff
  ⋮
      <link href="/static/css/hookwise-console.css?v=5eb33b94e179" rel="stylesheet">
      <meta name="hookwise-logo-url" content="/static/img/logo.png?v=6bac096cb166">
      <meta name="hookwise-ticket-url-template" content="http://127.0.0.1:38923/v4_6_release/services/system_io/Service/fv_sr100_request.rails?service_recid={ticket_id}">
-     <meta name="csrf-token" content="IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw3[..]">
+     <meta name="csrf-token" content="IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw4A_g.kXK_3lbtGMH95XoO2BI6I4zJiwU">
      <meta name="hw-account" content="[..]">
      
      <meta name="hw-perms" content="audit:read dashboard:read endpoint:archive endpoint:read endpoint:test endpoint:write history:delete history:read history:retry secret:reveal secret:rotate settings:read settings:write tenantmap:read tenantmap:write user:manage user:read">
  ⋮
  </head>
  
  <body class="" hx-boost="true"
-     hx-headers='{"X-CSRFToken": "IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw3[..]"}'>
+     hx-headers='{"X-CSRFToken": "IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw4A_g.kXK_3lbtGMH95XoO2BI6I4zJiwU"}'>
      
      
  <svg xmlns="http://www.w3.org/2000/svg" class="hw-sprite" aria-hidden="true" focusable="false">
  ⋮
                  </a>
                  
                  <form action="/logout" method="POST" hx-boost="false" style="display: contents">
-                     <input type="hidden" name="csrf_token" value="IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw3[..]">
+                     <input type="hidden" name="csrf_token" value="IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw4A_g.kXK_3lbtGMH95XoO2BI6I4zJiwU">
                      <button type="submit" class="nav-link nav-logout">
                          
  <svg class="nav-icon" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true" focusable="false">
  ⋮
  </section>
  
  <form method="post" hx-boost="false" class="glass-card p-4 mb-4">
-   <input type="hidden" name="csrf_token" value="IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw3[..]">
+   <input type="hidden" name="csrf_token" value="IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw4A_g.kXK_3lbtGMH95XoO2BI6I4zJiwU">
    <input type="hidden" name="test_token" value="">
    <div class="d-flex flex-wrap justify-content-between align-items-center gap-2 mb-2">
      <label for="test-payload" class="form-label mb-0">Eingehende JSON-Payload</label>
  ⋮
```

### 635-fwd-test-disabled-endpoint

Arguments: `POST /customer-webhooks/00000000-0000-4000-8000-000000000604/test`

at header set-cookie, line 1, column 467, char 466: expected "…J-6_PgEvufOhA.aw⟨3⟩", got "…J-6_PgEvufOhA.aw⟨4⟩A_g.paQKdoTE7PyM…"

header set-cookie:

```diff
- session=.eJyVkUFOwzAQRe-SNUGxm8RJDoBEEaxAlCJkTeNJY5HYkT1tVRB3xw0NLbBiY_k__T-eGb9HsKFWertxNUZV1NkauuhipG9_ce1dI8m-ogmQJbxhwGDFeZEAy9OCKSVYljERzqTmTDRJkfOQG9D1PqqeQ12lqXIIKlAFvl1ZcGoCaNRgtaEKXN3qLZ6j3xZCT-d65zQdAq32ZN2-UtjhD3AscJLk9kF7rMM1yC2OI07aEoxxj0TarP2U_9bTg4QGDPUwTI4TmCwbj67qwcD6W43el-NmJA62bqOKswlstAobRlWXGQDEiqUQp6LJ41Uyg5hnTTpLGyHSMgkFne0OnwSq12bs0HttjRxLLK_md0vg8VDKGy_pqct4DoZli_UsXuT3hcEH9ng9L-a727OoJ3CESgJFFRNlnoiiLMvLjIs0Kb4mkP_p8BAw0J-6_PgEvufOhA.aw3[..]; HttpOnly; Path=/; SameSite=Lax
+ session=.eJyVkUFOwzAQRe-SNUGxm8RJDoBEEaxAlCJkTeNJY5HYkT1tVRB3xw0NLbBiY_k__T-eGb9HsKFWertxNUZV1NkauuhipG9_ce1dI8m-ogmQJbxhwGDFeZEAy9OCKSVYljERzqTmTDRJkfOQG9D1PqqeQ12lqXIIKlAFvl1ZcGoCaNRgtaEKXN3qLZ6j3xZCT-d65zQdAq32ZN2-UtjhD3AscJLk9kF7rMM1yC2OI07aEoxxj0TarP2U_9bTg4QGDPUwTI4TmCwbj67qwcD6W43el-NmJA62bqOKswlstAobRlWXGQDEiqUQp6LJ41Uyg5hnTTpLGyHSMgkFne0OnwSq12bs0HttjRxLLK_md0vg8VDKGy_pqct4DoZli_UsXuT3hcEH9ng9L-a727OoJ3CESgJFFRNlnoiiLMvLjIs0Kb4mkP_p8BAw0J-6_PgEvufOhA.aw4A_g.paQKdoTE7PyM_DXb74wZjjUgdvk; HttpOnly; Path=/; SameSite=Lax
```

at body, line 23, column 97, char 1406: expected "…jMjE3ZjA4NjIi.aw⟨3⟩", got "…jMjE3ZjA4NjIi.aw⟨4⟩A_g.kXK_3lbtGMH9…"

body:

```diff
  ⋮
      <link href="/static/css/hookwise-console.css?v=5eb33b94e179" rel="stylesheet">
      <meta name="hookwise-logo-url" content="/static/img/logo.png?v=6bac096cb166">
      <meta name="hookwise-ticket-url-template" content="http://127.0.0.1:38923/v4_6_release/services/system_io/Service/fv_sr100_request.rails?service_recid={ticket_id}">
-     <meta name="csrf-token" content="IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw3[..]">
+     <meta name="csrf-token" content="IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw4A_g.kXK_3lbtGMH95XoO2BI6I4zJiwU">
      <meta name="hw-account" content="[..]">
      
      <meta name="hw-perms" content="audit:read dashboard:read endpoint:archive endpoint:read endpoint:test endpoint:write history:delete history:read history:retry secret:reveal secret:rotate settings:read settings:write tenantmap:read tenantmap:write user:manage user:read">
  ⋮
  </head>
  
  <body class="" hx-boost="true"
-     hx-headers='{"X-CSRFToken": "IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw3[..]"}'>
+     hx-headers='{"X-CSRFToken": "IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw4A_g.kXK_3lbtGMH95XoO2BI6I4zJiwU"}'>
      
      
  <svg xmlns="http://www.w3.org/2000/svg" class="hw-sprite" aria-hidden="true" focusable="false">
  ⋮
                  </a>
                  
                  <form action="/logout" method="POST" hx-boost="false" style="display: contents">
-                     <input type="hidden" name="csrf_token" value="IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw3[..]">
+                     <input type="hidden" name="csrf_token" value="IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw4A_g.kXK_3lbtGMH95XoO2BI6I4zJiwU">
                      <button type="submit" class="nav-link nav-logout">
                          
  <svg class="nav-icon" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true" focusable="false">
  ⋮
  </section>
  
  <form method="post" hx-boost="false" class="glass-card p-4 mb-4">
-   <input type="hidden" name="csrf_token" value="IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw3[..]">
+   <input type="hidden" name="csrf_token" value="IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw4A_g.kXK_3lbtGMH95XoO2BI6I4zJiwU">
    <input type="hidden" name="test_token" value="">
    <div class="d-flex flex-wrap justify-content-between align-items-center gap-2 mb-2">
      <label for="test-payload" class="form-label mb-0">Eingehende JSON-Payload</label>
  ⋮
```

### 636-fwd-test-paused-connector

Arguments: `POST /customer-webhooks/00000000-0000-4000-8000-000000000602/test`

at header set-cookie, line 1, column 467, char 466: expected "…J-6_PgEvufOhA.aw⟨3⟩", got "…J-6_PgEvufOhA.aw⟨4⟩A_w.IhdPwAUPt34Z…"

header set-cookie:

```diff
- session=.eJyVkUFOwzAQRe-SNUGxm8RJDoBEEaxAlCJkTeNJY5HYkT1tVRB3xw0NLbBiY_k__T-eGb9HsKFWertxNUZV1NkauuhipG9_ce1dI8m-ogmQJbxhwGDFeZEAy9OCKSVYljERzqTmTDRJkfOQG9D1PqqeQ12lqXIIKlAFvl1ZcGoCaNRgtaEKXN3qLZ6j3xZCT-d65zQdAq32ZN2-UtjhD3AscJLk9kF7rMM1yC2OI07aEoxxj0TarP2U_9bTg4QGDPUwTI4TmCwbj67qwcD6W43el-NmJA62bqOKswlstAobRlWXGQDEiqUQp6LJ41Uyg5hnTTpLGyHSMgkFne0OnwSq12bs0HttjRxLLK_md0vg8VDKGy_pqct4DoZli_UsXuT3hcEH9ng9L-a727OoJ3CESgJFFRNlnoiiLMvLjIs0Kb4mkP_p8BAw0J-6_PgEvufOhA.aw3[..]; HttpOnly; Path=/; SameSite=Lax
+ session=.eJyVkUFOwzAQRe-SNUGxm8RJDoBEEaxAlCJkTeNJY5HYkT1tVRB3xw0NLbBiY_k__T-eGb9HsKFWertxNUZV1NkauuhipG9_ce1dI8m-ogmQJbxhwGDFeZEAy9OCKSVYljERzqTmTDRJkfOQG9D1PqqeQ12lqXIIKlAFvl1ZcGoCaNRgtaEKXN3qLZ6j3xZCT-d65zQdAq32ZN2-UtjhD3AscJLk9kF7rMM1yC2OI07aEoxxj0TarP2U_9bTg4QGDPUwTI4TmCwbj67qwcD6W43el-NmJA62bqOKswlstAobRlWXGQDEiqUQp6LJ41Uyg5hnTTpLGyHSMgkFne0OnwSq12bs0HttjRxLLK_md0vg8VDKGy_pqct4DoZli_UsXuT3hcEH9ng9L-a727OoJ3CESgJFFRNlnoiiLMvLjIs0Kb4mkP_p8BAw0J-6_PgEvufOhA.aw4A_w.IhdPwAUPt34ZoKOnW4Crp-vRO04; HttpOnly; Path=/; SameSite=Lax
```

at body, line 23, column 97, char 1406: expected "…jMjE3ZjA4NjIi.aw⟨3⟩", got "…jMjE3ZjA4NjIi.aw⟨4⟩A_w.cYiBE5qH5Jrv…"

body:

```diff
  ⋮
      <link href="/static/css/hookwise-console.css?v=5eb33b94e179" rel="stylesheet">
      <meta name="hookwise-logo-url" content="/static/img/logo.png?v=6bac096cb166">
      <meta name="hookwise-ticket-url-template" content="http://127.0.0.1:38923/v4_6_release/services/system_io/Service/fv_sr100_request.rails?service_recid={ticket_id}">
-     <meta name="csrf-token" content="IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw3[..]">
+     <meta name="csrf-token" content="IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw4A_w.cYiBE5qH5Jrv3mLuGXQkxdCo00U">
      <meta name="hw-account" content="[..]">
      
      <meta name="hw-perms" content="audit:read dashboard:read endpoint:archive endpoint:read endpoint:test endpoint:write history:delete history:read history:retry secret:reveal secret:rotate settings:read settings:write tenantmap:read tenantmap:write user:manage user:read">
  ⋮
  </head>
  
  <body class="" hx-boost="true"
-     hx-headers='{"X-CSRFToken": "IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw3[..]"}'>
+     hx-headers='{"X-CSRFToken": "IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw4A_w.cYiBE5qH5Jrv3mLuGXQkxdCo00U"}'>
      
      
  <svg xmlns="http://www.w3.org/2000/svg" class="hw-sprite" aria-hidden="true" focusable="false">
  ⋮
                  </a>
                  
                  <form action="/logout" method="POST" hx-boost="false" style="display: contents">
-                     <input type="hidden" name="csrf_token" value="IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw3[..]">
+                     <input type="hidden" name="csrf_token" value="IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw4A_w.cYiBE5qH5Jrv3mLuGXQkxdCo00U">
                      <button type="submit" class="nav-link nav-logout">
                          
  <svg class="nav-icon" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true" focusable="false">
  ⋮
  </section>
  
  <form method="post" hx-boost="false" class="glass-card p-4 mb-4">
-   <input type="hidden" name="csrf_token" value="IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw3[..]">
+   <input type="hidden" name="csrf_token" value="IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw4A_w.cYiBE5qH5Jrv3mLuGXQkxdCo00U">
    <input type="hidden" name="test_token" value="">
    <div class="d-flex flex-wrap justify-content-between align-items-center gap-2 mb-2">
      <label for="test-payload" class="form-label mb-0">Eingehende JSON-Payload</label>
  ⋮
```

### 637-fwd-test-send-unconfirmed

Arguments: `POST /customer-webhooks/00000000-0000-4000-8000-000000000601/test`

at header set-cookie, line 1, column 584, char 583: expected "…X9VeX5L89lFDE.aw⟨3⟩", got "…X9VeX5L89lFDE.aw⟨4⟩A_w.jQpMT7bDeXq4…"

header set-cookie:

```diff
- session=.eJyVUctu2zAQ_Beeo4Kk9f6AAnXRnlo0TREQK3JlCZVJgaRspIb_vSvVip3kUISHBWewj9mdE4Mpdiq4yWtkNRuchoHdLeyft7QOvlXR_UZLpOCyFSCgkbLkIPK0FMYUIstEQZFrKYqWl7mkutb5I3jT252KGKJqIOoOA6tPjF9esoR0DuUKl5dzwepfjAu5SbO8KCtotMH2NWaP57dzFqnvGHNiO7ToIfaONhR3LESIU1AjxI42pk0OMEzzRf4r50xyRvT7MIuHyfSx9giGWhgIXeNI5kqgNaPrbazB664_4C31OmVe6xYffR_ngq4P0fmn2uCAL4hLgyuM_olwQE1fggdcnF2xo4VxwTHSGcNa_4zXgREt2LiHcc24EmvKFNDXe7Cwe0ZL7uPlMgpHp-muUqzE1Bu6LRpdZQCQGJFCkhZtnjR8A4nM2nSTtkWRVpwaejfMToDZ93ZRGALZppYWDx-3Xx9AJmOlPgcVfw6ZzMGK7H63Se7zb6XF7-LHp225PX65KSW3fUSjIJL5RZVzsrOqPmSySHn5bwP1HoVzgYX9VeX5L89lFDE.aw3[..]; HttpOnly; Path=/; SameSite=Lax
+ session=.eJyVUctu2zAQ_Beeo4Kk9f6AAnXRnlo0TREQK3JlCZVJgaRspIb_vSvVip3kUISHBWewj9mdE4Mpdiq4yWtkNRuchoHdLeyft7QOvlXR_UZLpOCyFSCgkbLkIPK0FMYUIstEQZFrKYqWl7mkutb5I3jT252KGKJqIOoOA6tPjF9esoR0DuUKl5dzwepfjAu5SbO8KCtotMH2NWaP57dzFqnvGHNiO7ToIfaONhR3LESIU1AjxI42pk0OMEzzRf4r50xyRvT7MIuHyfSx9giGWhgIXeNI5kqgNaPrbazB664_4C31OmVe6xYffR_ngq4P0fmn2uCAL4hLgyuM_olwQE1fggdcnF2xo4VxwTHSGcNa_4zXgREt2LiHcc24EmvKFNDXe7Cwe0ZL7uPlMgpHp-muUqzE1Bu6LRpdZQCQGJFCkhZtnjR8A4nM2nSTtkWRVpwaejfMToDZ93ZRGALZppYWDx-3Xx9AJmOlPgcVfw6ZzMGK7H63Se7zb6XF7-LHp225PX65KSW3fUSjIJL5RZVzsrOqPmSySHn5bwP1HoVzgYX9VeX5L89lFDE.aw4A_w.jQpMT7bDeXq458P6R8VxyFu8BSg; HttpOnly; Path=/; SameSite=Lax
```

at body, line 23, column 97, char 1406: expected "…jMjE3ZjA4NjIi.aw⟨3⟩", got "…jMjE3ZjA4NjIi.aw⟨4⟩A_w.cYiBE5qH5Jrv…"

body:

```diff
  ⋮
      <link href="/static/css/hookwise-console.css?v=5eb33b94e179" rel="stylesheet">
      <meta name="hookwise-logo-url" content="/static/img/logo.png?v=6bac096cb166">
      <meta name="hookwise-ticket-url-template" content="http://127.0.0.1:38923/v4_6_release/services/system_io/Service/fv_sr100_request.rails?service_recid={ticket_id}">
-     <meta name="csrf-token" content="IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw3[..]">
+     <meta name="csrf-token" content="IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw4A_w.cYiBE5qH5Jrv3mLuGXQkxdCo00U">
      <meta name="hw-account" content="[..]">
      
      <meta name="hw-perms" content="audit:read dashboard:read endpoint:archive endpoint:read endpoint:test endpoint:write history:delete history:read history:retry secret:reveal secret:rotate settings:read settings:write tenantmap:read tenantmap:write user:manage user:read">
  ⋮
  </head>
  
  <body class="" hx-boost="true"
-     hx-headers='{"X-CSRFToken": "IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw3[..]"}'>
+     hx-headers='{"X-CSRFToken": "IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw4A_w.cYiBE5qH5Jrv3mLuGXQkxdCo00U"}'>
      
      
  <svg xmlns="http://www.w3.org/2000/svg" class="hw-sprite" aria-hidden="true" focusable="false">
  ⋮
                  </a>
                  
                  <form action="/logout" method="POST" hx-boost="false" style="display: contents">
-                     <input type="hidden" name="csrf_token" value="IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw3[..]">
+                     <input type="hidden" name="csrf_token" value="IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw4A_w.cYiBE5qH5Jrv3mLuGXQkxdCo00U">
                      <button type="submit" class="nav-link nav-logout">
                          
  <svg class="nav-icon" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true" focusable="false">
  ⋮
  </section>
  
  <form method="post" hx-boost="false" class="glass-card p-4 mb-4">
-   <input type="hidden" name="csrf_token" value="IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw3[..]">
+   <input type="hidden" name="csrf_token" value="IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw4A_w.cYiBE5qH5Jrv3mLuGXQkxdCo00U">
    <input type="hidden" name="test_token" value="0123456789abcdef0123456789abcdef">
    <div class="d-flex flex-wrap justify-content-between align-items-center gap-2 mb-2">
      <label for="test-payload" class="form-label mb-0">Eingehende JSON-Payload</label>
  ⋮
```

### 638-fwd-test-send-no-token

Arguments: `POST /customer-webhooks/00000000-0000-4000-8000-000000000601/test`

at header set-cookie, line 1, column 467, char 466: expected "…J-6_PgEvufOhA.aw⟨3⟩", got "…J-6_PgEvufOhA.aw⟨4⟩BAA.MtcrVsIRmtT7…"

header set-cookie:

```diff
- session=.eJyVkUFOwzAQRe-SNUGxm8RJDoBEEaxAlCJkTeNJY5HYkT1tVRB3xw0NLbBiY_k__T-eGb9HsKFWertxNUZV1NkauuhipG9_ce1dI8m-ogmQJbxhwGDFeZEAy9OCKSVYljERzqTmTDRJkfOQG9D1PqqeQ12lqXIIKlAFvl1ZcGoCaNRgtaEKXN3qLZ6j3xZCT-d65zQdAq32ZN2-UtjhD3AscJLk9kF7rMM1yC2OI07aEoxxj0TarP2U_9bTg4QGDPUwTI4TmCwbj67qwcD6W43el-NmJA62bqOKswlstAobRlWXGQDEiqUQp6LJ41Uyg5hnTTpLGyHSMgkFne0OnwSq12bs0HttjRxLLK_md0vg8VDKGy_pqct4DoZli_UsXuT3hcEH9ng9L-a727OoJ3CESgJFFRNlnoiiLMvLjIs0Kb4mkP_p8BAw0J-6_PgEvufOhA.aw3[..]; HttpOnly; Path=/; SameSite=Lax
+ session=.eJyVkUFOwzAQRe-SNUGxm8RJDoBEEaxAlCJkTeNJY5HYkT1tVRB3xw0NLbBiY_k__T-eGb9HsKFWertxNUZV1NkauuhipG9_ce1dI8m-ogmQJbxhwGDFeZEAy9OCKSVYljERzqTmTDRJkfOQG9D1PqqeQ12lqXIIKlAFvl1ZcGoCaNRgtaEKXN3qLZ6j3xZCT-d65zQdAq32ZN2-UtjhD3AscJLk9kF7rMM1yC2OI07aEoxxj0TarP2U_9bTg4QGDPUwTI4TmCwbj67qwcD6W43el-NmJA62bqOKswlstAobRlWXGQDEiqUQp6LJ41Uyg5hnTTpLGyHSMgkFne0OnwSq12bs0HttjRxLLK_md0vg8VDKGy_pqct4DoZli_UsXuT3hcEH9ng9L-a727OoJ3CESgJFFRNlnoiiLMvLjIs0Kb4mkP_p8BAw0J-6_PgEvufOhA.aw4BAA.MtcrVsIRmtT7ORux1VQ4dENMKgk; HttpOnly; Path=/; SameSite=Lax
```

at body, line 23, column 97, char 1406: expected "…jMjE3ZjA4NjIi.aw⟨3⟩", got "…jMjE3ZjA4NjIi.aw⟨4⟩BAA.6WbemrTLuRQx…"

body:

```diff
  ⋮
      <link href="/static/css/hookwise-console.css?v=5eb33b94e179" rel="stylesheet">
      <meta name="hookwise-logo-url" content="/static/img/logo.png?v=6bac096cb166">
      <meta name="hookwise-ticket-url-template" content="http://127.0.0.1:38923/v4_6_release/services/system_io/Service/fv_sr100_request.rails?service_recid={ticket_id}">
-     <meta name="csrf-token" content="IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw3[..]">
+     <meta name="csrf-token" content="IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw4BAA.6WbemrTLuRQxUZbCz5Hj5NhKV2I">
      <meta name="hw-account" content="[..]">
      
      <meta name="hw-perms" content="audit:read dashboard:read endpoint:archive endpoint:read endpoint:test endpoint:write history:delete history:read history:retry secret:reveal secret:rotate settings:read settings:write tenantmap:read tenantmap:write user:manage user:read">
  ⋮
  </head>
  
  <body class="" hx-boost="true"
-     hx-headers='{"X-CSRFToken": "IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw3[..]"}'>
+     hx-headers='{"X-CSRFToken": "IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw4BAA.6WbemrTLuRQxUZbCz5Hj5NhKV2I"}'>
      
      
  <svg xmlns="http://www.w3.org/2000/svg" class="hw-sprite" aria-hidden="true" focusable="false">
  ⋮
                  </a>
                  
                  <form action="/logout" method="POST" hx-boost="false" style="display: contents">
-                     <input type="hidden" name="csrf_token" value="IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw3[..]">
+                     <input type="hidden" name="csrf_token" value="IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw4BAA.6WbemrTLuRQxUZbCz5Hj5NhKV2I">
                      <button type="submit" class="nav-link nav-logout">
                          
  <svg class="nav-icon" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true" focusable="false">
  ⋮
  </section>
  
  <form method="post" hx-boost="false" class="glass-card p-4 mb-4">
-   <input type="hidden" name="csrf_token" value="IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw3[..]">
+   <input type="hidden" name="csrf_token" value="IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw4BAA.6WbemrTLuRQxUZbCz5Hj5NhKV2I">
    <input type="hidden" name="test_token" value="">
    <div class="d-flex flex-wrap justify-content-between align-items-center gap-2 mb-2">
      <label for="test-payload" class="form-label mb-0">Eingehende JSON-Payload</label>
  ⋮
```

### 639-fwd-test-send

Arguments: `POST /customer-webhooks/00000000-0000-4000-8000-000000000601/test`

at header set-cookie, line 1, column 693, char 692: expected "…auovK0z9c5EQU.aw⟨3⟩", got "…auovK0z9c5EQU.aw⟨4⟩BAA.0Hcz3Zlgv3jb…"

header set-cookie:

```diff
- session=.eJyVU01v2zAM_SuGznUgOf4-7jBgGbZTt3ZdA4OR6MSILQWSnKAN8t9Hu3GTtYeiAiz7PZDU46N8ZFXdgtugY-XfIws8vZjrpUTn2A2Lglt0_rl3Htu212vUwd7YNXZot34W3Bm7RRv0WgVfEHzw2HNeyxVajZuOYhU9v9E60GrGlqflDYPebypneiuRlaw1Elr2wj6_p6WzdeXNFjWRgke1AAGrKMo5iDTOhVKZSBKR0c5lJLKa52lEebWxB7Cq0evKk_xqBV6OHR4ZP69w3OJhyyc4rpSLwQIuonmcpFlewEoqrN9iOuXDkOXpvZSxm08oOTLyHC34xpAJ4oY5D7531Q78hkwhGXto-8G0D-WcSM4ObTdMmhxXjS8tgqISii7AypDMiUCtdqbRvgQrN80er6m3IUNb1_hgGz8kbBrnjX0qFbb4H3EucIHePhF2KOmT4B7H4U_YUMM4Yu_JRjflv-LpQI8atO9gN0VciCmkd2jLDjSsX9EYuzw7U-HOSPI1EhPRN4q8RSWLBABCJWII46xOwxWfQxgldTyP6yyLC04FrWmHSYDqGj0qdI7GVo0lHr4ufj5AFO6K6rur_J82iVLQIrlfz8P79DbX-EvcfVvki8OPq1SatvWoKqD_UmRFymmcRTFLoizm-UsH1WcUDgkauovK0z9c5EQU.aw3[..]; HttpOnly; Path=/; SameSite=Lax
+ session=.eJyVU01v2zAM_SuGznUgOf4-7jBgGbZTt3ZdA4OR6MSILQWSnKAN8t9Hu3GTtYeiAiz7PZDU46N8ZFXdgtugY-XfIws8vZjrpUTn2A2Lglt0_rl3Htu212vUwd7YNXZot34W3Bm7RRv0WgVfEHzw2HNeyxVajZuOYhU9v9E60GrGlqflDYPebypneiuRlaw1Elr2wj6_p6WzdeXNFjWRgke1AAGrKMo5iDTOhVKZSBKR0c5lJLKa52lEebWxB7Cq0evKk_xqBV6OHR4ZP69w3OJhyyc4rpSLwQIuonmcpFlewEoqrN9iOuXDkOXpvZSxm08oOTLyHC34xpAJ4oY5D7531Q78hkwhGXto-8G0D-WcSM4ObTdMmhxXjS8tgqISii7AypDMiUCtdqbRvgQrN80er6m3IUNb1_hgGz8kbBrnjX0qFbb4H3EucIHePhF2KOmT4B7H4U_YUMM4Yu_JRjflv-LpQI8atO9gN0VciCmkd2jLDjSsX9EYuzw7U-HOSPI1EhPRN4q8RSWLBABCJWII46xOwxWfQxgldTyP6yyLC04FrWmHSYDqGj0qdI7GVo0lHr4ufj5AFO6K6rur_J82iVLQIrlfz8P79DbX-EvcfVvki8OPq1SatvWoKqD_UmRFymmcRTFLoizm-UsH1WcUDgkauovK0z9c5EQU.aw4BAA.0Hcz3Zlgv3jbM7F77J2ESOmpI84; HttpOnly; Path=/; SameSite=Lax
```

### 640-fwd-test-send-not-eligible

Arguments: `POST /customer-webhooks/00000000-0000-4000-8000-000000000601/test`

at header set-cookie, line 1, column 584, char 583: expected "…X9VeX5L89lFDE.aw⟨3⟩", got "…X9VeX5L89lFDE.aw⟨4⟩BAA.ABdwWogmY4CB…"

header set-cookie:

```diff
- session=.eJyVUctu2zAQ_Beeo4Kk9f6AAnXRnlo0TREQK3JlCZVJgaRspIb_vSvVip3kUISHBWewj9mdE4Mpdiq4yWtkNRuchoHdLeyft7QOvlXR_UZLpOCyFSCgkbLkIPK0FMYUIstEQZFrKYqWl7mkutb5I3jT252KGKJqIOoOA6tPjF9esoR0DuUKl5dzwepfjAu5SbO8KCtotMH2NWaP57dzFqnvGHNiO7ToIfaONhR3LESIU1AjxI42pk0OMEzzRf4r50xyRvT7MIuHyfSx9giGWhgIXeNI5kqgNaPrbazB664_4C31OmVe6xYffR_ngq4P0fmn2uCAL4hLgyuM_olwQE1fggdcnF2xo4VxwTHSGcNa_4zXgREt2LiHcc24EmvKFNDXe7Cwe0ZL7uPlMgpHp-muUqzE1Bu6LRpdZQCQGJFCkhZtnjR8A4nM2nSTtkWRVpwaejfMToDZ93ZRGALZppYWDx-3Xx9AJmOlPgcVfw6ZzMGK7H63Se7zb6XF7-LHp225PX65KSW3fUSjIJL5RZVzsrOqPmSySHn5bwP1HoVzgYX9VeX5L89lFDE.aw3[..]; HttpOnly; Path=/; SameSite=Lax
+ session=.eJyVUctu2zAQ_Beeo4Kk9f6AAnXRnlo0TREQK3JlCZVJgaRspIb_vSvVip3kUISHBWewj9mdE4Mpdiq4yWtkNRuchoHdLeyft7QOvlXR_UZLpOCyFSCgkbLkIPK0FMYUIstEQZFrKYqWl7mkutb5I3jT252KGKJqIOoOA6tPjF9esoR0DuUKl5dzwepfjAu5SbO8KCtotMH2NWaP57dzFqnvGHNiO7ToIfaONhR3LESIU1AjxI42pk0OMEzzRf4r50xyRvT7MIuHyfSx9giGWhgIXeNI5kqgNaPrbazB664_4C31OmVe6xYffR_ngq4P0fmn2uCAL4hLgyuM_olwQE1fggdcnF2xo4VxwTHSGcNa_4zXgREt2LiHcc24EmvKFNDXe7Cwe0ZL7uPlMgpHp-muUqzE1Bu6LRpdZQCQGJFCkhZtnjR8A4nM2nSTtkWRVpwaejfMToDZ93ZRGALZppYWDx-3Xx9AJmOlPgcVfw6ZzMGK7H63Se7zb6XF7-LHp225PX65KSW3fUSjIJL5RZVzsrOqPmSySHn5bwP1HoVzgYX9VeX5L89lFDE.aw4BAA.ABdwWogmY4CBlmpS80LpP1Abavc; HttpOnly; Path=/; SameSite=Lax
```

at body, line 23, column 97, char 1406: expected "…jMjE3ZjA4NjIi.aw⟨3⟩", got "…jMjE3ZjA4NjIi.aw⟨4⟩BAA.6WbemrTLuRQx…"

body:

```diff
  ⋮
      <link href="/static/css/hookwise-console.css?v=5eb33b94e179" rel="stylesheet">
      <meta name="hookwise-logo-url" content="/static/img/logo.png?v=6bac096cb166">
      <meta name="hookwise-ticket-url-template" content="http://127.0.0.1:38923/v4_6_release/services/system_io/Service/fv_sr100_request.rails?service_recid={ticket_id}">
-     <meta name="csrf-token" content="IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw3[..]">
+     <meta name="csrf-token" content="IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw4BAA.6WbemrTLuRQxUZbCz5Hj5NhKV2I">
      <meta name="hw-account" content="[..]">
      
      <meta name="hw-perms" content="audit:read dashboard:read endpoint:archive endpoint:read endpoint:test endpoint:write history:delete history:read history:retry secret:reveal secret:rotate settings:read settings:write tenantmap:read tenantmap:write user:manage user:read">
  ⋮
  </head>
  
  <body class="" hx-boost="true"
-     hx-headers='{"X-CSRFToken": "IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw3[..]"}'>
+     hx-headers='{"X-CSRFToken": "IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw4BAA.6WbemrTLuRQxUZbCz5Hj5NhKV2I"}'>
      
      
  <svg xmlns="http://www.w3.org/2000/svg" class="hw-sprite" aria-hidden="true" focusable="false">
  ⋮
                  </a>
                  
                  <form action="/logout" method="POST" hx-boost="false" style="display: contents">
-                     <input type="hidden" name="csrf_token" value="IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw3[..]">
+                     <input type="hidden" name="csrf_token" value="IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw4BAA.6WbemrTLuRQxUZbCz5Hj5NhKV2I">
                      <button type="submit" class="nav-link nav-logout">
                          
  <svg class="nav-icon" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true" focusable="false">
  ⋮
  </section>
  
  <form method="post" hx-boost="false" class="glass-card p-4 mb-4">
-   <input type="hidden" name="csrf_token" value="IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw3[..]">
+   <input type="hidden" name="csrf_token" value="IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw4BAA.6WbemrTLuRQxUZbCz5Hj5NhKV2I">
    <input type="hidden" name="test_token" value="0123456789abcdef0123456789abcdef">
    <div class="d-flex flex-wrap justify-content-between align-items-center gap-2 mb-2">
      <label for="test-payload" class="form-label mb-0">Eingehende JSON-Payload</label>
  ⋮
```

### 641-fwd-test-viewer-post

Arguments: `POST /customer-webhooks/00000000-0000-4000-8000-000000000601/test`

at header set-cookie, line 1, column 389, char 388: expected "…uf_X8_ALNfozv.aw⟨3⟩", got "…uf_X8_ALNfozv.aw⟨4⟩BAQ.P4z-pCqnraxe…"

header set-cookie:

```diff
- session=.eJyVj0FPxCAUhP8L560pXUqhNzXezKqbqAdjCIXHltgFFqira_zvdlebmHjyON_LzJv5QHLMvUh-jApQiwav5IAWJ3r4i1WKRmT_Am6CROFa07o2YDpCSKcZLQ03VU2ZqTsCuCLAmcaTL0DcJtQ-IS1T33kZdRtB6ukCTgdvXZ51b1P28X2WCXK2bpNmncFJl7cyfIPnn2gBwasetRWewWj1VJFVtVRsWRXSUFqQsiFFp7EuNGVlSSrSYUOn1OiH48pXC3uIp68pWe_EKWP9cI93b2EtiovNzeNypYfrcXclzy85dTasVnvl727xgZiw_2VNWcYMWsiMWtxwWjaMc37GmoYQShZoTBDFfzoeDU5uf_X8_ALNfozv.aw3[..]; HttpOnly; Path=/; SameSite=Lax
+ session=.eJyVj0FPxCAUhP8L560pXUqhNzXezKqbqAdjCIXHltgFFqira_zvdlebmHjyON_LzJv5QHLMvUh-jApQiwav5IAWJ3r4i1WKRmT_Am6CROFa07o2YDpCSKcZLQ03VU2ZqTsCuCLAmcaTL0DcJtQ-IS1T33kZdRtB6ukCTgdvXZ51b1P28X2WCXK2bpNmncFJl7cyfIPnn2gBwasetRWewWj1VJFVtVRsWRXSUFqQsiFFp7EuNGVlSSrSYUOn1OiH48pXC3uIp68pWe_EKWP9cI93b2EtiovNzeNypYfrcXclzy85dTasVnvl727xgZiw_2VNWcYMWsiMWtxwWjaMc37GmoYQShZoTBDFfzoeDU5uf_X8_ALNfozv.aw4BAQ.P4z-pCqnraxeAOHPupfezOj4nAY; HttpOnly; Path=/; SameSite=Lax
```

### 650-fwd-new-form-admin

Arguments: `GET /customer-webhooks/new`

at header set-cookie, line 1, column 467, char 466: expected "…J-6_PgEvufOhA.aw⟨3⟩", got "…J-6_PgEvufOhA.aw⟨4⟩BAg.mN8lrVnDBmfQ…"

header set-cookie:

```diff
- session=.eJyVkUFOwzAQRe-SNUGxm8RJDoBEEaxAlCJkTeNJY5HYkT1tVRB3xw0NLbBiY_k__T-eGb9HsKFWertxNUZV1NkauuhipG9_ce1dI8m-ogmQJbxhwGDFeZEAy9OCKSVYljERzqTmTDRJkfOQG9D1PqqeQ12lqXIIKlAFvl1ZcGoCaNRgtaEKXN3qLZ6j3xZCT-d65zQdAq32ZN2-UtjhD3AscJLk9kF7rMM1yC2OI07aEoxxj0TarP2U_9bTg4QGDPUwTI4TmCwbj67qwcD6W43el-NmJA62bqOKswlstAobRlWXGQDEiqUQp6LJ41Uyg5hnTTpLGyHSMgkFne0OnwSq12bs0HttjRxLLK_md0vg8VDKGy_pqct4DoZli_UsXuT3hcEH9ng9L-a727OoJ3CESgJFFRNlnoiiLMvLjIs0Kb4mkP_p8BAw0J-6_PgEvufOhA.aw3[..]; HttpOnly; Path=/; SameSite=Lax
+ session=.eJyVkUFOwzAQRe-SNUGxm8RJDoBEEaxAlCJkTeNJY5HYkT1tVRB3xw0NLbBiY_k__T-eGb9HsKFWertxNUZV1NkauuhipG9_ce1dI8m-ogmQJbxhwGDFeZEAy9OCKSVYljERzqTmTDRJkfOQG9D1PqqeQ12lqXIIKlAFvl1ZcGoCaNRgtaEKXN3qLZ6j3xZCT-d65zQdAq32ZN2-UtjhD3AscJLk9kF7rMM1yC2OI07aEoxxj0TarP2U_9bTg4QGDPUwTI4TmCwbj67qwcD6W43el-NmJA62bqOKswlstAobRlWXGQDEiqUQp6LJ41Uyg5hnTTpLGyHSMgkFne0OnwSq12bs0HttjRxLLK_md0vg8VDKGy_pqct4DoZli_UsXuT3hcEH9ng9L-a727OoJ3CESgJFFRNlnoiiLMvLjIs0Kb4mkP_p8BAw0J-6_PgEvufOhA.aw4BAg.mN8lrVnDBmfQdK4un61CKsOJAes; HttpOnly; Path=/; SameSite=Lax
```

at body, line 23, column 97, char 1422: expected "…jMjE3ZjA4NjIi.aw⟨3⟩", got "…jMjE3ZjA4NjIi.aw⟨4⟩BAg.836VMKRWTfaN…"

body:

```diff
  ⋮
      <link href="/static/css/hookwise-console.css?v=5eb33b94e179" rel="stylesheet">
      <meta name="hookwise-logo-url" content="/static/img/logo.png?v=6bac096cb166">
      <meta name="hookwise-ticket-url-template" content="http://127.0.0.1:38923/v4_6_release/services/system_io/Service/fv_sr100_request.rails?service_recid={ticket_id}">
-     <meta name="csrf-token" content="IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw3[..]">
+     <meta name="csrf-token" content="IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw4BAg.836VMKRWTfaNi9tg__2GR-8Od50">
      <meta name="hw-account" content="[..]">
      
      <meta name="hw-perms" content="audit:read dashboard:read endpoint:archive endpoint:read endpoint:test endpoint:write history:delete history:read history:retry secret:reveal secret:rotate settings:read settings:write tenantmap:read tenantmap:write user:manage user:read">
  ⋮
  </head>
  
  <body class="" hx-boost="true"
-     hx-headers='{"X-CSRFToken": "IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw3[..]"}'>
+     hx-headers='{"X-CSRFToken": "IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw4BAg.836VMKRWTfaNi9tg__2GR-8Od50"}'>
      
      
  <svg xmlns="http://www.w3.org/2000/svg" class="hw-sprite" aria-hidden="true" focusable="false">
  ⋮
                  </a>
                  
                  <form action="/logout" method="POST" hx-boost="false" style="display: contents">
-                     <input type="hidden" name="csrf_token" value="IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw3[..]">
+                     <input type="hidden" name="csrf_token" value="IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw4BAg.836VMKRWTfaNi9tg__2GR-8Od50">
                      <button type="submit" class="nav-link nav-logout">
                          
  <svg class="nav-icon" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true" focusable="false">
  ⋮
  <p class="text-secondary">Der Kunde übernimmt die weitere Alarmierung nach Empfang des Webhooks.</p></div>
  
  <form method="post" class="glass-card p-4" hx-boost="false">
-   <input type="hidden" name="csrf_token" value="IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw3[..]">
+   <input type="hidden" name="csrf_token" value="IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw4BAg.836VMKRWTfaNi9tg__2GR-8Od50">
    <input type="hidden" name="severity_filter_present" value="1">
    <input type="hidden" name="status_filter_present" value="1">
    <div class="row g-4">
  ⋮
```

### 651-fwd-new-form-viewer

Arguments: `GET /customer-webhooks/new`

at header set-cookie, line 1, column 389, char 388: expected "…uf_X8_ALNfozv.aw⟨3⟩", got "…uf_X8_ALNfozv.aw⟨4⟩BAg.S9EAqTIGDxnk…"

header set-cookie:

```diff
- session=.eJyVj0FPxCAUhP8L560pXUqhNzXezKqbqAdjCIXHltgFFqira_zvdlebmHjyON_LzJv5QHLMvUh-jApQiwav5IAWJ3r4i1WKRmT_Am6CROFa07o2YDpCSKcZLQ03VU2ZqTsCuCLAmcaTL0DcJtQ-IS1T33kZdRtB6ukCTgdvXZ51b1P28X2WCXK2bpNmncFJl7cyfIPnn2gBwasetRWewWj1VJFVtVRsWRXSUFqQsiFFp7EuNGVlSSrSYUOn1OiH48pXC3uIp68pWe_EKWP9cI93b2EtiovNzeNypYfrcXclzy85dTasVnvl727xgZiw_2VNWcYMWsiMWtxwWjaMc37GmoYQShZoTBDFfzoeDU5uf_X8_ALNfozv.aw3[..]; HttpOnly; Path=/; SameSite=Lax
+ session=.eJyVj0FPxCAUhP8L560pXUqhNzXezKqbqAdjCIXHltgFFqira_zvdlebmHjyON_LzJv5QHLMvUh-jApQiwav5IAWJ3r4i1WKRmT_Am6CROFa07o2YDpCSKcZLQ03VU2ZqTsCuCLAmcaTL0DcJtQ-IS1T33kZdRtB6ukCTgdvXZ51b1P28X2WCXK2bpNmncFJl7cyfIPnn2gBwasetRWewWj1VJFVtVRsWRXSUFqQsiFFp7EuNGVlSSrSYUOn1OiH48pXC3uIp68pWe_EKWP9cI93b2EtiovNzeNypYfrcXclzy85dTasVnvl727xgZiw_2VNWcYMWsiMWtxwWjaMc37GmoYQShZoTBDFfzoeDU5uf_X8_ALNfozv.aw4BAg.S9EAqTIGDxnk-1eZN_KwB7r_Jto; HttpOnly; Path=/; SameSite=Lax
```

at body, line 23, column 97, char 1422: expected "…lMTI0ZTk4ZDEi.aw⟨3⟩", got "…lMTI0ZTk4ZDEi.aw⟨4⟩BAg.3P5dy6PwvQ_T…"

body:

```diff
  ⋮
      <link href="/static/css/hookwise-console.css?v=5eb33b94e179" rel="stylesheet">
      <meta name="hookwise-logo-url" content="/static/img/logo.png?v=6bac096cb166">
      <meta name="hookwise-ticket-url-template" content="http://127.0.0.1:38923/v4_6_release/services/system_io/Service/fv_sr100_request.rails?service_recid={ticket_id}">
-     <meta name="csrf-token" content="IjRjMTVkNjU1ZmVmYjQ0NGJkODYwZjlmMjU2OGY1YjRlMTI0ZTk4ZDEi.aw3[..]">
+     <meta name="csrf-token" content="IjRjMTVkNjU1ZmVmYjQ0NGJkODYwZjlmMjU2OGY1YjRlMTI0ZTk4ZDEi.aw4BAg.3P5dy6PwvQ_TkXE6WQ4S4Po2A7I">
      <meta name="hw-account" content="[..]">
      
      <meta name="hw-perms" content="dashboard:read endpoint:read history:read settings:read tenantmap:read">
  ⋮
  </head>
  
  <body class="" hx-boost="true"
-     hx-headers='{"X-CSRFToken": "IjRjMTVkNjU1ZmVmYjQ0NGJkODYwZjlmMjU2OGY1YjRlMTI0ZTk4ZDEi.aw3[..]"}'>
+     hx-headers='{"X-CSRFToken": "IjRjMTVkNjU1ZmVmYjQ0NGJkODYwZjlmMjU2OGY1YjRlMTI0ZTk4ZDEi.aw4BAg.3P5dy6PwvQ_TkXE6WQ4S4Po2A7I"}'>
      
      
  <svg xmlns="http://www.w3.org/2000/svg" class="hw-sprite" aria-hidden="true" focusable="false">
  ⋮
                  </a>
                  
                  <form action="/logout" method="POST" hx-boost="false" style="display: contents">
-                     <input type="hidden" name="csrf_token" value="IjRjMTVkNjU1ZmVmYjQ0NGJkODYwZjlmMjU2OGY1YjRlMTI0ZTk4ZDEi.aw3[..]">
+                     <input type="hidden" name="csrf_token" value="IjRjMTVkNjU1ZmVmYjQ0NGJkODYwZjlmMjU2OGY1YjRlMTI0ZTk4ZDEi.aw4BAg.3P5dy6PwvQ_TkXE6WQ4S4Po2A7I">
                      <button type="submit" class="nav-link nav-logout">
                          
  <svg class="nav-icon" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true" focusable="false">
  ⋮
```

### 653-fwd-new-post-viewer

Arguments: `POST /customer-webhooks/new`

at header set-cookie, line 1, column 389, char 388: expected "…uf_X8_ALNfozv.aw⟨3⟩", got "…uf_X8_ALNfozv.aw⟨4⟩BAw.hWx3bmFaJ7Rn…"

header set-cookie:

```diff
- session=.eJyVj0FPxCAUhP8L560pXUqhNzXezKqbqAdjCIXHltgFFqira_zvdlebmHjyON_LzJv5QHLMvUh-jApQiwav5IAWJ3r4i1WKRmT_Am6CROFa07o2YDpCSKcZLQ03VU2ZqTsCuCLAmcaTL0DcJtQ-IS1T33kZdRtB6ukCTgdvXZ51b1P28X2WCXK2bpNmncFJl7cyfIPnn2gBwasetRWewWj1VJFVtVRsWRXSUFqQsiFFp7EuNGVlSSrSYUOn1OiH48pXC3uIp68pWe_EKWP9cI93b2EtiovNzeNypYfrcXclzy85dTasVnvl727xgZiw_2VNWcYMWsiMWtxwWjaMc37GmoYQShZoTBDFfzoeDU5uf_X8_ALNfozv.aw3[..]; HttpOnly; Path=/; SameSite=Lax
+ session=.eJyVj0FPxCAUhP8L560pXUqhNzXezKqbqAdjCIXHltgFFqira_zvdlebmHjyON_LzJv5QHLMvUh-jApQiwav5IAWJ3r4i1WKRmT_Am6CROFa07o2YDpCSKcZLQ03VU2ZqTsCuCLAmcaTL0DcJtQ-IS1T33kZdRtB6ukCTgdvXZ51b1P28X2WCXK2bpNmncFJl7cyfIPnn2gBwasetRWewWj1VJFVtVRsWRXSUFqQsiFFp7EuNGVlSSrSYUOn1OiH48pXC3uIp68pWe_EKWP9cI93b2EtiovNzeNypYfrcXclzy85dTasVnvl727xgZiw_2VNWcYMWsiMWtxwWjaMc37GmoYQShZoTBDFfzoeDU5uf_X8_ALNfozv.aw4BAw.hWx3bmFaJ7RnbkNcnklnqJen9ug; HttpOnly; Path=/; SameSite=Lax
```

### 654-fwd-new-post-admin

Arguments: `POST /customer-webhooks/new`

at header set-cookie, line 1, column 533, char 532: expected "…Ml5QvvwEuC-Z5.aw⟨3⟩", got "…Ml5QvvwEuC-Z5.aw⟨4⟩BAw.rNbTe0rztgU9…"

header set-cookie:

```diff
- session=.eJyVktFunDAQRX9l5ecQYS9g4AMidav2qVXTVCtr1h4Wq2Aje8gqjfLv9ZKQ3bZPfQHu0dzhztjPTHUDxB4ja388sw2lF4uz1hgju2F3PpwgGOuOG-2dQ00-bI4YJ7S6x0C3bP-yv2EwU6-in4NG1rLBaxjYK_31L9YxdIr8T3QJ8lx0HDgchKhz4FVRc2MkL0su0zPXgssuryuRfBOG8Zwy9TWW2oBgEjUp_MGnjCtAZyZvHbUQdG8f8Rr9XUIY6VqfgqWzobcxDfrUGhzwD_DW4CIpPCUdUafPJB9xGXHVnmCxRyRKO4yr_12vPyR04GiEaa24gLVkjhjaERwc39VSu3_bjMLJ6561gq9gtiZtGI1uSgDIDC8gK2RXZYd8C5kou2JbdFIWTZ4aBj-cDwnMaN2SMEbrnVpaPNztPj-AyKZGfYyKvg-lqMDx8v64ze6rL7XDr_zbh129O326skaCQGgUpDvFZVPlsm6a5rYUssjr1wnU_yQ8GxyMl5QvvwEuC-Z5.aw3[..]; HttpOnly; Path=/; SameSite=Lax
+ session=.eJyVktFunDAQRX9l5ecQYS9g4AMidav2qVXTVCtr1h4Wq2Aje8gqjfLv9ZKQ3bZPfQHu0dzhztjPTHUDxB4ja388sw2lF4uz1hgju2F3PpwgGOuOG-2dQ00-bI4YJ7S6x0C3bP-yv2EwU6-in4NG1rLBaxjYK_31L9YxdIr8T3QJ8lx0HDgchKhz4FVRc2MkL0su0zPXgssuryuRfBOG8Zwy9TWW2oBgEjUp_MGnjCtAZyZvHbUQdG8f8Rr9XUIY6VqfgqWzobcxDfrUGhzwD_DW4CIpPCUdUafPJB9xGXHVnmCxRyRKO4yr_12vPyR04GiEaa24gLVkjhjaERwc39VSu3_bjMLJ6561gq9gtiZtGI1uSgDIDC8gK2RXZYd8C5kou2JbdFIWTZ4aBj-cDwnMaN2SMEbrnVpaPNztPj-AyKZGfYyKvg-lqMDx8v64ze6rL7XDr_zbh129O326skaCQGgUpDvFZVPlsm6a5rYUssjr1wnU_yQ8GxyMl5QvvwEuC-Z5.aw4BAw.rNbTe0rztgU9W3DkQrQDxndTk7w; HttpOnly; Path=/; SameSite=Lax
```

### 655-fwd-new-http-url

Arguments: `POST /customer-webhooks/new`

at header set-cookie, line 1, column 467, char 466: expected "…J-6_PgEvufOhA.aw⟨3⟩", got "…J-6_PgEvufOhA.aw⟨4⟩BBA.Al_3MHrmnbhd…"

header set-cookie:

```diff
- session=.eJyVkUFOwzAQRe-SNUGxm8RJDoBEEaxAlCJkTeNJY5HYkT1tVRB3xw0NLbBiY_k__T-eGb9HsKFWertxNUZV1NkauuhipG9_ce1dI8m-ogmQJbxhwGDFeZEAy9OCKSVYljERzqTmTDRJkfOQG9D1PqqeQ12lqXIIKlAFvl1ZcGoCaNRgtaEKXN3qLZ6j3xZCT-d65zQdAq32ZN2-UtjhD3AscJLk9kF7rMM1yC2OI07aEoxxj0TarP2U_9bTg4QGDPUwTI4TmCwbj67qwcD6W43el-NmJA62bqOKswlstAobRlWXGQDEiqUQp6LJ41Uyg5hnTTpLGyHSMgkFne0OnwSq12bs0HttjRxLLK_md0vg8VDKGy_pqct4DoZli_UsXuT3hcEH9ng9L-a727OoJ3CESgJFFRNlnoiiLMvLjIs0Kb4mkP_p8BAw0J-6_PgEvufOhA.aw3[..]; HttpOnly; Path=/; SameSite=Lax
+ session=.eJyVkUFOwzAQRe-SNUGxm8RJDoBEEaxAlCJkTeNJY5HYkT1tVRB3xw0NLbBiY_k__T-eGb9HsKFWertxNUZV1NkauuhipG9_ce1dI8m-ogmQJbxhwGDFeZEAy9OCKSVYljERzqTmTDRJkfOQG9D1PqqeQ12lqXIIKlAFvl1ZcGoCaNRgtaEKXN3qLZ6j3xZCT-d65zQdAq32ZN2-UtjhD3AscJLk9kF7rMM1yC2OI07aEoxxj0TarP2U_9bTg4QGDPUwTI4TmCwbj67qwcD6W43el-NmJA62bqOKswlstAobRlWXGQDEiqUQp6LJ41Uyg5hnTTpLGyHSMgkFne0OnwSq12bs0HttjRxLLK_md0vg8VDKGy_pqct4DoZli_UsXuT3hcEH9ng9L-a727OoJ3CESgJFFRNlnoiiLMvLjIs0Kb4mkP_p8BAw0J-6_PgEvufOhA.aw4BBA.Al_3MHrmnbhd5ZkXshUfkMk1k4c; HttpOnly; Path=/; SameSite=Lax
```

at body, line 23, column 97, char 1422: expected "…jMjE3ZjA4NjIi.aw⟨3⟩", got "…jMjE3ZjA4NjIi.aw⟨4⟩BBA.okJYnDUbCwCX…"

body:

```diff
  ⋮
      <link href="/static/css/hookwise-console.css?v=5eb33b94e179" rel="stylesheet">
      <meta name="hookwise-logo-url" content="/static/img/logo.png?v=6bac096cb166">
      <meta name="hookwise-ticket-url-template" content="http://127.0.0.1:38923/v4_6_release/services/system_io/Service/fv_sr100_request.rails?service_recid={ticket_id}">
-     <meta name="csrf-token" content="IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw3[..]">
+     <meta name="csrf-token" content="IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw4BBA.okJYnDUbCwCX2IetBEsM9Mo_Iyc">
      <meta name="hw-account" content="[..]">
      
      <meta name="hw-perms" content="audit:read dashboard:read endpoint:archive endpoint:read endpoint:test endpoint:write history:delete history:read history:retry secret:reveal secret:rotate settings:read settings:write tenantmap:read tenantmap:write user:manage user:read">
  ⋮
  </head>
  
  <body class="" hx-boost="true"
-     hx-headers='{"X-CSRFToken": "IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw3[..]"}'>
+     hx-headers='{"X-CSRFToken": "IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw4BBA.okJYnDUbCwCX2IetBEsM9Mo_Iyc"}'>
      
      
  <svg xmlns="http://www.w3.org/2000/svg" class="hw-sprite" aria-hidden="true" focusable="false">
  ⋮
                  </a>
                  
                  <form action="/logout" method="POST" hx-boost="false" style="display: contents">
-                     <input type="hidden" name="csrf_token" value="IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw3[..]">
+                     <input type="hidden" name="csrf_token" value="IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw4BBA.okJYnDUbCwCX2IetBEsM9Mo_Iyc">
                      <button type="submit" class="nav-link nav-logout">
                          
  <svg class="nav-icon" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true" focusable="false">
  ⋮
  <p class="text-secondary">Der Kunde übernimmt die weitere Alarmierung nach Empfang des Webhooks.</p></div>
  <div class="alert alert-danger" role="alert">Die Ziel-URL muss HTTPS mit Port 443 verwenden, ohne Zugangsdaten oder Fragment.</div>
  <form method="post" class="glass-card p-4" hx-boost="false">
-   <input type="hidden" name="csrf_token" value="IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw3[..]">
+   <input type="hidden" name="csrf_token" value="IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw4BBA.okJYnDUbCwCX2IetBEsM9Mo_Iyc">
    <input type="hidden" name="severity_filter_present" value="1">
    <input type="hidden" name="status_filter_present" value="1">
    <div class="row g-4">
  ⋮
```

### 656-fwd-new-private-ip

Arguments: `POST /customer-webhooks/new`

at header set-cookie, line 1, column 453, char 452: expected "…wZ_U-vwCrDrzL.aw⟨3⟩", got "…wZ_U-vwCrDrzL.aw⟨4⟩BBA.ahx6DTOmJrVH…"

header set-cookie:

```diff
- session=.eJyVkU9PwzAMxb9LzytKaZv-uXGAgrggDTZNCFVu4tBqXVMSt9NAfHeyQsXETtzyfvKzn50PDwaqS6sHI9DLvVYLaL3FRN_PsbBGlaS32DmYZplkIgMRCs5QVVGYhVIlikPEKwVchUJmgeTO16PZWS9_dn1lQ7lBkI5KsHWlwcgZYCd73XSUgxF1M-Ip-ltCaOlU701DR0PdWNLmMNf_SjIHpy0K93RyxGmjWWuCyW6RqOle7ewn7KCjHfTn4Hviy892JfZa1F5-GcxgaKS7EuMxBCqWPk_D2I8YQz9jUvmViqswqlQgo9i1Nbo9HnqwaKYU1ja6K6cOxV3R7rfrR0wLfour0VxtlsUG7pfVKnl6eGPjDV37fB3HiT2xWgJDKEsgLw-SjLPE_Vd2kQQsjXmymCaV_0l4NHSwO6bUbkFwZ_U-vwCrDrzL.aw3[..]; HttpOnly; Path=/; SameSite=Lax
+ session=.eJyVkU9PwzAMxb9LzytKaZv-uXGAgrggDTZNCFVu4tBqXVMSt9NAfHeyQsXETtzyfvKzn50PDwaqS6sHI9DLvVYLaL3FRN_PsbBGlaS32DmYZplkIgMRCs5QVVGYhVIlikPEKwVchUJmgeTO16PZWS9_dn1lQ7lBkI5KsHWlwcgZYCd73XSUgxF1M-Ip-ltCaOlU701DR0PdWNLmMNf_SjIHpy0K93RyxGmjWWuCyW6RqOle7ewn7KCjHfTn4Hviy892JfZa1F5-GcxgaKS7EuMxBCqWPk_D2I8YQz9jUvmViqswqlQgo9i1Nbo9HnqwaKYU1ja6K6cOxV3R7rfrR0wLfour0VxtlsUG7pfVKnl6eGPjDV37fB3HiT2xWgJDKEsgLw-SjLPE_Vd2kQQsjXmymCaV_0l4NHSwO6bUbkFwZ_U-vwCrDrzL.aw4BBA.ahx6DTOmJrVHC5FUg5ITpDyZt7Q; HttpOnly; Path=/; SameSite=Lax
```

at body, line 23, column 97, char 1422: expected "…2ZjNjZDkxZDYi.aw⟨3⟩", got "…2ZjNjZDkxZDYi.aw⟨4⟩BBA._MGn0kTRZ1QC…"

body:

```diff
  ⋮
      <link href="/static/css/hookwise-console.css?v=5eb33b94e179" rel="stylesheet">
      <meta name="hookwise-logo-url" content="/static/img/logo.png?v=6bac096cb166">
      <meta name="hookwise-ticket-url-template" content="http://127.0.0.1:38923/v4_6_release/services/system_io/Service/fv_sr100_request.rails?service_recid={ticket_id}">
-     <meta name="csrf-token" content="Ijg5OWQwYzlhYzNjNjBlZmI0MzkzZGY3ZjZhNDZiZmE2ZjNjZDkxZDYi.aw3[..]">
+     <meta name="csrf-token" content="Ijg5OWQwYzlhYzNjNjBlZmI0MzkzZGY3ZjZhNDZiZmE2ZjNjZDkxZDYi.aw4BBA._MGn0kTRZ1QCxShfIWp0jG2p0ic">
      <meta name="hw-account" content="[..]">
      
      <meta name="hw-perms" content="audit:read dashboard:read endpoint:archive endpoint:read endpoint:test endpoint:write history:read history:retry secret:reveal secret:rotate settings:read tenantmap:read tenantmap:write">
  ⋮
  </head>
  
  <body class="" hx-boost="true"
-     hx-headers='{"X-CSRFToken": "Ijg5OWQwYzlhYzNjNjBlZmI0MzkzZGY3ZjZhNDZiZmE2ZjNjZDkxZDYi.aw3[..]"}'>
+     hx-headers='{"X-CSRFToken": "Ijg5OWQwYzlhYzNjNjBlZmI0MzkzZGY3ZjZhNDZiZmE2ZjNjZDkxZDYi.aw4BBA._MGn0kTRZ1QCxShfIWp0jG2p0ic"}'>
      
      
  <svg xmlns="http://www.w3.org/2000/svg" class="hw-sprite" aria-hidden="true" focusable="false">
  ⋮
                  </a>
                  
                  <form action="/logout" method="POST" hx-boost="false" style="display: contents">
-                     <input type="hidden" name="csrf_token" value="Ijg5OWQwYzlhYzNjNjBlZmI0MzkzZGY3ZjZhNDZiZmE2ZjNjZDkxZDYi.aw3[..]">
+                     <input type="hidden" name="csrf_token" value="Ijg5OWQwYzlhYzNjNjBlZmI0MzkzZGY3ZjZhNDZiZmE2ZjNjZDkxZDYi.aw4BBA._MGn0kTRZ1QCxShfIWp0jG2p0ic">
                      <button type="submit" class="nav-link nav-logout">
                          
  <svg class="nav-icon" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true" focusable="false">
  ⋮
  <p class="text-secondary">Der Kunde übernimmt die weitere Alarmierung nach Empfang des Webhooks.</p></div>
  <div class="alert alert-danger" role="alert">Die Ziel-URL muss auf eine öffentliche Adresse zeigen.</div>
  <form method="post" class="glass-card p-4" hx-boost="false">
-   <input type="hidden" name="csrf_token" value="Ijg5OWQwYzlhYzNjNjBlZmI0MzkzZGY3ZjZhNDZiZmE2ZjNjZDkxZDYi.aw3[..]">
+   <input type="hidden" name="csrf_token" value="Ijg5OWQwYzlhYzNjNjBlZmI0MzkzZGY3ZjZhNDZiZmE2ZjNjZDkxZDYi.aw4BBA._MGn0kTRZ1QCxShfIWp0jG2p0ic">
    <input type="hidden" name="severity_filter_present" value="1">
    <input type="hidden" name="status_filter_present" value="1">
    <div class="row g-4">
  ⋮
```

### 657-fwd-new-missing-name

Arguments: `POST /customer-webhooks/new`

at header set-cookie, line 1, column 467, char 466: expected "…J-6_PgEvufOhA.aw⟨3⟩", got "…J-6_PgEvufOhA.aw⟨4⟩BBQ.svfw1PNQxLCN…"

header set-cookie:

```diff
- session=.eJyVkUFOwzAQRe-SNUGxm8RJDoBEEaxAlCJkTeNJY5HYkT1tVRB3xw0NLbBiY_k__T-eGb9HsKFWertxNUZV1NkauuhipG9_ce1dI8m-ogmQJbxhwGDFeZEAy9OCKSVYljERzqTmTDRJkfOQG9D1PqqeQ12lqXIIKlAFvl1ZcGoCaNRgtaEKXN3qLZ6j3xZCT-d65zQdAq32ZN2-UtjhD3AscJLk9kF7rMM1yC2OI07aEoxxj0TarP2U_9bTg4QGDPUwTI4TmCwbj67qwcD6W43el-NmJA62bqOKswlstAobRlWXGQDEiqUQp6LJ41Uyg5hnTTpLGyHSMgkFne0OnwSq12bs0HttjRxLLK_md0vg8VDKGy_pqct4DoZli_UsXuT3hcEH9ng9L-a727OoJ3CESgJFFRNlnoiiLMvLjIs0Kb4mkP_p8BAw0J-6_PgEvufOhA.aw3[..]; HttpOnly; Path=/; SameSite=Lax
+ session=.eJyVkUFOwzAQRe-SNUGxm8RJDoBEEaxAlCJkTeNJY5HYkT1tVRB3xw0NLbBiY_k__T-eGb9HsKFWertxNUZV1NkauuhipG9_ce1dI8m-ogmQJbxhwGDFeZEAy9OCKSVYljERzqTmTDRJkfOQG9D1PqqeQ12lqXIIKlAFvl1ZcGoCaNRgtaEKXN3qLZ6j3xZCT-d65zQdAq32ZN2-UtjhD3AscJLk9kF7rMM1yC2OI07aEoxxj0TarP2U_9bTg4QGDPUwTI4TmCwbj67qwcD6W43el-NmJA62bqOKswlstAobRlWXGQDEiqUQp6LJ41Uyg5hnTTpLGyHSMgkFne0OnwSq12bs0HttjRxLLK_md0vg8VDKGy_pqct4DoZli_UsXuT3hcEH9ng9L-a727OoJ3CESgJFFRNlnoiiLMvLjIs0Kb4mkP_p8BAw0J-6_PgEvufOhA.aw4BBQ.svfw1PNQxLCNLhfriHaROIljavU; HttpOnly; Path=/; SameSite=Lax
```

at body, line 23, column 97, char 1422: expected "…jMjE3ZjA4NjIi.aw⟨3⟩", got "…jMjE3ZjA4NjIi.aw⟨4⟩BBQ.msjjsW0zjbdD…"

body:

```diff
  ⋮
      <link href="/static/css/hookwise-console.css?v=5eb33b94e179" rel="stylesheet">
      <meta name="hookwise-logo-url" content="/static/img/logo.png?v=6bac096cb166">
      <meta name="hookwise-ticket-url-template" content="http://127.0.0.1:38923/v4_6_release/services/system_io/Service/fv_sr100_request.rails?service_recid={ticket_id}">
-     <meta name="csrf-token" content="IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw3[..]">
+     <meta name="csrf-token" content="IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw4BBQ.msjjsW0zjbdDMCq_UlnmVmYJywg">
      <meta name="hw-account" content="[..]">
      
      <meta name="hw-perms" content="audit:read dashboard:read endpoint:archive endpoint:read endpoint:test endpoint:write history:delete history:read history:retry secret:reveal secret:rotate settings:read settings:write tenantmap:read tenantmap:write user:manage user:read">
  ⋮
  </head>
  
  <body class="" hx-boost="true"
-     hx-headers='{"X-CSRFToken": "IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw3[..]"}'>
+     hx-headers='{"X-CSRFToken": "IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw4BBQ.msjjsW0zjbdDMCq_UlnmVmYJywg"}'>
      
      
  <svg xmlns="http://www.w3.org/2000/svg" class="hw-sprite" aria-hidden="true" focusable="false">
  ⋮
                  </a>
                  
                  <form action="/logout" method="POST" hx-boost="false" style="display: contents">
-                     <input type="hidden" name="csrf_token" value="IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw3[..]">
+                     <input type="hidden" name="csrf_token" value="IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw4BBQ.msjjsW0zjbdDMCq_UlnmVmYJywg">
                      <button type="submit" class="nav-link nav-logout">
                          
  <svg class="nav-icon" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true" focusable="false">
  ⋮
  <p class="text-secondary">Der Kunde übernimmt die weitere Alarmierung nach Empfang des Webhooks.</p></div>
  <div class="alert alert-danger" role="alert">Name (max. 100 Zeichen) und CW Company ID (max. 50 Zeichen) sind erforderlich.</div>
  <form method="post" class="glass-card p-4" hx-boost="false">
-   <input type="hidden" name="csrf_token" value="IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw3[..]">
+   <input type="hidden" name="csrf_token" value="IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw4BBQ.msjjsW0zjbdDMCq_UlnmVmYJywg">
    <input type="hidden" name="severity_filter_present" value="1">
    <input type="hidden" name="status_filter_present" value="1">
    <div class="row g-4">
  ⋮
```

### 658-fwd-new-pagerduty-no-key

Arguments: `POST /customer-webhooks/new`

at header set-cookie, line 1, column 467, char 466: expected "…J-6_PgEvufOhA.aw⟨3⟩", got "…J-6_PgEvufOhA.aw⟨4⟩BBQ.svfw1PNQxLCN…"

header set-cookie:

```diff
- session=.eJyVkUFOwzAQRe-SNUGxm8RJDoBEEaxAlCJkTeNJY5HYkT1tVRB3xw0NLbBiY_k__T-eGb9HsKFWertxNUZV1NkauuhipG9_ce1dI8m-ogmQJbxhwGDFeZEAy9OCKSVYljERzqTmTDRJkfOQG9D1PqqeQ12lqXIIKlAFvl1ZcGoCaNRgtaEKXN3qLZ6j3xZCT-d65zQdAq32ZN2-UtjhD3AscJLk9kF7rMM1yC2OI07aEoxxj0TarP2U_9bTg4QGDPUwTI4TmCwbj67qwcD6W43el-NmJA62bqOKswlstAobRlWXGQDEiqUQp6LJ41Uyg5hnTTpLGyHSMgkFne0OnwSq12bs0HttjRxLLK_md0vg8VDKGy_pqct4DoZli_UsXuT3hcEH9ng9L-a727OoJ3CESgJFFRNlnoiiLMvLjIs0Kb4mkP_p8BAw0J-6_PgEvufOhA.aw3[..]; HttpOnly; Path=/; SameSite=Lax
+ session=.eJyVkUFOwzAQRe-SNUGxm8RJDoBEEaxAlCJkTeNJY5HYkT1tVRB3xw0NLbBiY_k__T-eGb9HsKFWertxNUZV1NkauuhipG9_ce1dI8m-ogmQJbxhwGDFeZEAy9OCKSVYljERzqTmTDRJkfOQG9D1PqqeQ12lqXIIKlAFvl1ZcGoCaNRgtaEKXN3qLZ6j3xZCT-d65zQdAq32ZN2-UtjhD3AscJLk9kF7rMM1yC2OI07aEoxxj0TarP2U_9bTg4QGDPUwTI4TmCwbj67qwcD6W43el-NmJA62bqOKswlstAobRlWXGQDEiqUQp6LJ41Uyg5hnTTpLGyHSMgkFne0OnwSq12bs0HttjRxLLK_md0vg8VDKGy_pqct4DoZli_UsXuT3hcEH9ng9L-a727OoJ3CESgJFFRNlnoiiLMvLjIs0Kb4mkP_p8BAw0J-6_PgEvufOhA.aw4BBQ.svfw1PNQxLCNLhfriHaROIljavU; HttpOnly; Path=/; SameSite=Lax
```

at body, line 23, column 97, char 1422: expected "…jMjE3ZjA4NjIi.aw⟨3⟩", got "…jMjE3ZjA4NjIi.aw⟨4⟩BBQ.msjjsW0zjbdD…"

body:

```diff
  ⋮
      <link href="/static/css/hookwise-console.css?v=5eb33b94e179" rel="stylesheet">
      <meta name="hookwise-logo-url" content="/static/img/logo.png?v=6bac096cb166">
      <meta name="hookwise-ticket-url-template" content="http://127.0.0.1:38923/v4_6_release/services/system_io/Service/fv_sr100_request.rails?service_recid={ticket_id}">
-     <meta name="csrf-token" content="IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw3[..]">
+     <meta name="csrf-token" content="IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw4BBQ.msjjsW0zjbdDMCq_UlnmVmYJywg">
      <meta name="hw-account" content="[..]">
      
      <meta name="hw-perms" content="audit:read dashboard:read endpoint:archive endpoint:read endpoint:test endpoint:write history:delete history:read history:retry secret:reveal secret:rotate settings:read settings:write tenantmap:read tenantmap:write user:manage user:read">
  ⋮
  </head>
  
  <body class="" hx-boost="true"
-     hx-headers='{"X-CSRFToken": "IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw3[..]"}'>
+     hx-headers='{"X-CSRFToken": "IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw4BBQ.msjjsW0zjbdDMCq_UlnmVmYJywg"}'>
      
      
  <svg xmlns="http://www.w3.org/2000/svg" class="hw-sprite" aria-hidden="true" focusable="false">
  ⋮
                  </a>
                  
                  <form action="/logout" method="POST" hx-boost="false" style="display: contents">
-                     <input type="hidden" name="csrf_token" value="IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw3[..]">
+                     <input type="hidden" name="csrf_token" value="IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw4BBQ.msjjsW0zjbdDMCq_UlnmVmYJywg">
                      <button type="submit" class="nav-link nav-logout">
                          
  <svg class="nav-icon" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true" focusable="false">
  ⋮
  <p class="text-secondary">Der Kunde übernimmt die weitere Alarmierung nach Empfang des Webhooks.</p></div>
  <div class="alert alert-danger" role="alert">Für PagerDuty ist ein Integration Key erforderlich (kein REST-API-Token).</div>
  <form method="post" class="glass-card p-4" hx-boost="false">
-   <input type="hidden" name="csrf_token" value="IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw3[..]">
+   <input type="hidden" name="csrf_token" value="IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw4BBQ.msjjsW0zjbdDMCq_UlnmVmYJywg">
    <input type="hidden" name="severity_filter_present" value="1">
    <input type="hidden" name="status_filter_present" value="1">
    <div class="row g-4">
  ⋮
```

### 659-fwd-new-pagerduty

Arguments: `POST /customer-webhooks/new`

at header set-cookie, line 1, column 533, char 532: expected "…Ml5QvvwEuC-Z5.aw⟨3⟩", got "…Ml5QvvwEuC-Z5.aw⟨4⟩BBQ.SjDhhV0_YNr7…"

header set-cookie:

```diff
- session=.eJyVktFunDAQRX9l5ecQYS9g4AMidav2qVXTVCtr1h4Wq2Aje8gqjfLv9ZKQ3bZPfQHu0dzhztjPTHUDxB4ja388sw2lF4uz1hgju2F3PpwgGOuOG-2dQ00-bI4YJ7S6x0C3bP-yv2EwU6-in4NG1rLBaxjYK_31L9YxdIr8T3QJ8lx0HDgchKhz4FVRc2MkL0su0zPXgssuryuRfBOG8Zwy9TWW2oBgEjUp_MGnjCtAZyZvHbUQdG8f8Rr9XUIY6VqfgqWzobcxDfrUGhzwD_DW4CIpPCUdUafPJB9xGXHVnmCxRyRKO4yr_12vPyR04GiEaa24gLVkjhjaERwc39VSu3_bjMLJ6561gq9gtiZtGI1uSgDIDC8gK2RXZYd8C5kou2JbdFIWTZ4aBj-cDwnMaN2SMEbrnVpaPNztPj-AyKZGfYyKvg-lqMDx8v64ze6rL7XDr_zbh129O326skaCQGgUpDvFZVPlsm6a5rYUssjr1wnU_yQ8GxyMl5QvvwEuC-Z5.aw3[..]; HttpOnly; Path=/; SameSite=Lax
+ session=.eJyVktFunDAQRX9l5ecQYS9g4AMidav2qVXTVCtr1h4Wq2Aje8gqjfLv9ZKQ3bZPfQHu0dzhztjPTHUDxB4ja388sw2lF4uz1hgju2F3PpwgGOuOG-2dQ00-bI4YJ7S6x0C3bP-yv2EwU6-in4NG1rLBaxjYK_31L9YxdIr8T3QJ8lx0HDgchKhz4FVRc2MkL0su0zPXgssuryuRfBOG8Zwy9TWW2oBgEjUp_MGnjCtAZyZvHbUQdG8f8Rr9XUIY6VqfgqWzobcxDfrUGhzwD_DW4CIpPCUdUafPJB9xGXHVnmCxRyRKO4yr_12vPyR04GiEaa24gLVkjhjaERwc39VSu3_bjMLJ6561gq9gtiZtGI1uSgDIDC8gK2RXZYd8C5kou2JbdFIWTZ4aBj-cDwnMaN2SMEbrnVpaPNztPj-AyKZGfYyKvg-lqMDx8v64ze6rL7XDr_zbh129O326skaCQGgUpDvFZVPlsm6a5rYUssjr1wnU_yQ8GxyMl5QvvwEuC-Z5.aw4BBQ.SjDhhV0_YNr7nqC2b4FaGxwCtBc; HttpOnly; Path=/; SameSite=Lax
```

### 660-fwd-new-duplicate-urls

Arguments: `POST /customer-webhooks/new`

at header set-cookie, line 1, column 467, char 466: expected "…J-6_PgEvufOhA.aw⟨3⟩", got "…J-6_PgEvufOhA.aw⟨4⟩BBg.hdUbBt5BVzye…"

header set-cookie:

```diff
- session=.eJyVkUFOwzAQRe-SNUGxm8RJDoBEEaxAlCJkTeNJY5HYkT1tVRB3xw0NLbBiY_k__T-eGb9HsKFWertxNUZV1NkauuhipG9_ce1dI8m-ogmQJbxhwGDFeZEAy9OCKSVYljERzqTmTDRJkfOQG9D1PqqeQ12lqXIIKlAFvl1ZcGoCaNRgtaEKXN3qLZ6j3xZCT-d65zQdAq32ZN2-UtjhD3AscJLk9kF7rMM1yC2OI07aEoxxj0TarP2U_9bTg4QGDPUwTI4TmCwbj67qwcD6W43el-NmJA62bqOKswlstAobRlWXGQDEiqUQp6LJ41Uyg5hnTTpLGyHSMgkFne0OnwSq12bs0HttjRxLLK_md0vg8VDKGy_pqct4DoZli_UsXuT3hcEH9ng9L-a727OoJ3CESgJFFRNlnoiiLMvLjIs0Kb4mkP_p8BAw0J-6_PgEvufOhA.aw3[..]; HttpOnly; Path=/; SameSite=Lax
+ session=.eJyVkUFOwzAQRe-SNUGxm8RJDoBEEaxAlCJkTeNJY5HYkT1tVRB3xw0NLbBiY_k__T-eGb9HsKFWertxNUZV1NkauuhipG9_ce1dI8m-ogmQJbxhwGDFeZEAy9OCKSVYljERzqTmTDRJkfOQG9D1PqqeQ12lqXIIKlAFvl1ZcGoCaNRgtaEKXN3qLZ6j3xZCT-d65zQdAq32ZN2-UtjhD3AscJLk9kF7rMM1yC2OI07aEoxxj0TarP2U_9bTg4QGDPUwTI4TmCwbj67qwcD6W43el-NmJA62bqOKswlstAobRlWXGQDEiqUQp6LJ41Uyg5hnTTpLGyHSMgkFne0OnwSq12bs0HttjRxLLK_md0vg8VDKGy_pqct4DoZli_UsXuT3hcEH9ng9L-a727OoJ3CESgJFFRNlnoiiLMvLjIs0Kb4mkP_p8BAw0J-6_PgEvufOhA.aw4BBg.hdUbBt5BVzyeLkAsRfiAxtEYCNk; HttpOnly; Path=/; SameSite=Lax
```

at body, line 23, column 97, char 1422: expected "…jMjE3ZjA4NjIi.aw⟨3⟩", got "…jMjE3ZjA4NjIi.aw⟨4⟩BBg.5o0X29tr1E13…"

body:

```diff
  ⋮
      <link href="/static/css/hookwise-console.css?v=5eb33b94e179" rel="stylesheet">
      <meta name="hookwise-logo-url" content="/static/img/logo.png?v=6bac096cb166">
      <meta name="hookwise-ticket-url-template" content="http://127.0.0.1:38923/v4_6_release/services/system_io/Service/fv_sr100_request.rails?service_recid={ticket_id}">
-     <meta name="csrf-token" content="IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw3[..]">
+     <meta name="csrf-token" content="IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw4BBg.5o0X29tr1E13np2ShA-rejnj7aY">
      <meta name="hw-account" content="[..]">
      
      <meta name="hw-perms" content="audit:read dashboard:read endpoint:archive endpoint:read endpoint:test endpoint:write history:delete history:read history:retry secret:reveal secret:rotate settings:read settings:write tenantmap:read tenantmap:write user:manage user:read">
  ⋮
  </head>
  
  <body class="" hx-boost="true"
-     hx-headers='{"X-CSRFToken": "IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw3[..]"}'>
+     hx-headers='{"X-CSRFToken": "IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw4BBg.5o0X29tr1E13np2ShA-rejnj7aY"}'>
      
      
  <svg xmlns="http://www.w3.org/2000/svg" class="hw-sprite" aria-hidden="true" focusable="false">
  ⋮
                  </a>
                  
                  <form action="/logout" method="POST" hx-boost="false" style="display: contents">
-                     <input type="hidden" name="csrf_token" value="IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw3[..]">
+                     <input type="hidden" name="csrf_token" value="IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw4BBg.5o0X29tr1E13np2ShA-rejnj7aY">
                      <button type="submit" class="nav-link nav-logout">
                          
  <svg class="nav-icon" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true" focusable="false">
  ⋮
  <p class="text-secondary">Der Kunde übernimmt die weitere Alarmierung nach Empfang des Webhooks.</p></div>
  <div class="alert alert-danger" role="alert">Jede Ziel-URL darf nur einmal vorkommen.</div>
  <form method="post" class="glass-card p-4" hx-boost="false">
-   <input type="hidden" name="csrf_token" value="IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw3[..]">
+   <input type="hidden" name="csrf_token" value="IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw4BBg.5o0X29tr1E13np2ShA-rejnj7aY">
    <input type="hidden" name="severity_filter_present" value="1">
    <input type="hidden" name="status_filter_present" value="1">
    <div class="row g-4">
  ⋮
```

### 661-fwd-new-bad-score-path

Arguments: `POST /customer-webhooks/new`

at header set-cookie, line 1, column 467, char 466: expected "…J-6_PgEvufOhA.aw⟨3⟩", got "…J-6_PgEvufOhA.aw⟨4⟩BBg.hdUbBt5BVzye…"

header set-cookie:

```diff
- session=.eJyVkUFOwzAQRe-SNUGxm8RJDoBEEaxAlCJkTeNJY5HYkT1tVRB3xw0NLbBiY_k__T-eGb9HsKFWertxNUZV1NkauuhipG9_ce1dI8m-ogmQJbxhwGDFeZEAy9OCKSVYljERzqTmTDRJkfOQG9D1PqqeQ12lqXIIKlAFvl1ZcGoCaNRgtaEKXN3qLZ6j3xZCT-d65zQdAq32ZN2-UtjhD3AscJLk9kF7rMM1yC2OI07aEoxxj0TarP2U_9bTg4QGDPUwTI4TmCwbj67qwcD6W43el-NmJA62bqOKswlstAobRlWXGQDEiqUQp6LJ41Uyg5hnTTpLGyHSMgkFne0OnwSq12bs0HttjRxLLK_md0vg8VDKGy_pqct4DoZli_UsXuT3hcEH9ng9L-a727OoJ3CESgJFFRNlnoiiLMvLjIs0Kb4mkP_p8BAw0J-6_PgEvufOhA.aw3[..]; HttpOnly; Path=/; SameSite=Lax
+ session=.eJyVkUFOwzAQRe-SNUGxm8RJDoBEEaxAlCJkTeNJY5HYkT1tVRB3xw0NLbBiY_k__T-eGb9HsKFWertxNUZV1NkauuhipG9_ce1dI8m-ogmQJbxhwGDFeZEAy9OCKSVYljERzqTmTDRJkfOQG9D1PqqeQ12lqXIIKlAFvl1ZcGoCaNRgtaEKXN3qLZ6j3xZCT-d65zQdAq32ZN2-UtjhD3AscJLk9kF7rMM1yC2OI07aEoxxj0TarP2U_9bTg4QGDPUwTI4TmCwbj67qwcD6W43el-NmJA62bqOKswlstAobRlWXGQDEiqUQp6LJ41Uyg5hnTTpLGyHSMgkFne0OnwSq12bs0HttjRxLLK_md0vg8VDKGy_pqct4DoZli_UsXuT3hcEH9ng9L-a727OoJ3CESgJFFRNlnoiiLMvLjIs0Kb4mkP_p8BAw0J-6_PgEvufOhA.aw4BBg.hdUbBt5BVzyeLkAsRfiAxtEYCNk; HttpOnly; Path=/; SameSite=Lax
```

at body, line 23, column 97, char 1422: expected "…jMjE3ZjA4NjIi.aw⟨3⟩", got "…jMjE3ZjA4NjIi.aw⟨4⟩BBg.5o0X29tr1E13…"

body:

```diff
  ⋮
      <link href="/static/css/hookwise-console.css?v=5eb33b94e179" rel="stylesheet">
      <meta name="hookwise-logo-url" content="/static/img/logo.png?v=6bac096cb166">
      <meta name="hookwise-ticket-url-template" content="http://127.0.0.1:38923/v4_6_release/services/system_io/Service/fv_sr100_request.rails?service_recid={ticket_id}">
-     <meta name="csrf-token" content="IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw3[..]">
+     <meta name="csrf-token" content="IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw4BBg.5o0X29tr1E13np2ShA-rejnj7aY">
      <meta name="hw-account" content="[..]">
      
      <meta name="hw-perms" content="audit:read dashboard:read endpoint:archive endpoint:read endpoint:test endpoint:write history:delete history:read history:retry secret:reveal secret:rotate settings:read settings:write tenantmap:read tenantmap:write user:manage user:read">
  ⋮
  </head>
  
  <body class="" hx-boost="true"
-     hx-headers='{"X-CSRFToken": "IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw3[..]"}'>
+     hx-headers='{"X-CSRFToken": "IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw4BBg.5o0X29tr1E13np2ShA-rejnj7aY"}'>
      
      
  <svg xmlns="http://www.w3.org/2000/svg" class="hw-sprite" aria-hidden="true" focusable="false">
  ⋮
                  </a>
                  
                  <form action="/logout" method="POST" hx-boost="false" style="display: contents">
-                     <input type="hidden" name="csrf_token" value="IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw3[..]">
+                     <input type="hidden" name="csrf_token" value="IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw4BBg.5o0X29tr1E13np2ShA-rejnj7aY">
                      <button type="submit" class="nav-link nav-logout">
                          
  <svg class="nav-icon" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true" focusable="false">
  ⋮
  <p class="text-secondary">Der Kunde übernimmt die weitere Alarmierung nach Empfang des Webhooks.</p></div>
  <div class="alert alert-danger" role="alert">Der Score-Pfad muss mit einem Feldnamen enden.</div>
  <form method="post" class="glass-card p-4" hx-boost="false">
-   <input type="hidden" name="csrf_token" value="IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw3[..]">
+   <input type="hidden" name="csrf_token" value="IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw4BBg.5o0X29tr1E13np2ShA-rejnj7aY">
    <input type="hidden" name="severity_filter_present" value="1">
    <input type="hidden" name="status_filter_present" value="1">
    <div class="row g-4">
  ⋮
```

### 662-fwd-new-bad-minimum-score

Arguments: `POST /customer-webhooks/new`

at header set-cookie, line 1, column 467, char 466: expected "…J-6_PgEvufOhA.aw⟨3⟩", got "…J-6_PgEvufOhA.aw⟨4⟩BBw.PVzDj9dg4Jgg…"

header set-cookie:

```diff
- session=.eJyVkUFOwzAQRe-SNUGxm8RJDoBEEaxAlCJkTeNJY5HYkT1tVRB3xw0NLbBiY_k__T-eGb9HsKFWertxNUZV1NkauuhipG9_ce1dI8m-ogmQJbxhwGDFeZEAy9OCKSVYljERzqTmTDRJkfOQG9D1PqqeQ12lqXIIKlAFvl1ZcGoCaNRgtaEKXN3qLZ6j3xZCT-d65zQdAq32ZN2-UtjhD3AscJLk9kF7rMM1yC2OI07aEoxxj0TarP2U_9bTg4QGDPUwTI4TmCwbj67qwcD6W43el-NmJA62bqOKswlstAobRlWXGQDEiqUQp6LJ41Uyg5hnTTpLGyHSMgkFne0OnwSq12bs0HttjRxLLK_md0vg8VDKGy_pqct4DoZli_UsXuT3hcEH9ng9L-a727OoJ3CESgJFFRNlnoiiLMvLjIs0Kb4mkP_p8BAw0J-6_PgEvufOhA.aw3[..]; HttpOnly; Path=/; SameSite=Lax
+ session=.eJyVkUFOwzAQRe-SNUGxm8RJDoBEEaxAlCJkTeNJY5HYkT1tVRB3xw0NLbBiY_k__T-eGb9HsKFWertxNUZV1NkauuhipG9_ce1dI8m-ogmQJbxhwGDFeZEAy9OCKSVYljERzqTmTDRJkfOQG9D1PqqeQ12lqXIIKlAFvl1ZcGoCaNRgtaEKXN3qLZ6j3xZCT-d65zQdAq32ZN2-UtjhD3AscJLk9kF7rMM1yC2OI07aEoxxj0TarP2U_9bTg4QGDPUwTI4TmCwbj67qwcD6W43el-NmJA62bqOKswlstAobRlWXGQDEiqUQp6LJ41Uyg5hnTTpLGyHSMgkFne0OnwSq12bs0HttjRxLLK_md0vg8VDKGy_pqct4DoZli_UsXuT3hcEH9ng9L-a727OoJ3CESgJFFRNlnoiiLMvLjIs0Kb4mkP_p8BAw0J-6_PgEvufOhA.aw4BBw.PVzDj9dg4JggcdbArzq1uUUT3yM; HttpOnly; Path=/; SameSite=Lax
```

at body, line 23, column 97, char 1422: expected "…jMjE3ZjA4NjIi.aw⟨3⟩", got "…jMjE3ZjA4NjIi.aw⟨4⟩BBw.KgOFc2D4EV3L…"

body:

```diff
  ⋮
      <link href="/static/css/hookwise-console.css?v=5eb33b94e179" rel="stylesheet">
      <meta name="hookwise-logo-url" content="/static/img/logo.png?v=6bac096cb166">
      <meta name="hookwise-ticket-url-template" content="http://127.0.0.1:38923/v4_6_release/services/system_io/Service/fv_sr100_request.rails?service_recid={ticket_id}">
-     <meta name="csrf-token" content="IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw3[..]">
+     <meta name="csrf-token" content="IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw4BBw.KgOFc2D4EV3LhRw-j59J2faS9XA">
      <meta name="hw-account" content="[..]">
      
      <meta name="hw-perms" content="audit:read dashboard:read endpoint:archive endpoint:read endpoint:test endpoint:write history:delete history:read history:retry secret:reveal secret:rotate settings:read settings:write tenantmap:read tenantmap:write user:manage user:read">
  ⋮
  </head>
  
  <body class="" hx-boost="true"
-     hx-headers='{"X-CSRFToken": "IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw3[..]"}'>
+     hx-headers='{"X-CSRFToken": "IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw4BBw.KgOFc2D4EV3LhRw-j59J2faS9XA"}'>
      
      
  <svg xmlns="http://www.w3.org/2000/svg" class="hw-sprite" aria-hidden="true" focusable="false">
  ⋮
                  </a>
                  
                  <form action="/logout" method="POST" hx-boost="false" style="display: contents">
-                     <input type="hidden" name="csrf_token" value="IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw3[..]">
+                     <input type="hidden" name="csrf_token" value="IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw4BBw.KgOFc2D4EV3LhRw-j59J2faS9XA">
                      <button type="submit" class="nav-link nav-logout">
                          
  <svg class="nav-icon" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true" focusable="false">
  ⋮
  <p class="text-secondary">Der Kunde übernimmt die weitere Alarmierung nach Empfang des Webhooks.</p></div>
  <div class="alert alert-danger" role="alert">Der Mindestscore muss eine endliche Zahl ab 0 sein.</div>
  <form method="post" class="glass-card p-4" hx-boost="false">
-   <input type="hidden" name="csrf_token" value="IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw3[..]">
+   <input type="hidden" name="csrf_token" value="IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw4BBw.KgOFc2D4EV3LhRw-j59J2faS9XA">
    <input type="hidden" name="severity_filter_present" value="1">
    <input type="hidden" name="status_filter_present" value="1">
    <div class="row g-4">
  ⋮
```

### 663-fwd-new-unknown-config

Arguments: `POST /customer-webhooks/new`

at header set-cookie, line 1, column 467, char 466: expected "…J-6_PgEvufOhA.aw⟨3⟩", got "…J-6_PgEvufOhA.aw⟨4⟩BBw.PVzDj9dg4Jgg…"

header set-cookie:

```diff
- session=.eJyVkUFOwzAQRe-SNUGxm8RJDoBEEaxAlCJkTeNJY5HYkT1tVRB3xw0NLbBiY_k__T-eGb9HsKFWertxNUZV1NkauuhipG9_ce1dI8m-ogmQJbxhwGDFeZEAy9OCKSVYljERzqTmTDRJkfOQG9D1PqqeQ12lqXIIKlAFvl1ZcGoCaNRgtaEKXN3qLZ6j3xZCT-d65zQdAq32ZN2-UtjhD3AscJLk9kF7rMM1yC2OI07aEoxxj0TarP2U_9bTg4QGDPUwTI4TmCwbj67qwcD6W43el-NmJA62bqOKswlstAobRlWXGQDEiqUQp6LJ41Uyg5hnTTpLGyHSMgkFne0OnwSq12bs0HttjRxLLK_md0vg8VDKGy_pqct4DoZli_UsXuT3hcEH9ng9L-a727OoJ3CESgJFFRNlnoiiLMvLjIs0Kb4mkP_p8BAw0J-6_PgEvufOhA.aw3[..]; HttpOnly; Path=/; SameSite=Lax
+ session=.eJyVkUFOwzAQRe-SNUGxm8RJDoBEEaxAlCJkTeNJY5HYkT1tVRB3xw0NLbBiY_k__T-eGb9HsKFWertxNUZV1NkauuhipG9_ce1dI8m-ogmQJbxhwGDFeZEAy9OCKSVYljERzqTmTDRJkfOQG9D1PqqeQ12lqXIIKlAFvl1ZcGoCaNRgtaEKXN3qLZ6j3xZCT-d65zQdAq32ZN2-UtjhD3AscJLk9kF7rMM1yC2OI07aEoxxj0TarP2U_9bTg4QGDPUwTI4TmCwbj67qwcD6W43el-NmJA62bqOKswlstAobRlWXGQDEiqUQp6LJ41Uyg5hnTTpLGyHSMgkFne0OnwSq12bs0HttjRxLLK_md0vg8VDKGy_pqct4DoZli_UsXuT3hcEH9ng9L-a727OoJ3CESgJFFRNlnoiiLMvLjIs0Kb4mkP_p8BAw0J-6_PgEvufOhA.aw4BBw.PVzDj9dg4JggcdbArzq1uUUT3yM; HttpOnly; Path=/; SameSite=Lax
```

at body, line 23, column 97, char 1422: expected "…jMjE3ZjA4NjIi.aw⟨3⟩", got "…jMjE3ZjA4NjIi.aw⟨4⟩BBw.KgOFc2D4EV3L…"

body:

```diff
  ⋮
      <link href="/static/css/hookwise-console.css?v=5eb33b94e179" rel="stylesheet">
      <meta name="hookwise-logo-url" content="/static/img/logo.png?v=6bac096cb166">
      <meta name="hookwise-ticket-url-template" content="http://127.0.0.1:38923/v4_6_release/services/system_io/Service/fv_sr100_request.rails?service_recid={ticket_id}">
-     <meta name="csrf-token" content="IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw3[..]">
+     <meta name="csrf-token" content="IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw4BBw.KgOFc2D4EV3LhRw-j59J2faS9XA">
      <meta name="hw-account" content="[..]">
      
      <meta name="hw-perms" content="audit:read dashboard:read endpoint:archive endpoint:read endpoint:test endpoint:write history:delete history:read history:retry secret:reveal secret:rotate settings:read settings:write tenantmap:read tenantmap:write user:manage user:read">
  ⋮
  </head>
  
  <body class="" hx-boost="true"
-     hx-headers='{"X-CSRFToken": "IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw3[..]"}'>
+     hx-headers='{"X-CSRFToken": "IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw4BBw.KgOFc2D4EV3LhRw-j59J2faS9XA"}'>
      
      
  <svg xmlns="http://www.w3.org/2000/svg" class="hw-sprite" aria-hidden="true" focusable="false">
  ⋮
                  </a>
                  
                  <form action="/logout" method="POST" hx-boost="false" style="display: contents">
-                     <input type="hidden" name="csrf_token" value="IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw3[..]">
+                     <input type="hidden" name="csrf_token" value="IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw4BBw.KgOFc2D4EV3LhRw-j59J2faS9XA">
                      <button type="submit" class="nav-link nav-logout">
                          
  <svg class="nav-icon" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true" focusable="false">
  ⋮
  <p class="text-secondary">Der Kunde übernimmt die weitere Alarmierung nach Empfang des Webhooks.</p></div>
  <div class="alert alert-danger" role="alert">Bitte einen gültigen Quell-Endpoint auswählen.</div>
  <form method="post" class="glass-card p-4" hx-boost="false">
-   <input type="hidden" name="csrf_token" value="IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw3[..]">
+   <input type="hidden" name="csrf_token" value="IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw4BBw.KgOFc2D4EV3LhRw-j59J2faS9XA">
    <input type="hidden" name="severity_filter_present" value="1">
    <input type="hidden" name="status_filter_present" value="1">
    <div class="row g-4">
  ⋮
```

### 664-fwd-new-credential-newline

Arguments: `POST /customer-webhooks/new`

at header set-cookie, line 1, column 467, char 466: expected "…J-6_PgEvufOhA.aw⟨3⟩", got "…J-6_PgEvufOhA.aw⟨4⟩BBw.PVzDj9dg4Jgg…"

header set-cookie:

```diff
- session=.eJyVkUFOwzAQRe-SNUGxm8RJDoBEEaxAlCJkTeNJY5HYkT1tVRB3xw0NLbBiY_k__T-eGb9HsKFWertxNUZV1NkauuhipG9_ce1dI8m-ogmQJbxhwGDFeZEAy9OCKSVYljERzqTmTDRJkfOQG9D1PqqeQ12lqXIIKlAFvl1ZcGoCaNRgtaEKXN3qLZ6j3xZCT-d65zQdAq32ZN2-UtjhD3AscJLk9kF7rMM1yC2OI07aEoxxj0TarP2U_9bTg4QGDPUwTI4TmCwbj67qwcD6W43el-NmJA62bqOKswlstAobRlWXGQDEiqUQp6LJ41Uyg5hnTTpLGyHSMgkFne0OnwSq12bs0HttjRxLLK_md0vg8VDKGy_pqct4DoZli_UsXuT3hcEH9ng9L-a727OoJ3CESgJFFRNlnoiiLMvLjIs0Kb4mkP_p8BAw0J-6_PgEvufOhA.aw3[..]; HttpOnly; Path=/; SameSite=Lax
+ session=.eJyVkUFOwzAQRe-SNUGxm8RJDoBEEaxAlCJkTeNJY5HYkT1tVRB3xw0NLbBiY_k__T-eGb9HsKFWertxNUZV1NkauuhipG9_ce1dI8m-ogmQJbxhwGDFeZEAy9OCKSVYljERzqTmTDRJkfOQG9D1PqqeQ12lqXIIKlAFvl1ZcGoCaNRgtaEKXN3qLZ6j3xZCT-d65zQdAq32ZN2-UtjhD3AscJLk9kF7rMM1yC2OI07aEoxxj0TarP2U_9bTg4QGDPUwTI4TmCwbj67qwcD6W43el-NmJA62bqOKswlstAobRlWXGQDEiqUQp6LJ41Uyg5hnTTpLGyHSMgkFne0OnwSq12bs0HttjRxLLK_md0vg8VDKGy_pqct4DoZli_UsXuT3hcEH9ng9L-a727OoJ3CESgJFFRNlnoiiLMvLjIs0Kb4mkP_p8BAw0J-6_PgEvufOhA.aw4BBw.PVzDj9dg4JggcdbArzq1uUUT3yM; HttpOnly; Path=/; SameSite=Lax
```

at body, line 23, column 97, char 1422: expected "…jMjE3ZjA4NjIi.aw⟨3⟩", got "…jMjE3ZjA4NjIi.aw⟨4⟩BBw.KgOFc2D4EV3L…"

body:

```diff
  ⋮
      <link href="/static/css/hookwise-console.css?v=5eb33b94e179" rel="stylesheet">
      <meta name="hookwise-logo-url" content="/static/img/logo.png?v=6bac096cb166">
      <meta name="hookwise-ticket-url-template" content="http://127.0.0.1:38923/v4_6_release/services/system_io/Service/fv_sr100_request.rails?service_recid={ticket_id}">
-     <meta name="csrf-token" content="IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw3[..]">
+     <meta name="csrf-token" content="IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw4BBw.KgOFc2D4EV3LhRw-j59J2faS9XA">
      <meta name="hw-account" content="[..]">
      
      <meta name="hw-perms" content="audit:read dashboard:read endpoint:archive endpoint:read endpoint:test endpoint:write history:delete history:read history:retry secret:reveal secret:rotate settings:read settings:write tenantmap:read tenantmap:write user:manage user:read">
  ⋮
  </head>
  
  <body class="" hx-boost="true"
-     hx-headers='{"X-CSRFToken": "IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw3[..]"}'>
+     hx-headers='{"X-CSRFToken": "IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw4BBw.KgOFc2D4EV3LhRw-j59J2faS9XA"}'>
      
      
  <svg xmlns="http://www.w3.org/2000/svg" class="hw-sprite" aria-hidden="true" focusable="false">
  ⋮
                  </a>
                  
                  <form action="/logout" method="POST" hx-boost="false" style="display: contents">
-                     <input type="hidden" name="csrf_token" value="IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw3[..]">
+                     <input type="hidden" name="csrf_token" value="IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw4BBw.KgOFc2D4EV3LhRw-j59J2faS9XA">
                      <button type="submit" class="nav-link nav-logout">
                          
  <svg class="nav-icon" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true" focusable="false">
  ⋮
  <p class="text-secondary">Der Kunde übernimmt die weitere Alarmierung nach Empfang des Webhooks.</p></div>
  <div class="alert alert-danger" role="alert">Zugangsdaten dürfen höchstens 2048 Zeichen und keine Zeilenumbrüche enthalten.</div>
  <form method="post" class="glass-card p-4" hx-boost="false">
-   <input type="hidden" name="csrf_token" value="IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw3[..]">
+   <input type="hidden" name="csrf_token" value="IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw4BBw.KgOFc2D4EV3LhRw-j59J2faS9XA">
    <input type="hidden" name="severity_filter_present" value="1">
    <input type="hidden" name="status_filter_present" value="1">
    <div class="row g-4">
  ⋮
```

### 665-fwd-new-bad-severity

Arguments: `POST /customer-webhooks/new`

at header set-cookie, line 1, column 467, char 466: expected "…J-6_PgEvufOhA.aw⟨3⟩", got "…J-6_PgEvufOhA.aw⟨4⟩BCA.M0LVwWlw4cfa…"

header set-cookie:

```diff
- session=.eJyVkUFOwzAQRe-SNUGxm8RJDoBEEaxAlCJkTeNJY5HYkT1tVRB3xw0NLbBiY_k__T-eGb9HsKFWertxNUZV1NkauuhipG9_ce1dI8m-ogmQJbxhwGDFeZEAy9OCKSVYljERzqTmTDRJkfOQG9D1PqqeQ12lqXIIKlAFvl1ZcGoCaNRgtaEKXN3qLZ6j3xZCT-d65zQdAq32ZN2-UtjhD3AscJLk9kF7rMM1yC2OI07aEoxxj0TarP2U_9bTg4QGDPUwTI4TmCwbj67qwcD6W43el-NmJA62bqOKswlstAobRlWXGQDEiqUQp6LJ41Uyg5hnTTpLGyHSMgkFne0OnwSq12bs0HttjRxLLK_md0vg8VDKGy_pqct4DoZli_UsXuT3hcEH9ng9L-a727OoJ3CESgJFFRNlnoiiLMvLjIs0Kb4mkP_p8BAw0J-6_PgEvufOhA.aw3[..]; HttpOnly; Path=/; SameSite=Lax
+ session=.eJyVkUFOwzAQRe-SNUGxm8RJDoBEEaxAlCJkTeNJY5HYkT1tVRB3xw0NLbBiY_k__T-eGb9HsKFWertxNUZV1NkauuhipG9_ce1dI8m-ogmQJbxhwGDFeZEAy9OCKSVYljERzqTmTDRJkfOQG9D1PqqeQ12lqXIIKlAFvl1ZcGoCaNRgtaEKXN3qLZ6j3xZCT-d65zQdAq32ZN2-UtjhD3AscJLk9kF7rMM1yC2OI07aEoxxj0TarP2U_9bTg4QGDPUwTI4TmCwbj67qwcD6W43el-NmJA62bqOKswlstAobRlWXGQDEiqUQp6LJ41Uyg5hnTTpLGyHSMgkFne0OnwSq12bs0HttjRxLLK_md0vg8VDKGy_pqct4DoZli_UsXuT3hcEH9ng9L-a727OoJ3CESgJFFRNlnoiiLMvLjIs0Kb4mkP_p8BAw0J-6_PgEvufOhA.aw4BCA.M0LVwWlw4cfaT-Oe7WT1me1j_Pw; HttpOnly; Path=/; SameSite=Lax
```

at body, line 23, column 97, char 1422: expected "…jMjE3ZjA4NjIi.aw⟨3⟩", got "…jMjE3ZjA4NjIi.aw⟨4⟩BCA.SK_fGycgXJoa…"

body:

```diff
  ⋮
      <link href="/static/css/hookwise-console.css?v=5eb33b94e179" rel="stylesheet">
      <meta name="hookwise-logo-url" content="/static/img/logo.png?v=6bac096cb166">
      <meta name="hookwise-ticket-url-template" content="http://127.0.0.1:38923/v4_6_release/services/system_io/Service/fv_sr100_request.rails?service_recid={ticket_id}">
-     <meta name="csrf-token" content="IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw3[..]">
+     <meta name="csrf-token" content="IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw4BCA.SK_fGycgXJoaEz4s6LsBATrQHoE">
      <meta name="hw-account" content="[..]">
      
      <meta name="hw-perms" content="audit:read dashboard:read endpoint:archive endpoint:read endpoint:test endpoint:write history:delete history:read history:retry secret:reveal secret:rotate settings:read settings:write tenantmap:read tenantmap:write user:manage user:read">
  ⋮
  </head>
  
  <body class="" hx-boost="true"
-     hx-headers='{"X-CSRFToken": "IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw3[..]"}'>
+     hx-headers='{"X-CSRFToken": "IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw4BCA.SK_fGycgXJoaEz4s6LsBATrQHoE"}'>
      
      
  <svg xmlns="http://www.w3.org/2000/svg" class="hw-sprite" aria-hidden="true" focusable="false">
  ⋮
                  </a>
                  
                  <form action="/logout" method="POST" hx-boost="false" style="display: contents">
-                     <input type="hidden" name="csrf_token" value="IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw3[..]">
+                     <input type="hidden" name="csrf_token" value="IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw4BCA.SK_fGycgXJoaEz4s6LsBATrQHoE">
                      <button type="submit" class="nav-link nav-logout">
                          
  <svg class="nav-icon" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true" focusable="false">
  ⋮
  <p class="text-secondary">Der Kunde übernimmt die weitere Alarmierung nach Empfang des Webhooks.</p></div>
  <div class="alert alert-danger" role="alert">Mindest-Schweregrad: informational, low, medium, high oder critical auswählen.</div>
  <form method="post" class="glass-card p-4" hx-boost="false">
-   <input type="hidden" name="csrf_token" value="IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw3[..]">
+   <input type="hidden" name="csrf_token" value="IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw4BCA.SK_fGycgXJoaEz4s6LsBATrQHoE">
    <input type="hidden" name="severity_filter_present" value="1">
    <input type="hidden" name="status_filter_present" value="1">
    <div class="row g-4">
  ⋮
```

### 666-fwd-new-bad-format

Arguments: `POST /customer-webhooks/new`

at header set-cookie, line 1, column 467, char 466: expected "…J-6_PgEvufOhA.aw⟨3⟩", got "…J-6_PgEvufOhA.aw⟨4⟩BCA.M0LVwWlw4cfa…"

header set-cookie:

```diff
- session=.eJyVkUFOwzAQRe-SNUGxm8RJDoBEEaxAlCJkTeNJY5HYkT1tVRB3xw0NLbBiY_k__T-eGb9HsKFWertxNUZV1NkauuhipG9_ce1dI8m-ogmQJbxhwGDFeZEAy9OCKSVYljERzqTmTDRJkfOQG9D1PqqeQ12lqXIIKlAFvl1ZcGoCaNRgtaEKXN3qLZ6j3xZCT-d65zQdAq32ZN2-UtjhD3AscJLk9kF7rMM1yC2OI07aEoxxj0TarP2U_9bTg4QGDPUwTI4TmCwbj67qwcD6W43el-NmJA62bqOKswlstAobRlWXGQDEiqUQp6LJ41Uyg5hnTTpLGyHSMgkFne0OnwSq12bs0HttjRxLLK_md0vg8VDKGy_pqct4DoZli_UsXuT3hcEH9ng9L-a727OoJ3CESgJFFRNlnoiiLMvLjIs0Kb4mkP_p8BAw0J-6_PgEvufOhA.aw3[..]; HttpOnly; Path=/; SameSite=Lax
+ session=.eJyVkUFOwzAQRe-SNUGxm8RJDoBEEaxAlCJkTeNJY5HYkT1tVRB3xw0NLbBiY_k__T-eGb9HsKFWertxNUZV1NkauuhipG9_ce1dI8m-ogmQJbxhwGDFeZEAy9OCKSVYljERzqTmTDRJkfOQG9D1PqqeQ12lqXIIKlAFvl1ZcGoCaNRgtaEKXN3qLZ6j3xZCT-d65zQdAq32ZN2-UtjhD3AscJLk9kF7rMM1yC2OI07aEoxxj0TarP2U_9bTg4QGDPUwTI4TmCwbj67qwcD6W43el-NmJA62bqOKswlstAobRlWXGQDEiqUQp6LJ41Uyg5hnTTpLGyHSMgkFne0OnwSq12bs0HttjRxLLK_md0vg8VDKGy_pqct4DoZli_UsXuT3hcEH9ng9L-a727OoJ3CESgJFFRNlnoiiLMvLjIs0Kb4mkP_p8BAw0J-6_PgEvufOhA.aw4BCA.M0LVwWlw4cfaT-Oe7WT1me1j_Pw; HttpOnly; Path=/; SameSite=Lax
```

at body, line 23, column 97, char 1422: expected "…jMjE3ZjA4NjIi.aw⟨3⟩", got "…jMjE3ZjA4NjIi.aw⟨4⟩BCA.SK_fGycgXJoa…"

body:

```diff
  ⋮
      <link href="/static/css/hookwise-console.css?v=5eb33b94e179" rel="stylesheet">
      <meta name="hookwise-logo-url" content="/static/img/logo.png?v=6bac096cb166">
      <meta name="hookwise-ticket-url-template" content="http://127.0.0.1:38923/v4_6_release/services/system_io/Service/fv_sr100_request.rails?service_recid={ticket_id}">
-     <meta name="csrf-token" content="IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw3[..]">
+     <meta name="csrf-token" content="IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw4BCA.SK_fGycgXJoaEz4s6LsBATrQHoE">
      <meta name="hw-account" content="[..]">
      
      <meta name="hw-perms" content="audit:read dashboard:read endpoint:archive endpoint:read endpoint:test endpoint:write history:delete history:read history:retry secret:reveal secret:rotate settings:read settings:write tenantmap:read tenantmap:write user:manage user:read">
  ⋮
  </head>
  
  <body class="" hx-boost="true"
-     hx-headers='{"X-CSRFToken": "IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw3[..]"}'>
+     hx-headers='{"X-CSRFToken": "IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw4BCA.SK_fGycgXJoaEz4s6LsBATrQHoE"}'>
      
      
  <svg xmlns="http://www.w3.org/2000/svg" class="hw-sprite" aria-hidden="true" focusable="false">
  ⋮
                  </a>
                  
                  <form action="/logout" method="POST" hx-boost="false" style="display: contents">
-                     <input type="hidden" name="csrf_token" value="IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw3[..]">
+                     <input type="hidden" name="csrf_token" value="IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw4BCA.SK_fGycgXJoaEz4s6LsBATrQHoE">
                      <button type="submit" class="nav-link nav-logout">
                          
  <svg class="nav-icon" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true" focusable="false">
  ⋮
  <p class="text-secondary">Der Kunde übernimmt die weitere Alarmierung nach Empfang des Webhooks.</p></div>
  <div class="alert alert-danger" role="alert">Ungültiges Webhook-Format.</div>
  <form method="post" class="glass-card p-4" hx-boost="false">
-   <input type="hidden" name="csrf_token" value="IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw3[..]">
+   <input type="hidden" name="csrf_token" value="IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw4BCA.SK_fGycgXJoaEz4s6LsBATrQHoE">
    <input type="hidden" name="severity_filter_present" value="1">
    <input type="hidden" name="status_filter_present" value="1">
    <div class="row g-4">
  ⋮
```

### 667-fwd-new-no-filters

Arguments: `POST /customer-webhooks/new`

at header set-cookie, line 1, column 517, char 516: expected "…CwLGKlz_ES9TA.aw⟨3⟩", got "…CwLGKlz_ES9TA.aw⟨4⟩BCQ.hGA7I0tGchta…"

header set-cookie:

```diff
- session=.eJyVUsFunDAQ_ZWVz0tkCpiFWw_NtuqlUtpEUbVCgz0OKKxN7WFXaZR_70CCumpOPdnvad7Mm2c_i8YOEDuMov75LDbEh4iT1hij2IprH84QTO8eNto7h5p82DxgHLHXHQa6EoeXw1bARF0T_RQ0iloMXsMgXtnf72kdg23IP6JjcldVRuoKdKaVRNvmWZUZW1oFuWotKJtpU6VGsW7EcJxdcl_TUx0QDLOGzbeePa4EOjP63lENQXf9CS-pf0sII13ic-hpFnR95EWf1vq_kMIT44iarwxPuGy0Yk-wyCMScWRx1RM6cHSE8T3xOvHwtl2Do9edqD-kKzH1hlOSqoDUFiZRu6xIcikxqaSxSWuLNstbm5q84LbBD3PQU8SwuIix965ZOuy_7Ifz49133O3VZ7w9hY_3N_t7-HrT3pY_vv2Sp2v6lKi7oijjhTQSBELTAH-LtKyULPm9qqsylbtCldtlUvM_DmeBg-Ps0vOCwLGKlz_ES9TA.aw3[..]; HttpOnly; Path=/; SameSite=Lax
+ session=.eJyVUsFunDAQ_ZWVz0tkCpiFWw_NtuqlUtpEUbVCgz0OKKxN7WFXaZR_70CCumpOPdnvad7Mm2c_i8YOEDuMov75LDbEh4iT1hij2IprH84QTO8eNto7h5p82DxgHLHXHQa6EoeXw1bARF0T_RQ0iloMXsMgXtnf72kdg23IP6JjcldVRuoKdKaVRNvmWZUZW1oFuWotKJtpU6VGsW7EcJxdcl_TUx0QDLOGzbeePa4EOjP63lENQXf9CS-pf0sII13ic-hpFnR95EWf1vq_kMIT44iarwxPuGy0Yk-wyCMScWRx1RM6cHSE8T3xOvHwtl2Do9edqD-kKzH1hlOSqoDUFiZRu6xIcikxqaSxSWuLNstbm5q84LbBD3PQU8SwuIix965ZOuy_7Ifz49133O3VZ7w9hY_3N_t7-HrT3pY_vv2Sp2v6lKi7oijjhTQSBELTAH-LtKyULPm9qqsylbtCldtlUvM_DmeBg-Ps0vOCwLGKlz_ES9TA.aw4BCQ.hGA7I0tGchtalamJGCfOMhs6emE; HttpOnly; Path=/; SameSite=Lax
```

### 670-fwd-edit-form-admin

Arguments: `GET /customer-webhooks/00000000-0000-4000-8000-000000000601/edit`

at header set-cookie, line 1, column 467, char 466: expected "…J-6_PgEvufOhA.aw⟨3⟩", got "…J-6_PgEvufOhA.aw⟨4⟩BCQ.9GrHGvxdKHjB…"

header set-cookie:

```diff
- session=.eJyVkUFOwzAQRe-SNUGxm8RJDoBEEaxAlCJkTeNJY5HYkT1tVRB3xw0NLbBiY_k__T-eGb9HsKFWertxNUZV1NkauuhipG9_ce1dI8m-ogmQJbxhwGDFeZEAy9OCKSVYljERzqTmTDRJkfOQG9D1PqqeQ12lqXIIKlAFvl1ZcGoCaNRgtaEKXN3qLZ6j3xZCT-d65zQdAq32ZN2-UtjhD3AscJLk9kF7rMM1yC2OI07aEoxxj0TarP2U_9bTg4QGDPUwTI4TmCwbj67qwcD6W43el-NmJA62bqOKswlstAobRlWXGQDEiqUQp6LJ41Uyg5hnTTpLGyHSMgkFne0OnwSq12bs0HttjRxLLK_md0vg8VDKGy_pqct4DoZli_UsXuT3hcEH9ng9L-a727OoJ3CESgJFFRNlnoiiLMvLjIs0Kb4mkP_p8BAw0J-6_PgEvufOhA.aw3[..]; HttpOnly; Path=/; SameSite=Lax
+ session=.eJyVkUFOwzAQRe-SNUGxm8RJDoBEEaxAlCJkTeNJY5HYkT1tVRB3xw0NLbBiY_k__T-eGb9HsKFWertxNUZV1NkauuhipG9_ce1dI8m-ogmQJbxhwGDFeZEAy9OCKSVYljERzqTmTDRJkfOQG9D1PqqeQ12lqXIIKlAFvl1ZcGoCaNRgtaEKXN3qLZ6j3xZCT-d65zQdAq32ZN2-UtjhD3AscJLk9kF7rMM1yC2OI07aEoxxj0TarP2U_9bTg4QGDPUwTI4TmCwbj67qwcD6W43el-NmJA62bqOKswlstAobRlWXGQDEiqUQp6LJ41Uyg5hnTTpLGyHSMgkFne0OnwSq12bs0HttjRxLLK_md0vg8VDKGy_pqct4DoZli_UsXuT3hcEH9ng9L-a727OoJ3CESgJFFRNlnoiiLMvLjIs0Kb4mkP_p8BAw0J-6_PgEvufOhA.aw4BCQ.9GrHGvxdKHjBNOAUKiCymL10X7M; HttpOnly; Path=/; SameSite=Lax
```

at body, line 23, column 97, char 1425: expected "…jMjE3ZjA4NjIi.aw⟨3⟩", got "…jMjE3ZjA4NjIi.aw⟨4⟩BCQ.H5IK3Pmqky2b…"

body:

```diff
  ⋮
      <link href="/static/css/hookwise-console.css?v=5eb33b94e179" rel="stylesheet">
      <meta name="hookwise-logo-url" content="/static/img/logo.png?v=6bac096cb166">
      <meta name="hookwise-ticket-url-template" content="http://127.0.0.1:38923/v4_6_release/services/system_io/Service/fv_sr100_request.rails?service_recid={ticket_id}">
-     <meta name="csrf-token" content="IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw3[..]">
+     <meta name="csrf-token" content="IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw4BCQ.H5IK3Pmqky2b7iPAcuu18hK_0-I">
      <meta name="hw-account" content="[..]">
      
      <meta name="hw-perms" content="audit:read dashboard:read endpoint:archive endpoint:read endpoint:test endpoint:write history:delete history:read history:retry secret:reveal secret:rotate settings:read settings:write tenantmap:read tenantmap:write user:manage user:read">
  ⋮
  </head>
  
  <body class="" hx-boost="true"
-     hx-headers='{"X-CSRFToken": "IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw3[..]"}'>
+     hx-headers='{"X-CSRFToken": "IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw4BCQ.H5IK3Pmqky2b7iPAcuu18hK_0-I"}'>
      
      
  <svg xmlns="http://www.w3.org/2000/svg" class="hw-sprite" aria-hidden="true" focusable="false">
  ⋮
                  </a>
                  
                  <form action="/logout" method="POST" hx-boost="false" style="display: contents">
-                     <input type="hidden" name="csrf_token" value="IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw3[..]">
+                     <input type="hidden" name="csrf_token" value="IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw4BCQ.H5IK3Pmqky2b7iPAcuu18hK_0-I">
                      <button type="submit" class="nav-link nav-logout">
                          
  <svg class="nav-icon" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true" focusable="false">
  ⋮
  <p class="text-secondary">Der Kunde übernimmt die weitere Alarmierung nach Empfang des Webhooks.</p></div>
  
  <form method="post" class="glass-card p-4" hx-boost="false">
-   <input type="hidden" name="csrf_token" value="IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw3[..]">
+   <input type="hidden" name="csrf_token" value="IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw4BCQ.H5IK3Pmqky2b7iPAcuu18hK_0-I">
    <input type="hidden" name="severity_filter_present" value="1">
    <input type="hidden" name="status_filter_present" value="1">
    <div class="row g-4">
  ⋮
```

### 671-fwd-edit-form-operator-pd

Arguments: `GET /customer-webhooks/00000000-0000-4000-8000-000000000603/edit`

at header set-cookie, line 1, column 453, char 452: expected "…wZ_U-vwCrDrzL.aw⟨3⟩", got "…wZ_U-vwCrDrzL.aw⟨4⟩BCg.Lr-aHwfLNMNG…"

header set-cookie:

```diff
- session=.eJyVkU9PwzAMxb9LzytKaZv-uXGAgrggDTZNCFVu4tBqXVMSt9NAfHeyQsXETtzyfvKzn50PDwaqS6sHI9DLvVYLaL3FRN_PsbBGlaS32DmYZplkIgMRCs5QVVGYhVIlikPEKwVchUJmgeTO16PZWS9_dn1lQ7lBkI5KsHWlwcgZYCd73XSUgxF1M-Ip-ltCaOlU701DR0PdWNLmMNf_SjIHpy0K93RyxGmjWWuCyW6RqOle7ewn7KCjHfTn4Hviy892JfZa1F5-GcxgaKS7EuMxBCqWPk_D2I8YQz9jUvmViqswqlQgo9i1Nbo9HnqwaKYU1ja6K6cOxV3R7rfrR0wLfour0VxtlsUG7pfVKnl6eGPjDV37fB3HiT2xWgJDKEsgLw-SjLPE_Vd2kQQsjXmymCaV_0l4NHSwO6bUbkFwZ_U-vwCrDrzL.aw3[..]; HttpOnly; Path=/; SameSite=Lax
+ session=.eJyVkU9PwzAMxb9LzytKaZv-uXGAgrggDTZNCFVu4tBqXVMSt9NAfHeyQsXETtzyfvKzn50PDwaqS6sHI9DLvVYLaL3FRN_PsbBGlaS32DmYZplkIgMRCs5QVVGYhVIlikPEKwVchUJmgeTO16PZWS9_dn1lQ7lBkI5KsHWlwcgZYCd73XSUgxF1M-Ip-ltCaOlU701DR0PdWNLmMNf_SjIHpy0K93RyxGmjWWuCyW6RqOle7ewn7KCjHfTn4Hviy892JfZa1F5-GcxgaKS7EuMxBCqWPk_D2I8YQz9jUvmViqswqlQgo9i1Nbo9HnqwaKYU1ja6K6cOxV3R7rfrR0wLfour0VxtlsUG7pfVKnl6eGPjDV37fB3HiT2xWgJDKEsgLw-SjLPE_Vd2kQQsjXmymCaV_0l4NHSwO6bUbkFwZ_U-vwCrDrzL.aw4BCg.Lr-aHwfLNMNGTajIE9c1kYpBnGU; HttpOnly; Path=/; SameSite=Lax
```

at body, line 23, column 97, char 1425: expected "…2ZjNjZDkxZDYi.aw⟨3⟩", got "…2ZjNjZDkxZDYi.aw⟨4⟩BCg.J_fhTgqp_-AS…"

body:

```diff
  ⋮
      <link href="/static/css/hookwise-console.css?v=5eb33b94e179" rel="stylesheet">
      <meta name="hookwise-logo-url" content="/static/img/logo.png?v=6bac096cb166">
      <meta name="hookwise-ticket-url-template" content="http://127.0.0.1:38923/v4_6_release/services/system_io/Service/fv_sr100_request.rails?service_recid={ticket_id}">
-     <meta name="csrf-token" content="Ijg5OWQwYzlhYzNjNjBlZmI0MzkzZGY3ZjZhNDZiZmE2ZjNjZDkxZDYi.aw3[..]">
+     <meta name="csrf-token" content="Ijg5OWQwYzlhYzNjNjBlZmI0MzkzZGY3ZjZhNDZiZmE2ZjNjZDkxZDYi.aw4BCg.J_fhTgqp_-AS_tNQ51KxT-wWoj8">
      <meta name="hw-account" content="[..]">
      
      <meta name="hw-perms" content="audit:read dashboard:read endpoint:archive endpoint:read endpoint:test endpoint:write history:read history:retry secret:reveal secret:rotate settings:read tenantmap:read tenantmap:write">
  ⋮
  </head>
  
  <body class="" hx-boost="true"
-     hx-headers='{"X-CSRFToken": "Ijg5OWQwYzlhYzNjNjBlZmI0MzkzZGY3ZjZhNDZiZmE2ZjNjZDkxZDYi.aw3[..]"}'>
+     hx-headers='{"X-CSRFToken": "Ijg5OWQwYzlhYzNjNjBlZmI0MzkzZGY3ZjZhNDZiZmE2ZjNjZDkxZDYi.aw4BCg.J_fhTgqp_-AS_tNQ51KxT-wWoj8"}'>
      
      
  <svg xmlns="http://www.w3.org/2000/svg" class="hw-sprite" aria-hidden="true" focusable="false">
  ⋮
                  </a>
                  
                  <form action="/logout" method="POST" hx-boost="false" style="display: contents">
-                     <input type="hidden" name="csrf_token" value="Ijg5OWQwYzlhYzNjNjBlZmI0MzkzZGY3ZjZhNDZiZmE2ZjNjZDkxZDYi.aw3[..]">
+                     <input type="hidden" name="csrf_token" value="Ijg5OWQwYzlhYzNjNjBlZmI0MzkzZGY3ZjZhNDZiZmE2ZjNjZDkxZDYi.aw4BCg.J_fhTgqp_-AS_tNQ51KxT-wWoj8">
                      <button type="submit" class="nav-link nav-logout">
                          
  <svg class="nav-icon" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true" focusable="false">
  ⋮
  <p class="text-secondary">Der Kunde übernimmt die weitere Alarmierung nach Empfang des Webhooks.</p></div>
  
  <form method="post" class="glass-card p-4" hx-boost="false">
-   <input type="hidden" name="csrf_token" value="Ijg5OWQwYzlhYzNjNjBlZmI0MzkzZGY3ZjZhNDZiZmE2ZjNjZDkxZDYi.aw3[..]">
+   <input type="hidden" name="csrf_token" value="Ijg5OWQwYzlhYzNjNjBlZmI0MzkzZGY3ZjZhNDZiZmE2ZjNjZDkxZDYi.aw4BCg.J_fhTgqp_-AS_tNQ51KxT-wWoj8">
    <input type="hidden" name="severity_filter_present" value="1">
    <input type="hidden" name="status_filter_present" value="1">
    <div class="row g-4">
  ⋮
```

### 672-fwd-edit-form-viewer

Arguments: `GET /customer-webhooks/00000000-0000-4000-8000-000000000601/edit`

at header set-cookie, line 1, column 389, char 388: expected "…uf_X8_ALNfozv.aw⟨3⟩", got "…uf_X8_ALNfozv.aw⟨4⟩BCg.LOhMt8JS5A_Q…"

header set-cookie:

```diff
- session=.eJyVj0FPxCAUhP8L560pXUqhNzXezKqbqAdjCIXHltgFFqira_zvdlebmHjyON_LzJv5QHLMvUh-jApQiwav5IAWJ3r4i1WKRmT_Am6CROFa07o2YDpCSKcZLQ03VU2ZqTsCuCLAmcaTL0DcJtQ-IS1T33kZdRtB6ukCTgdvXZ51b1P28X2WCXK2bpNmncFJl7cyfIPnn2gBwasetRWewWj1VJFVtVRsWRXSUFqQsiFFp7EuNGVlSSrSYUOn1OiH48pXC3uIp68pWe_EKWP9cI93b2EtiovNzeNypYfrcXclzy85dTasVnvl727xgZiw_2VNWcYMWsiMWtxwWjaMc37GmoYQShZoTBDFfzoeDU5uf_X8_ALNfozv.aw3[..]; HttpOnly; Path=/; SameSite=Lax
+ session=.eJyVj0FPxCAUhP8L560pXUqhNzXezKqbqAdjCIXHltgFFqira_zvdlebmHjyON_LzJv5QHLMvUh-jApQiwav5IAWJ3r4i1WKRmT_Am6CROFa07o2YDpCSKcZLQ03VU2ZqTsCuCLAmcaTL0DcJtQ-IS1T33kZdRtB6ukCTgdvXZ51b1P28X2WCXK2bpNmncFJl7cyfIPnn2gBwasetRWewWj1VJFVtVRsWRXSUFqQsiFFp7EuNGVlSSrSYUOn1OiH48pXC3uIp68pWe_EKWP9cI93b2EtiovNzeNypYfrcXclzy85dTasVnvl727xgZiw_2VNWcYMWsiMWtxwWjaMc37GmoYQShZoTBDFfzoeDU5uf_X8_ALNfozv.aw4BCg.LOhMt8JS5A_Qlh5frP7kkunWbB0; HttpOnly; Path=/; SameSite=Lax
```

at body, line 23, column 97, char 1425: expected "…lMTI0ZTk4ZDEi.aw⟨3⟩", got "…lMTI0ZTk4ZDEi.aw⟨4⟩BCg.YaraynoRc3gi…"

body:

```diff
  ⋮
      <link href="/static/css/hookwise-console.css?v=5eb33b94e179" rel="stylesheet">
      <meta name="hookwise-logo-url" content="/static/img/logo.png?v=6bac096cb166">
      <meta name="hookwise-ticket-url-template" content="http://127.0.0.1:38923/v4_6_release/services/system_io/Service/fv_sr100_request.rails?service_recid={ticket_id}">
-     <meta name="csrf-token" content="IjRjMTVkNjU1ZmVmYjQ0NGJkODYwZjlmMjU2OGY1YjRlMTI0ZTk4ZDEi.aw3[..]">
+     <meta name="csrf-token" content="IjRjMTVkNjU1ZmVmYjQ0NGJkODYwZjlmMjU2OGY1YjRlMTI0ZTk4ZDEi.aw4BCg.YaraynoRc3giEoFgqFGoImzCqjY">
      <meta name="hw-account" content="[..]">
      
      <meta name="hw-perms" content="dashboard:read endpoint:read history:read settings:read tenantmap:read">
  ⋮
  </head>
  
  <body class="" hx-boost="true"
-     hx-headers='{"X-CSRFToken": "IjRjMTVkNjU1ZmVmYjQ0NGJkODYwZjlmMjU2OGY1YjRlMTI0ZTk4ZDEi.aw3[..]"}'>
+     hx-headers='{"X-CSRFToken": "IjRjMTVkNjU1ZmVmYjQ0NGJkODYwZjlmMjU2OGY1YjRlMTI0ZTk4ZDEi.aw4BCg.YaraynoRc3giEoFgqFGoImzCqjY"}'>
      
      
  <svg xmlns="http://www.w3.org/2000/svg" class="hw-sprite" aria-hidden="true" focusable="false">
  ⋮
                  </a>
                  
                  <form action="/logout" method="POST" hx-boost="false" style="display: contents">
-                     <input type="hidden" name="csrf_token" value="IjRjMTVkNjU1ZmVmYjQ0NGJkODYwZjlmMjU2OGY1YjRlMTI0ZTk4ZDEi.aw3[..]">
+                     <input type="hidden" name="csrf_token" value="IjRjMTVkNjU1ZmVmYjQ0NGJkODYwZjlmMjU2OGY1YjRlMTI0ZTk4ZDEi.aw4BCg.YaraynoRc3giEoFgqFGoImzCqjY">
                      <button type="submit" class="nav-link nav-logout">
                          
  <svg class="nav-icon" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true" focusable="false">
  ⋮
```

### 673-fwd-edit-missing

Arguments: `GET /customer-webhooks/00000000-0000-4000-8000-000000000699/edit`

at header set-cookie, line 1, column 467, char 466: expected "…J-6_PgEvufOhA.aw⟨3⟩", got "…J-6_PgEvufOhA.aw⟨4⟩BCg.82YkpQ0phwOA…"

header set-cookie:

```diff
- session=.eJyVkUFOwzAQRe-SNUGxm8RJDoBEEaxAlCJkTeNJY5HYkT1tVRB3xw0NLbBiY_k__T-eGb9HsKFWertxNUZV1NkauuhipG9_ce1dI8m-ogmQJbxhwGDFeZEAy9OCKSVYljERzqTmTDRJkfOQG9D1PqqeQ12lqXIIKlAFvl1ZcGoCaNRgtaEKXN3qLZ6j3xZCT-d65zQdAq32ZN2-UtjhD3AscJLk9kF7rMM1yC2OI07aEoxxj0TarP2U_9bTg4QGDPUwTI4TmCwbj67qwcD6W43el-NmJA62bqOKswlstAobRlWXGQDEiqUQp6LJ41Uyg5hnTTpLGyHSMgkFne0OnwSq12bs0HttjRxLLK_md0vg8VDKGy_pqct4DoZli_UsXuT3hcEH9ng9L-a727OoJ3CESgJFFRNlnoiiLMvLjIs0Kb4mkP_p8BAw0J-6_PgEvufOhA.aw3[..]; HttpOnly; Path=/; SameSite=Lax
+ session=.eJyVkUFOwzAQRe-SNUGxm8RJDoBEEaxAlCJkTeNJY5HYkT1tVRB3xw0NLbBiY_k__T-eGb9HsKFWertxNUZV1NkauuhipG9_ce1dI8m-ogmQJbxhwGDFeZEAy9OCKSVYljERzqTmTDRJkfOQG9D1PqqeQ12lqXIIKlAFvl1ZcGoCaNRgtaEKXN3qLZ6j3xZCT-d65zQdAq32ZN2-UtjhD3AscJLk9kF7rMM1yC2OI07aEoxxj0TarP2U_9bTg4QGDPUwTI4TmCwbj67qwcD6W43el-NmJA62bqOKswlstAobRlWXGQDEiqUQp6LJ41Uyg5hnTTpLGyHSMgkFne0OnwSq12bs0HttjRxLLK_md0vg8VDKGy_pqct4DoZli_UsXuT3hcEH9ng9L-a727OoJ3CESgJFFRNlnoiiLMvLjIs0Kb4mkP_p8BAw0J-6_PgEvufOhA.aw4BCg.82YkpQ0phwOAzcs1oCFtnqzqLko; HttpOnly; Path=/; SameSite=Lax
```

at body, line 23, column 97, char 1425: expected "…jMjE3ZjA4NjIi.aw⟨3⟩", got "…jMjE3ZjA4NjIi.aw⟨4⟩BCg.TqQl953yRUJm…"

body:

```diff
  ⋮
      <link href="/static/css/hookwise-console.css?v=5eb33b94e179" rel="stylesheet">
      <meta name="hookwise-logo-url" content="/static/img/logo.png?v=6bac096cb166">
      <meta name="hookwise-ticket-url-template" content="http://127.0.0.1:38923/v4_6_release/services/system_io/Service/fv_sr100_request.rails?service_recid={ticket_id}">
-     <meta name="csrf-token" content="IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw3[..]">
+     <meta name="csrf-token" content="IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw4BCg.TqQl953yRUJm7xP2tTCN1A6SJAk">
      <meta name="hw-account" content="[..]">
      
      <meta name="hw-perms" content="audit:read dashboard:read endpoint:archive endpoint:read endpoint:test endpoint:write history:delete history:read history:retry secret:reveal secret:rotate settings:read settings:write tenantmap:read tenantmap:write user:manage user:read">
  ⋮
  </head>
  
  <body class="" hx-boost="true"
-     hx-headers='{"X-CSRFToken": "IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw3[..]"}'>
+     hx-headers='{"X-CSRFToken": "IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw4BCg.TqQl953yRUJm7xP2tTCN1A6SJAk"}'>
      
      
  <svg xmlns="http://www.w3.org/2000/svg" class="hw-sprite" aria-hidden="true" focusable="false">
  ⋮
                  </a>
                  
                  <form action="/logout" method="POST" hx-boost="false" style="display: contents">
-                     <input type="hidden" name="csrf_token" value="IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw3[..]">
+                     <input type="hidden" name="csrf_token" value="IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw4BCg.TqQl953yRUJm7xP2tTCN1A6SJAk">
                      <button type="submit" class="nav-link nav-logout">
                          
  <svg class="nav-icon" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true" focusable="false">
  ⋮
```

### 674-fwd-edit-keep-targets

Arguments: `POST /customer-webhooks/00000000-0000-4000-8000-000000000601/edit`

at header set-cookie, line 1, column 533, char 532: expected "…Ml5QvvwEuC-Z5.aw⟨3⟩", got "…Ml5QvvwEuC-Z5.aw⟨4⟩BCw.9WOT-zvrM61B…"

header set-cookie:

```diff
- session=.eJyVktFunDAQRX9l5ecQYS9g4AMidav2qVXTVCtr1h4Wq2Aje8gqjfLv9ZKQ3bZPfQHu0dzhztjPTHUDxB4ja388sw2lF4uz1hgju2F3PpwgGOuOG-2dQ00-bI4YJ7S6x0C3bP-yv2EwU6-in4NG1rLBaxjYK_31L9YxdIr8T3QJ8lx0HDgchKhz4FVRc2MkL0su0zPXgssuryuRfBOG8Zwy9TWW2oBgEjUp_MGnjCtAZyZvHbUQdG8f8Rr9XUIY6VqfgqWzobcxDfrUGhzwD_DW4CIpPCUdUafPJB9xGXHVnmCxRyRKO4yr_12vPyR04GiEaa24gLVkjhjaERwc39VSu3_bjMLJ6561gq9gtiZtGI1uSgDIDC8gK2RXZYd8C5kou2JbdFIWTZ4aBj-cDwnMaN2SMEbrnVpaPNztPj-AyKZGfYyKvg-lqMDx8v64ze6rL7XDr_zbh129O326skaCQGgUpDvFZVPlsm6a5rYUssjr1wnU_yQ8GxyMl5QvvwEuC-Z5.aw3[..]; HttpOnly; Path=/; SameSite=Lax
+ session=.eJyVktFunDAQRX9l5ecQYS9g4AMidav2qVXTVCtr1h4Wq2Aje8gqjfLv9ZKQ3bZPfQHu0dzhztjPTHUDxB4ja388sw2lF4uz1hgju2F3PpwgGOuOG-2dQ00-bI4YJ7S6x0C3bP-yv2EwU6-in4NG1rLBaxjYK_31L9YxdIr8T3QJ8lx0HDgchKhz4FVRc2MkL0su0zPXgssuryuRfBOG8Zwy9TWW2oBgEjUp_MGnjCtAZyZvHbUQdG8f8Rr9XUIY6VqfgqWzobcxDfrUGhzwD_DW4CIpPCUdUafPJB9xGXHVnmCxRyRKO4yr_12vPyR04GiEaa24gLVkjhjaERwc39VSu3_bjMLJ6561gq9gtiZtGI1uSgDIDC8gK2RXZYd8C5kou2JbdFIWTZ4aBj-cDwnMaN2SMEbrnVpaPNztPj-AyKZGfYyKvg-lqMDx8v64ze6rL7XDr_zbh129O326skaCQGgUpDvFZVPlsm6a5rYUssjr1wnU_yQ8GxyMl5QvvwEuC-Z5.aw4BCw.9WOT-zvrM61BCc5cOyGszBLokeU; HttpOnly; Path=/; SameSite=Lax
```

### 675-fwd-edit-retarget

Arguments: `POST /customer-webhooks/00000000-0000-4000-8000-000000000601/edit`

at header set-cookie, line 1, column 533, char 532: expected "…Ml5QvvwEuC-Z5.aw⟨3⟩", got "…Ml5QvvwEuC-Z5.aw⟨4⟩BCw.9WOT-zvrM61B…"

header set-cookie:

```diff
- session=.eJyVktFunDAQRX9l5ecQYS9g4AMidav2qVXTVCtr1h4Wq2Aje8gqjfLv9ZKQ3bZPfQHu0dzhztjPTHUDxB4ja388sw2lF4uz1hgju2F3PpwgGOuOG-2dQ00-bI4YJ7S6x0C3bP-yv2EwU6-in4NG1rLBaxjYK_31L9YxdIr8T3QJ8lx0HDgchKhz4FVRc2MkL0su0zPXgssuryuRfBOG8Zwy9TWW2oBgEjUp_MGnjCtAZyZvHbUQdG8f8Rr9XUIY6VqfgqWzobcxDfrUGhzwD_DW4CIpPCUdUafPJB9xGXHVnmCxRyRKO4yr_12vPyR04GiEaa24gLVkjhjaERwc39VSu3_bjMLJ6561gq9gtiZtGI1uSgDIDC8gK2RXZYd8C5kou2JbdFIWTZ4aBj-cDwnMaN2SMEbrnVpaPNztPj-AyKZGfYyKvg-lqMDx8v64ze6rL7XDr_zbh129O326skaCQGgUpDvFZVPlsm6a5rYUssjr1wnU_yQ8GxyMl5QvvwEuC-Z5.aw3[..]; HttpOnly; Path=/; SameSite=Lax
+ session=.eJyVktFunDAQRX9l5ecQYS9g4AMidav2qVXTVCtr1h4Wq2Aje8gqjfLv9ZKQ3bZPfQHu0dzhztjPTHUDxB4ja388sw2lF4uz1hgju2F3PpwgGOuOG-2dQ00-bI4YJ7S6x0C3bP-yv2EwU6-in4NG1rLBaxjYK_31L9YxdIr8T3QJ8lx0HDgchKhz4FVRc2MkL0su0zPXgssuryuRfBOG8Zwy9TWW2oBgEjUp_MGnjCtAZyZvHbUQdG8f8Rr9XUIY6VqfgqWzobcxDfrUGhzwD_DW4CIpPCUdUafPJB9xGXHVnmCxRyRKO4yr_12vPyR04GiEaa24gLVkjhjaERwc39VSu3_bjMLJ6561gq9gtiZtGI1uSgDIDC8gK2RXZYd8C5kou2JbdFIWTZ4aBj-cDwnMaN2SMEbrnVpaPNztPj-AyKZGfYyKvg-lqMDx8v64ze6rL7XDr_zbh129O326skaCQGgUpDvFZVPlsm6a5rYUssjr1wnU_yQ8GxyMl5QvvwEuC-Z5.aw4BCw.9WOT-zvrM61BCc5cOyGszBLokeU; HttpOnly; Path=/; SameSite=Lax
```

### 676-fwd-edit-company-locked

Arguments: `POST /customer-webhooks/00000000-0000-4000-8000-000000000601/edit`

at header set-cookie, line 1, column 467, char 466: expected "…J-6_PgEvufOhA.aw⟨3⟩", got "…J-6_PgEvufOhA.aw⟨4⟩BCw.SqiV8roP1dNF…"

header set-cookie:

```diff
- session=.eJyVkUFOwzAQRe-SNUGxm8RJDoBEEaxAlCJkTeNJY5HYkT1tVRB3xw0NLbBiY_k__T-eGb9HsKFWertxNUZV1NkauuhipG9_ce1dI8m-ogmQJbxhwGDFeZEAy9OCKSVYljERzqTmTDRJkfOQG9D1PqqeQ12lqXIIKlAFvl1ZcGoCaNRgtaEKXN3qLZ6j3xZCT-d65zQdAq32ZN2-UtjhD3AscJLk9kF7rMM1yC2OI07aEoxxj0TarP2U_9bTg4QGDPUwTI4TmCwbj67qwcD6W43el-NmJA62bqOKswlstAobRlWXGQDEiqUQp6LJ41Uyg5hnTTpLGyHSMgkFne0OnwSq12bs0HttjRxLLK_md0vg8VDKGy_pqct4DoZli_UsXuT3hcEH9ng9L-a727OoJ3CESgJFFRNlnoiiLMvLjIs0Kb4mkP_p8BAw0J-6_PgEvufOhA.aw3[..]; HttpOnly; Path=/; SameSite=Lax
+ session=.eJyVkUFOwzAQRe-SNUGxm8RJDoBEEaxAlCJkTeNJY5HYkT1tVRB3xw0NLbBiY_k__T-eGb9HsKFWertxNUZV1NkauuhipG9_ce1dI8m-ogmQJbxhwGDFeZEAy9OCKSVYljERzqTmTDRJkfOQG9D1PqqeQ12lqXIIKlAFvl1ZcGoCaNRgtaEKXN3qLZ6j3xZCT-d65zQdAq32ZN2-UtjhD3AscJLk9kF7rMM1yC2OI07aEoxxj0TarP2U_9bTg4QGDPUwTI4TmCwbj67qwcD6W43el-NmJA62bqOKswlstAobRlWXGQDEiqUQp6LJ41Uyg5hnTTpLGyHSMgkFne0OnwSq12bs0HttjRxLLK_md0vg8VDKGy_pqct4DoZli_UsXuT3hcEH9ng9L-a727OoJ3CESgJFFRNlnoiiLMvLjIs0Kb4mkP_p8BAw0J-6_PgEvufOhA.aw4BCw.SqiV8roP1dNF6xT5HFn4f0eTLuw; HttpOnly; Path=/; SameSite=Lax
```

at body, line 23, column 97, char 1425: expected "…jMjE3ZjA4NjIi.aw⟨3⟩", got "…jMjE3ZjA4NjIi.aw⟨4⟩BCw.4GBLECDw-Avx…"

body:

```diff
  ⋮
      <link href="/static/css/hookwise-console.css?v=5eb33b94e179" rel="stylesheet">
      <meta name="hookwise-logo-url" content="/static/img/logo.png?v=6bac096cb166">
      <meta name="hookwise-ticket-url-template" content="http://127.0.0.1:38923/v4_6_release/services/system_io/Service/fv_sr100_request.rails?service_recid={ticket_id}">
-     <meta name="csrf-token" content="IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw3[..]">
+     <meta name="csrf-token" content="IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw4BCw.4GBLECDw-Avxfa-zdZIJeXYvB_o">
      <meta name="hw-account" content="[..]">
      
      <meta name="hw-perms" content="audit:read dashboard:read endpoint:archive endpoint:read endpoint:test endpoint:write history:delete history:read history:retry secret:reveal secret:rotate settings:read settings:write tenantmap:read tenantmap:write user:manage user:read">
  ⋮
  </head>
  
  <body class="" hx-boost="true"
-     hx-headers='{"X-CSRFToken": "IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw3[..]"}'>
+     hx-headers='{"X-CSRFToken": "IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw4BCw.4GBLECDw-Avxfa-zdZIJeXYvB_o"}'>
      
      
  <svg xmlns="http://www.w3.org/2000/svg" class="hw-sprite" aria-hidden="true" focusable="false">
  ⋮
                  </a>
                  
                  <form action="/logout" method="POST" hx-boost="false" style="display: contents">
-                     <input type="hidden" name="csrf_token" value="IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw3[..]">
+                     <input type="hidden" name="csrf_token" value="IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw4BCw.4GBLECDw-Avxfa-zdZIJeXYvB_o">
                      <button type="submit" class="nav-link nav-logout">
                          
  <svg class="nav-icon" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true" focusable="false">
  ⋮
  <p class="text-secondary">Der Kunde übernimmt die weitere Alarmierung nach Empfang des Webhooks.</p></div>
  <div class="alert alert-danger" role="alert">Kunde und Quelle sind fest zugeordnet. Dafür bitte einen neuen Webhook anlegen.</div>
  <form method="post" class="glass-card p-4" hx-boost="false">
-   <input type="hidden" name="csrf_token" value="IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw3[..]">
+   <input type="hidden" name="csrf_token" value="IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw4BCw.4GBLECDw-Avxfa-zdZIJeXYvB_o">
    <input type="hidden" name="severity_filter_present" value="1">
    <input type="hidden" name="status_filter_present" value="1">
    <div class="row g-4">
  ⋮
```

### 677-fwd-edit-bad-slot

Arguments: `POST /customer-webhooks/00000000-0000-4000-8000-000000000601/edit`

at header set-cookie, line 1, column 467, char 466: expected "…J-6_PgEvufOhA.aw⟨3⟩", got "…J-6_PgEvufOhA.aw⟨4⟩BDA.wZIrDg-1_UeP…"

header set-cookie:

```diff
- session=.eJyVkUFOwzAQRe-SNUGxm8RJDoBEEaxAlCJkTeNJY5HYkT1tVRB3xw0NLbBiY_k__T-eGb9HsKFWertxNUZV1NkauuhipG9_ce1dI8m-ogmQJbxhwGDFeZEAy9OCKSVYljERzqTmTDRJkfOQG9D1PqqeQ12lqXIIKlAFvl1ZcGoCaNRgtaEKXN3qLZ6j3xZCT-d65zQdAq32ZN2-UtjhD3AscJLk9kF7rMM1yC2OI07aEoxxj0TarP2U_9bTg4QGDPUwTI4TmCwbj67qwcD6W43el-NmJA62bqOKswlstAobRlWXGQDEiqUQp6LJ41Uyg5hnTTpLGyHSMgkFne0OnwSq12bs0HttjRxLLK_md0vg8VDKGy_pqct4DoZli_UsXuT3hcEH9ng9L-a727OoJ3CESgJFFRNlnoiiLMvLjIs0Kb4mkP_p8BAw0J-6_PgEvufOhA.aw3[..]; HttpOnly; Path=/; SameSite=Lax
+ session=.eJyVkUFOwzAQRe-SNUGxm8RJDoBEEaxAlCJkTeNJY5HYkT1tVRB3xw0NLbBiY_k__T-eGb9HsKFWertxNUZV1NkauuhipG9_ce1dI8m-ogmQJbxhwGDFeZEAy9OCKSVYljERzqTmTDRJkfOQG9D1PqqeQ12lqXIIKlAFvl1ZcGoCaNRgtaEKXN3qLZ6j3xZCT-d65zQdAq32ZN2-UtjhD3AscJLk9kF7rMM1yC2OI07aEoxxj0TarP2U_9bTg4QGDPUwTI4TmCwbj67qwcD6W43el-NmJA62bqOKswlstAobRlWXGQDEiqUQp6LJ41Uyg5hnTTpLGyHSMgkFne0OnwSq12bs0HttjRxLLK_md0vg8VDKGy_pqct4DoZli_UsXuT3hcEH9ng9L-a727OoJ3CESgJFFRNlnoiiLMvLjIs0Kb4mkP_p8BAw0J-6_PgEvufOhA.aw4BDA.wZIrDg-1_UePP9p-bBaE4MbzBTs; HttpOnly; Path=/; SameSite=Lax
```

at body, line 23, column 97, char 1425: expected "…jMjE3ZjA4NjIi.aw⟨3⟩", got "…jMjE3ZjA4NjIi.aw⟨4⟩BDA.3ZCKdfbazvlZ…"

body:

```diff
  ⋮
      <link href="/static/css/hookwise-console.css?v=5eb33b94e179" rel="stylesheet">
      <meta name="hookwise-logo-url" content="/static/img/logo.png?v=6bac096cb166">
      <meta name="hookwise-ticket-url-template" content="http://127.0.0.1:38923/v4_6_release/services/system_io/Service/fv_sr100_request.rails?service_recid={ticket_id}">
-     <meta name="csrf-token" content="IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw3[..]">
+     <meta name="csrf-token" content="IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw4BDA.3ZCKdfbazvlZ_YZndTS8PHccMjo">
      <meta name="hw-account" content="[..]">
      
      <meta name="hw-perms" content="audit:read dashboard:read endpoint:archive endpoint:read endpoint:test endpoint:write history:delete history:read history:retry secret:reveal secret:rotate settings:read settings:write tenantmap:read tenantmap:write user:manage user:read">
  ⋮
  </head>
  
  <body class="" hx-boost="true"
-     hx-headers='{"X-CSRFToken": "IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw3[..]"}'>
+     hx-headers='{"X-CSRFToken": "IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw4BDA.3ZCKdfbazvlZ_YZndTS8PHccMjo"}'>
      
      
  <svg xmlns="http://www.w3.org/2000/svg" class="hw-sprite" aria-hidden="true" focusable="false">
  ⋮
                  </a>
                  
                  <form action="/logout" method="POST" hx-boost="false" style="display: contents">
-                     <input type="hidden" name="csrf_token" value="IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw3[..]">
+                     <input type="hidden" name="csrf_token" value="IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw4BDA.3ZCKdfbazvlZ_YZndTS8PHccMjo">
                      <button type="submit" class="nav-link nav-logout">
                          
  <svg class="nav-icon" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true" focusable="false">
  ⋮
  <p class="text-secondary">Der Kunde übernimmt die weitere Alarmierung nach Empfang des Webhooks.</p></div>
  <div class="alert alert-danger" role="alert">Ungültige Zielauswahl.</div>
  <form method="post" class="glass-card p-4" hx-boost="false">
-   <input type="hidden" name="csrf_token" value="IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw3[..]">
+   <input type="hidden" name="csrf_token" value="IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw4BDA.3ZCKdfbazvlZ_YZndTS8PHccMjo">
    <input type="hidden" name="severity_filter_present" value="1">
    <input type="hidden" name="status_filter_present" value="1">
    <div class="row g-4">
  ⋮
```

### 678-fwd-edit-severity-medium

Arguments: `POST /customer-webhooks/00000000-0000-4000-8000-000000000601/edit`

at header set-cookie, line 1, column 517, char 516: expected "…CwLGKlz_ES9TA.aw⟨3⟩", got "…CwLGKlz_ES9TA.aw⟨4⟩BDA.hPtHjMISlNRL…"

header set-cookie:

```diff
- session=.eJyVUsFunDAQ_ZWVz0tkCpiFWw_NtuqlUtpEUbVCgz0OKKxN7WFXaZR_70CCumpOPdnvad7Mm2c_i8YOEDuMov75LDbEh4iT1hij2IprH84QTO8eNto7h5p82DxgHLHXHQa6EoeXw1bARF0T_RQ0iloMXsMgXtnf72kdg23IP6JjcldVRuoKdKaVRNvmWZUZW1oFuWotKJtpU6VGsW7EcJxdcl_TUx0QDLOGzbeePa4EOjP63lENQXf9CS-pf0sII13ic-hpFnR95EWf1vq_kMIT44iarwxPuGy0Yk-wyCMScWRx1RM6cHSE8T3xOvHwtl2Do9edqD-kKzH1hlOSqoDUFiZRu6xIcikxqaSxSWuLNstbm5q84LbBD3PQU8SwuIix965ZOuy_7Ifz49133O3VZ7w9hY_3N_t7-HrT3pY_vv2Sp2v6lKi7oijjhTQSBELTAH-LtKyULPm9qqsylbtCldtlUvM_DmeBg-Ps0vOCwLGKlz_ES9TA.aw3[..]; HttpOnly; Path=/; SameSite=Lax
+ session=.eJyVUsFunDAQ_ZWVz0tkCpiFWw_NtuqlUtpEUbVCgz0OKKxN7WFXaZR_70CCumpOPdnvad7Mm2c_i8YOEDuMov75LDbEh4iT1hij2IprH84QTO8eNto7h5p82DxgHLHXHQa6EoeXw1bARF0T_RQ0iloMXsMgXtnf72kdg23IP6JjcldVRuoKdKaVRNvmWZUZW1oFuWotKJtpU6VGsW7EcJxdcl_TUx0QDLOGzbeePa4EOjP63lENQXf9CS-pf0sII13ic-hpFnR95EWf1vq_kMIT44iarwxPuGy0Yk-wyCMScWRx1RM6cHSE8T3xOvHwtl2Do9edqD-kKzH1hlOSqoDUFiZRu6xIcikxqaSxSWuLNstbm5q84LbBD3PQU8SwuIix965ZOuy_7Ifz49133O3VZ7w9hY_3N_t7-HrT3pY_vv2Sp2v6lKi7oijjhTQSBELTAH-LtKyULPm9qqsylbtCldtlUvM_DmeBg-Ps0vOCwLGKlz_ES9TA.aw4BDA.hPtHjMISlNRLGMtiFNIwFXl1Fs4; HttpOnly; Path=/; SameSite=Lax
```

### 679-fwd-edit-drop-target

Arguments: `POST /customer-webhooks/00000000-0000-4000-8000-000000000601/edit`

at header set-cookie, line 1, column 533, char 532: expected "…Ml5QvvwEuC-Z5.aw⟨3⟩", got "…Ml5QvvwEuC-Z5.aw⟨4⟩BDQ.xRSKjOq_yt97…"

header set-cookie:

```diff
- session=.eJyVktFunDAQRX9l5ecQYS9g4AMidav2qVXTVCtr1h4Wq2Aje8gqjfLv9ZKQ3bZPfQHu0dzhztjPTHUDxB4ja388sw2lF4uz1hgju2F3PpwgGOuOG-2dQ00-bI4YJ7S6x0C3bP-yv2EwU6-in4NG1rLBaxjYK_31L9YxdIr8T3QJ8lx0HDgchKhz4FVRc2MkL0su0zPXgssuryuRfBOG8Zwy9TWW2oBgEjUp_MGnjCtAZyZvHbUQdG8f8Rr9XUIY6VqfgqWzobcxDfrUGhzwD_DW4CIpPCUdUafPJB9xGXHVnmCxRyRKO4yr_12vPyR04GiEaa24gLVkjhjaERwc39VSu3_bjMLJ6561gq9gtiZtGI1uSgDIDC8gK2RXZYd8C5kou2JbdFIWTZ4aBj-cDwnMaN2SMEbrnVpaPNztPj-AyKZGfYyKvg-lqMDx8v64ze6rL7XDr_zbh129O326skaCQGgUpDvFZVPlsm6a5rYUssjr1wnU_yQ8GxyMl5QvvwEuC-Z5.aw3[..]; HttpOnly; Path=/; SameSite=Lax
+ session=.eJyVktFunDAQRX9l5ecQYS9g4AMidav2qVXTVCtr1h4Wq2Aje8gqjfLv9ZKQ3bZPfQHu0dzhztjPTHUDxB4ja388sw2lF4uz1hgju2F3PpwgGOuOG-2dQ00-bI4YJ7S6x0C3bP-yv2EwU6-in4NG1rLBaxjYK_31L9YxdIr8T3QJ8lx0HDgchKhz4FVRc2MkL0su0zPXgssuryuRfBOG8Zwy9TWW2oBgEjUp_MGnjCtAZyZvHbUQdG8f8Rr9XUIY6VqfgqWzobcxDfrUGhzwD_DW4CIpPCUdUafPJB9xGXHVnmCxRyRKO4yr_12vPyR04GiEaa24gLVkjhjaERwc39VSu3_bjMLJ6561gq9gtiZtGI1uSgDIDC8gK2RXZYd8C5kou2JbdFIWTZ4aBj-cDwnMaN2SMEbrnVpaPNztPj-AyKZGfYyKvg-lqMDx8v64ze6rL7XDr_zbh129O326skaCQGgUpDvFZVPlsm6a5rYUssjr1wnU_yQ8GxyMl5QvvwEuC-Z5.aw4BDQ.xRSKjOq_yt977xc0gAYNizp_BJg; HttpOnly; Path=/; SameSite=Lax
```

### 680-fwd-edit-pd-clear-key

Arguments: `POST /customer-webhooks/00000000-0000-4000-8000-000000000603/edit`

at header set-cookie, line 1, column 467, char 466: expected "…J-6_PgEvufOhA.aw⟨3⟩", got "…J-6_PgEvufOhA.aw⟨4⟩BDQ.E5Oeij7Hzpx_…"

header set-cookie:

```diff
- session=.eJyVkUFOwzAQRe-SNUGxm8RJDoBEEaxAlCJkTeNJY5HYkT1tVRB3xw0NLbBiY_k__T-eGb9HsKFWertxNUZV1NkauuhipG9_ce1dI8m-ogmQJbxhwGDFeZEAy9OCKSVYljERzqTmTDRJkfOQG9D1PqqeQ12lqXIIKlAFvl1ZcGoCaNRgtaEKXN3qLZ6j3xZCT-d65zQdAq32ZN2-UtjhD3AscJLk9kF7rMM1yC2OI07aEoxxj0TarP2U_9bTg4QGDPUwTI4TmCwbj67qwcD6W43el-NmJA62bqOKswlstAobRlWXGQDEiqUQp6LJ41Uyg5hnTTpLGyHSMgkFne0OnwSq12bs0HttjRxLLK_md0vg8VDKGy_pqct4DoZli_UsXuT3hcEH9ng9L-a727OoJ3CESgJFFRNlnoiiLMvLjIs0Kb4mkP_p8BAw0J-6_PgEvufOhA.aw3[..]; HttpOnly; Path=/; SameSite=Lax
+ session=.eJyVkUFOwzAQRe-SNUGxm8RJDoBEEaxAlCJkTeNJY5HYkT1tVRB3xw0NLbBiY_k__T-eGb9HsKFWertxNUZV1NkauuhipG9_ce1dI8m-ogmQJbxhwGDFeZEAy9OCKSVYljERzqTmTDRJkfOQG9D1PqqeQ12lqXIIKlAFvl1ZcGoCaNRgtaEKXN3qLZ6j3xZCT-d65zQdAq32ZN2-UtjhD3AscJLk9kF7rMM1yC2OI07aEoxxj0TarP2U_9bTg4QGDPUwTI4TmCwbj67qwcD6W43el-NmJA62bqOKswlstAobRlWXGQDEiqUQp6LJ41Uyg5hnTTpLGyHSMgkFne0OnwSq12bs0HttjRxLLK_md0vg8VDKGy_pqct4DoZli_UsXuT3hcEH9ng9L-a727OoJ3CESgJFFRNlnoiiLMvLjIs0Kb4mkP_p8BAw0J-6_PgEvufOhA.aw4BDQ.E5Oeij7Hzpx_aBm-8GEAmvHlooY; HttpOnly; Path=/; SameSite=Lax
```

at body, line 23, column 97, char 1425: expected "…jMjE3ZjA4NjIi.aw⟨3⟩", got "…jMjE3ZjA4NjIi.aw⟨4⟩BDQ.gKDB4et6pwvj…"

body:

```diff
  ⋮
      <link href="/static/css/hookwise-console.css?v=5eb33b94e179" rel="stylesheet">
      <meta name="hookwise-logo-url" content="/static/img/logo.png?v=6bac096cb166">
      <meta name="hookwise-ticket-url-template" content="http://127.0.0.1:38923/v4_6_release/services/system_io/Service/fv_sr100_request.rails?service_recid={ticket_id}">
-     <meta name="csrf-token" content="IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw3[..]">
+     <meta name="csrf-token" content="IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw4BDQ.gKDB4et6pwvjr_EqmNLvtALE4kE">
      <meta name="hw-account" content="[..]">
      
      <meta name="hw-perms" content="audit:read dashboard:read endpoint:archive endpoint:read endpoint:test endpoint:write history:delete history:read history:retry secret:reveal secret:rotate settings:read settings:write tenantmap:read tenantmap:write user:manage user:read">
  ⋮
  </head>
  
  <body class="" hx-boost="true"
-     hx-headers='{"X-CSRFToken": "IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw3[..]"}'>
+     hx-headers='{"X-CSRFToken": "IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw4BDQ.gKDB4et6pwvjr_EqmNLvtALE4kE"}'>
      
      
  <svg xmlns="http://www.w3.org/2000/svg" class="hw-sprite" aria-hidden="true" focusable="false">
  ⋮
                  </a>
                  
                  <form action="/logout" method="POST" hx-boost="false" style="display: contents">
-                     <input type="hidden" name="csrf_token" value="IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw3[..]">
+                     <input type="hidden" name="csrf_token" value="IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw4BDQ.gKDB4et6pwvjr_EqmNLvtALE4kE">
                      <button type="submit" class="nav-link nav-logout">
                          
  <svg class="nav-icon" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true" focusable="false">
  ⋮
  <p class="text-secondary">Der Kunde übernimmt die weitere Alarmierung nach Empfang des Webhooks.</p></div>
  <div class="alert alert-danger" role="alert">Für PagerDuty ist ein Integration Key erforderlich (kein REST-API-Token).</div>
  <form method="post" class="glass-card p-4" hx-boost="false">
-   <input type="hidden" name="csrf_token" value="IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw3[..]">
+   <input type="hidden" name="csrf_token" value="IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw4BDQ.gKDB4et6pwvjr_EqmNLvtALE4kE">
    <input type="hidden" name="severity_filter_present" value="1">
    <input type="hidden" name="status_filter_present" value="1">
    <div class="row g-4">
  ⋮
```

### 681-fwd-edit-pd-to-hookwise

Arguments: `POST /customer-webhooks/00000000-0000-4000-8000-000000000603/edit`

at header set-cookie, line 1, column 533, char 532: expected "…Ml5QvvwEuC-Z5.aw⟨3⟩", got "…Ml5QvvwEuC-Z5.aw⟨4⟩BDg.vv0x45woVIrB…"

header set-cookie:

```diff
- session=.eJyVktFunDAQRX9l5ecQYS9g4AMidav2qVXTVCtr1h4Wq2Aje8gqjfLv9ZKQ3bZPfQHu0dzhztjPTHUDxB4ja388sw2lF4uz1hgju2F3PpwgGOuOG-2dQ00-bI4YJ7S6x0C3bP-yv2EwU6-in4NG1rLBaxjYK_31L9YxdIr8T3QJ8lx0HDgchKhz4FVRc2MkL0su0zPXgssuryuRfBOG8Zwy9TWW2oBgEjUp_MGnjCtAZyZvHbUQdG8f8Rr9XUIY6VqfgqWzobcxDfrUGhzwD_DW4CIpPCUdUafPJB9xGXHVnmCxRyRKO4yr_12vPyR04GiEaa24gLVkjhjaERwc39VSu3_bjMLJ6561gq9gtiZtGI1uSgDIDC8gK2RXZYd8C5kou2JbdFIWTZ4aBj-cDwnMaN2SMEbrnVpaPNztPj-AyKZGfYyKvg-lqMDx8v64ze6rL7XDr_zbh129O326skaCQGgUpDvFZVPlsm6a5rYUssjr1wnU_yQ8GxyMl5QvvwEuC-Z5.aw3[..]; HttpOnly; Path=/; SameSite=Lax
+ session=.eJyVktFunDAQRX9l5ecQYS9g4AMidav2qVXTVCtr1h4Wq2Aje8gqjfLv9ZKQ3bZPfQHu0dzhztjPTHUDxB4ja388sw2lF4uz1hgju2F3PpwgGOuOG-2dQ00-bI4YJ7S6x0C3bP-yv2EwU6-in4NG1rLBaxjYK_31L9YxdIr8T3QJ8lx0HDgchKhz4FVRc2MkL0su0zPXgssuryuRfBOG8Zwy9TWW2oBgEjUp_MGnjCtAZyZvHbUQdG8f8Rr9XUIY6VqfgqWzobcxDfrUGhzwD_DW4CIpPCUdUafPJB9xGXHVnmCxRyRKO4yr_12vPyR04GiEaa24gLVkjhjaERwc39VSu3_bjMLJ6561gq9gtiZtGI1uSgDIDC8gK2RXZYd8C5kou2JbdFIWTZ4aBj-cDwnMaN2SMEbrnVpaPNztPj-AyKZGfYyKvg-lqMDx8v64ze6rL7XDr_zbh129O326skaCQGgUpDvFZVPlsm6a5rYUssjr1wnU_yQ8GxyMl5QvvwEuC-Z5.aw4BDg.vv0x45woVIrBHzwMuDMmPMsVFGY; HttpOnly; Path=/; SameSite=Lax
```

### 685-fwd-toggle-admin

Arguments: `POST /customer-webhooks/00000000-0000-4000-8000-000000000602/toggle`

at header set-cookie, line 1, column 467, char 466: expected "…J-6_PgEvufOhA.aw⟨3⟩", got "…J-6_PgEvufOhA.aw⟨4⟩BDw.5KOeame7xdsf…"

header set-cookie:

```diff
- session=.eJyVkUFOwzAQRe-SNUGxm8RJDoBEEaxAlCJkTeNJY5HYkT1tVRB3xw0NLbBiY_k__T-eGb9HsKFWertxNUZV1NkauuhipG9_ce1dI8m-ogmQJbxhwGDFeZEAy9OCKSVYljERzqTmTDRJkfOQG9D1PqqeQ12lqXIIKlAFvl1ZcGoCaNRgtaEKXN3qLZ6j3xZCT-d65zQdAq32ZN2-UtjhD3AscJLk9kF7rMM1yC2OI07aEoxxj0TarP2U_9bTg4QGDPUwTI4TmCwbj67qwcD6W43el-NmJA62bqOKswlstAobRlWXGQDEiqUQp6LJ41Uyg5hnTTpLGyHSMgkFne0OnwSq12bs0HttjRxLLK_md0vg8VDKGy_pqct4DoZli_UsXuT3hcEH9ng9L-a727OoJ3CESgJFFRNlnoiiLMvLjIs0Kb4mkP_p8BAw0J-6_PgEvufOhA.aw3[..]; HttpOnly; Path=/; SameSite=Lax
+ session=.eJyVkUFOwzAQRe-SNUGxm8RJDoBEEaxAlCJkTeNJY5HYkT1tVRB3xw0NLbBiY_k__T-eGb9HsKFWertxNUZV1NkauuhipG9_ce1dI8m-ogmQJbxhwGDFeZEAy9OCKSVYljERzqTmTDRJkfOQG9D1PqqeQ12lqXIIKlAFvl1ZcGoCaNRgtaEKXN3qLZ6j3xZCT-d65zQdAq32ZN2-UtjhD3AscJLk9kF7rMM1yC2OI07aEoxxj0TarP2U_9bTg4QGDPUwTI4TmCwbj67qwcD6W43el-NmJA62bqOKswlstAobRlWXGQDEiqUQp6LJ41Uyg5hnTTpLGyHSMgkFne0OnwSq12bs0HttjRxLLK_md0vg8VDKGy_pqct4DoZli_UsXuT3hcEH9ng9L-a727OoJ3CESgJFFRNlnoiiLMvLjIs0Kb4mkP_p8BAw0J-6_PgEvufOhA.aw4BDw.5KOeame7xdsf0EdKwo99Im0xwSg; HttpOnly; Path=/; SameSite=Lax
```

### 686-fwd-toggle-operator

Arguments: `POST /customer-webhooks/00000000-0000-4000-8000-000000000601/toggle`

at header set-cookie, line 1, column 453, char 452: expected "…wZ_U-vwCrDrzL.aw⟨3⟩", got "…wZ_U-vwCrDrzL.aw⟨4⟩BDw.57oSLHFli9Ne…"

header set-cookie:

```diff
- session=.eJyVkU9PwzAMxb9LzytKaZv-uXGAgrggDTZNCFVu4tBqXVMSt9NAfHeyQsXETtzyfvKzn50PDwaqS6sHI9DLvVYLaL3FRN_PsbBGlaS32DmYZplkIgMRCs5QVVGYhVIlikPEKwVchUJmgeTO16PZWS9_dn1lQ7lBkI5KsHWlwcgZYCd73XSUgxF1M-Ip-ltCaOlU701DR0PdWNLmMNf_SjIHpy0K93RyxGmjWWuCyW6RqOle7ewn7KCjHfTn4Hviy892JfZa1F5-GcxgaKS7EuMxBCqWPk_D2I8YQz9jUvmViqswqlQgo9i1Nbo9HnqwaKYU1ja6K6cOxV3R7rfrR0wLfour0VxtlsUG7pfVKnl6eGPjDV37fB3HiT2xWgJDKEsgLw-SjLPE_Vd2kQQsjXmymCaV_0l4NHSwO6bUbkFwZ_U-vwCrDrzL.aw3[..]; HttpOnly; Path=/; SameSite=Lax
+ session=.eJyVkU9PwzAMxb9LzytKaZv-uXGAgrggDTZNCFVu4tBqXVMSt9NAfHeyQsXETtzyfvKzn50PDwaqS6sHI9DLvVYLaL3FRN_PsbBGlaS32DmYZplkIgMRCs5QVVGYhVIlikPEKwVchUJmgeTO16PZWS9_dn1lQ7lBkI5KsHWlwcgZYCd73XSUgxF1M-Ip-ltCaOlU701DR0PdWNLmMNf_SjIHpy0K93RyxGmjWWuCyW6RqOle7ewn7KCjHfTn4Hviy892JfZa1F5-GcxgaKS7EuMxBCqWPk_D2I8YQz9jUvmViqswqlQgo9i1Nbo9HnqwaKYU1ja6K6cOxV3R7rfrR0wLfour0VxtlsUG7pfVKnl6eGPjDV37fB3HiT2xWgJDKEsgLw-SjLPE_Vd2kQQsjXmymCaV_0l4NHSwO6bUbkFwZ_U-vwCrDrzL.aw4BDw.57oSLHFli9Ne83iDBRcAtI8WO0E; HttpOnly; Path=/; SameSite=Lax
```

### 687-fwd-toggle-viewer

Arguments: `POST /customer-webhooks/00000000-0000-4000-8000-000000000601/toggle`

at header set-cookie, line 1, column 389, char 388: expected "…uf_X8_ALNfozv.aw⟨3⟩", got "…uf_X8_ALNfozv.aw⟨4⟩BEA.omcJdPr2S3P7…"

header set-cookie:

```diff
- session=.eJyVj0FPxCAUhP8L560pXUqhNzXezKqbqAdjCIXHltgFFqira_zvdlebmHjyON_LzJv5QHLMvUh-jApQiwav5IAWJ3r4i1WKRmT_Am6CROFa07o2YDpCSKcZLQ03VU2ZqTsCuCLAmcaTL0DcJtQ-IS1T33kZdRtB6ukCTgdvXZ51b1P28X2WCXK2bpNmncFJl7cyfIPnn2gBwasetRWewWj1VJFVtVRsWRXSUFqQsiFFp7EuNGVlSSrSYUOn1OiH48pXC3uIp68pWe_EKWP9cI93b2EtiovNzeNypYfrcXclzy85dTasVnvl727xgZiw_2VNWcYMWsiMWtxwWjaMc37GmoYQShZoTBDFfzoeDU5uf_X8_ALNfozv.aw3[..]; HttpOnly; Path=/; SameSite=Lax
+ session=.eJyVj0FPxCAUhP8L560pXUqhNzXezKqbqAdjCIXHltgFFqira_zvdlebmHjyON_LzJv5QHLMvUh-jApQiwav5IAWJ3r4i1WKRmT_Am6CROFa07o2YDpCSKcZLQ03VU2ZqTsCuCLAmcaTL0DcJtQ-IS1T33kZdRtB6ukCTgdvXZ51b1P28X2WCXK2bpNmncFJl7cyfIPnn2gBwasetRWewWj1VJFVtVRsWRXSUFqQsiFFp7EuNGVlSSrSYUOn1OiH48pXC3uIp68pWe_EKWP9cI93b2EtiovNzeNypYfrcXclzy85dTasVnvl727xgZiw_2VNWcYMWsiMWtxwWjaMc37GmoYQShZoTBDFfzoeDU5uf_X8_ALNfozv.aw4BEA.omcJdPr2S3P7bm6hElGUfHlO41s; HttpOnly; Path=/; SameSite=Lax
```

### 688-fwd-toggle-missing

Arguments: `POST /customer-webhooks/00000000-0000-4000-8000-000000000699/toggle`

at header set-cookie, line 1, column 467, char 466: expected "…J-6_PgEvufOhA.aw⟨3⟩", got "…J-6_PgEvufOhA.aw⟨4⟩BEA.fZygvItJ7gRV…"

header set-cookie:

```diff
- session=.eJyVkUFOwzAQRe-SNUGxm8RJDoBEEaxAlCJkTeNJY5HYkT1tVRB3xw0NLbBiY_k__T-eGb9HsKFWertxNUZV1NkauuhipG9_ce1dI8m-ogmQJbxhwGDFeZEAy9OCKSVYljERzqTmTDRJkfOQG9D1PqqeQ12lqXIIKlAFvl1ZcGoCaNRgtaEKXN3qLZ6j3xZCT-d65zQdAq32ZN2-UtjhD3AscJLk9kF7rMM1yC2OI07aEoxxj0TarP2U_9bTg4QGDPUwTI4TmCwbj67qwcD6W43el-NmJA62bqOKswlstAobRlWXGQDEiqUQp6LJ41Uyg5hnTTpLGyHSMgkFne0OnwSq12bs0HttjRxLLK_md0vg8VDKGy_pqct4DoZli_UsXuT3hcEH9ng9L-a727OoJ3CESgJFFRNlnoiiLMvLjIs0Kb4mkP_p8BAw0J-6_PgEvufOhA.aw3[..]; HttpOnly; Path=/; SameSite=Lax
+ session=.eJyVkUFOwzAQRe-SNUGxm8RJDoBEEaxAlCJkTeNJY5HYkT1tVRB3xw0NLbBiY_k__T-eGb9HsKFWertxNUZV1NkauuhipG9_ce1dI8m-ogmQJbxhwGDFeZEAy9OCKSVYljERzqTmTDRJkfOQG9D1PqqeQ12lqXIIKlAFvl1ZcGoCaNRgtaEKXN3qLZ6j3xZCT-d65zQdAq32ZN2-UtjhD3AscJLk9kF7rMM1yC2OI07aEoxxj0TarP2U_9bTg4QGDPUwTI4TmCwbj67qwcD6W43el-NmJA62bqOKswlstAobRlWXGQDEiqUQp6LJ41Uyg5hnTTpLGyHSMgkFne0OnwSq12bs0HttjRxLLK_md0vg8VDKGy_pqct4DoZli_UsXuT3hcEH9ng9L-a727OoJ3CESgJFFRNlnoiiLMvLjIs0Kb4mkP_p8BAw0J-6_PgEvufOhA.aw4BEA.fZygvItJ7gRVKp27ObL1NZgp4tc; HttpOnly; Path=/; SameSite=Lax
```

at body, line 23, column 97, char 1402: expected "…jMjE3ZjA4NjIi.aw⟨3⟩", got "…jMjE3ZjA4NjIi.aw⟨4⟩BEA.7O4YaTQSb7j7…"

body:

```diff
  ⋮
      <link href="/static/css/hookwise-console.css?v=5eb33b94e179" rel="stylesheet">
      <meta name="hookwise-logo-url" content="/static/img/logo.png?v=6bac096cb166">
      <meta name="hookwise-ticket-url-template" content="http://127.0.0.1:38923/v4_6_release/services/system_io/Service/fv_sr100_request.rails?service_recid={ticket_id}">
-     <meta name="csrf-token" content="IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw3[..]">
+     <meta name="csrf-token" content="IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw4BEA.7O4YaTQSb7j7-rQOKsCJ5xj53N4">
      <meta name="hw-account" content="[..]">
      
      <meta name="hw-perms" content="audit:read dashboard:read endpoint:archive endpoint:read endpoint:test endpoint:write history:delete history:read history:retry secret:reveal secret:rotate settings:read settings:write tenantmap:read tenantmap:write user:manage user:read">
  ⋮
  </head>
  
  <body class="" hx-boost="true"
-     hx-headers='{"X-CSRFToken": "IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw3[..]"}'>
+     hx-headers='{"X-CSRFToken": "IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw4BEA.7O4YaTQSb7j7-rQOKsCJ5xj53N4"}'>
      
      
  <svg xmlns="http://www.w3.org/2000/svg" class="hw-sprite" aria-hidden="true" focusable="false">
  ⋮
                  </a>
                  
                  <form action="/logout" method="POST" hx-boost="false" style="display: contents">
-                     <input type="hidden" name="csrf_token" value="IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw3[..]">
+                     <input type="hidden" name="csrf_token" value="IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw4BEA.7O4YaTQSb7j7-rQOKsCJ5xj53N4">
                      <button type="submit" class="nav-link nav-logout">
                          
  <svg class="nav-icon" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true" focusable="false">
  ⋮
```

### 690-fwd-clear-admin

Arguments: `POST /customer-webhooks/00000000-0000-4000-8000-000000000601/deliveries/clear`

at header set-cookie, line 1, column 551, char 550: expected "…OeU738A-UTvAw.aw⟨3⟩", got "…OeU738A-UTvAw.aw⟨4⟩BEQ.8TP_aJDaAmlh…"

header set-cookie:

```diff
- session=.eJyVkt1uozAQhV8F-bpE2OH_ASo1q616sattu4rQxB6CVbCRPTRqq777OjQ02d2r3gDnY874zMAba9oefIee1b_fWEThxvwkJXrPrti1dQdwSpt91GlP1r1EskdwqFbRHZr5hcJeP6PT6KMDOoyecKQV275vrxhM1DXeTk4iq1lvJfTsg77-j6V3bUP2CU2APBEtBw47IcoEeJ6WXKmCZxkvwjWRghdtUuYi-EZ0wzF96Ks01Q5BBarCUDsbsi8gpB2tNlSDk10IfIn-LSH0dKkPTtPRcNpBHUbGv8CpwVmSewnaowyPQT7jPOKiLcFs90gUVugX_6deDiQ0YGiAcak4g6Vk8ujqAQzsP9Vcuz1tpsHRyo7Vgi9g0ipsGJWsMgCIFU8hTos2j3fJGmKRtek6bYsirZLQ0Nn--JFADdrMCb3X1jRzi8frze0jiHismm--oYc-EzkYnt3v1_F9_qM0-JP_utmUm8P3C6sncISqgfCv8aLKk6KsqmqViSJNyo8Jmq8kPBoMDOeU738A-UTvAw.aw3[..]; HttpOnly; Path=/; SameSite=Lax
+ session=.eJyVkt1uozAQhV8F-bpE2OH_ASo1q616sattu4rQxB6CVbCRPTRqq777OjQ02d2r3gDnY874zMAba9oefIee1b_fWEThxvwkJXrPrti1dQdwSpt91GlP1r1EskdwqFbRHZr5hcJeP6PT6KMDOoyecKQV275vrxhM1DXeTk4iq1lvJfTsg77-j6V3bUP2CU2APBEtBw47IcoEeJ6WXKmCZxkvwjWRghdtUuYi-EZ0wzF96Ks01Q5BBarCUDsbsi8gpB2tNlSDk10IfIn-LSH0dKkPTtPRcNpBHUbGv8CpwVmSewnaowyPQT7jPOKiLcFs90gUVugX_6deDiQ0YGiAcak4g6Vk8ujqAQzsP9Vcuz1tpsHRyo7Vgi9g0ipsGJWsMgCIFU8hTos2j3fJGmKRtek6bYsirZLQ0Nn--JFADdrMCb3X1jRzi8frze0jiHismm--oYc-EzkYnt3v1_F9_qM0-JP_utmUm8P3C6sncISqgfCv8aLKk6KsqmqViSJNyo8Jmq8kPBoMDOeU738A-UTvAw.aw4BEQ.8TP_aJDaAmlhtjyE_nuWmDTjtPQ; HttpOnly; Path=/; SameSite=Lax
```

### 691-fwd-clear-operator

Arguments: `POST /customer-webhooks/00000000-0000-4000-8000-000000000601/deliveries/clear`

at header set-cookie, line 1, column 453, char 452: expected "…wZ_U-vwCrDrzL.aw⟨3⟩", got "…wZ_U-vwCrDrzL.aw⟨4⟩BEQ.aWmNYXNzszzv…"

header set-cookie:

```diff
- session=.eJyVkU9PwzAMxb9LzytKaZv-uXGAgrggDTZNCFVu4tBqXVMSt9NAfHeyQsXETtzyfvKzn50PDwaqS6sHI9DLvVYLaL3FRN_PsbBGlaS32DmYZplkIgMRCs5QVVGYhVIlikPEKwVchUJmgeTO16PZWS9_dn1lQ7lBkI5KsHWlwcgZYCd73XSUgxF1M-Ip-ltCaOlU701DR0PdWNLmMNf_SjIHpy0K93RyxGmjWWuCyW6RqOle7ewn7KCjHfTn4Hviy892JfZa1F5-GcxgaKS7EuMxBCqWPk_D2I8YQz9jUvmViqswqlQgo9i1Nbo9HnqwaKYU1ja6K6cOxV3R7rfrR0wLfour0VxtlsUG7pfVKnl6eGPjDV37fB3HiT2xWgJDKEsgLw-SjLPE_Vd2kQQsjXmymCaV_0l4NHSwO6bUbkFwZ_U-vwCrDrzL.aw3[..]; HttpOnly; Path=/; SameSite=Lax
+ session=.eJyVkU9PwzAMxb9LzytKaZv-uXGAgrggDTZNCFVu4tBqXVMSt9NAfHeyQsXETtzyfvKzn50PDwaqS6sHI9DLvVYLaL3FRN_PsbBGlaS32DmYZplkIgMRCs5QVVGYhVIlikPEKwVchUJmgeTO16PZWS9_dn1lQ7lBkI5KsHWlwcgZYCd73XSUgxF1M-Ip-ltCaOlU701DR0PdWNLmMNf_SjIHpy0K93RyxGmjWWuCyW6RqOle7ewn7KCjHfTn4Hviy892JfZa1F5-GcxgaKS7EuMxBCqWPk_D2I8YQz9jUvmViqswqlQgo9i1Nbo9HnqwaKYU1ja6K6cOxV3R7rfrR0wLfour0VxtlsUG7pfVKnl6eGPjDV37fB3HiT2xWgJDKEsgLw-SjLPE_Vd2kQQsjXmymCaV_0l4NHSwO6bUbkFwZ_U-vwCrDrzL.aw4BEQ.aWmNYXNzszzvAMhMoQIoUtz9ibQ; HttpOnly; Path=/; SameSite=Lax
```

### 692-fwd-clear-viewer

Arguments: `POST /customer-webhooks/00000000-0000-4000-8000-000000000601/deliveries/clear`

at header set-cookie, line 1, column 389, char 388: expected "…uf_X8_ALNfozv.aw⟨3⟩", got "…uf_X8_ALNfozv.aw⟨4⟩BEQ.2IXPIO2GEyu7…"

header set-cookie:

```diff
- session=.eJyVj0FPxCAUhP8L560pXUqhNzXezKqbqAdjCIXHltgFFqira_zvdlebmHjyON_LzJv5QHLMvUh-jApQiwav5IAWJ3r4i1WKRmT_Am6CROFa07o2YDpCSKcZLQ03VU2ZqTsCuCLAmcaTL0DcJtQ-IS1T33kZdRtB6ukCTgdvXZ51b1P28X2WCXK2bpNmncFJl7cyfIPnn2gBwasetRWewWj1VJFVtVRsWRXSUFqQsiFFp7EuNGVlSSrSYUOn1OiH48pXC3uIp68pWe_EKWP9cI93b2EtiovNzeNypYfrcXclzy85dTasVnvl727xgZiw_2VNWcYMWsiMWtxwWjaMc37GmoYQShZoTBDFfzoeDU5uf_X8_ALNfozv.aw3[..]; HttpOnly; Path=/; SameSite=Lax
+ session=.eJyVj0FPxCAUhP8L560pXUqhNzXezKqbqAdjCIXHltgFFqira_zvdlebmHjyON_LzJv5QHLMvUh-jApQiwav5IAWJ3r4i1WKRmT_Am6CROFa07o2YDpCSKcZLQ03VU2ZqTsCuCLAmcaTL0DcJtQ-IS1T33kZdRtB6ukCTgdvXZ51b1P28X2WCXK2bpNmncFJl7cyfIPnn2gBwasetRWewWj1VJFVtVRsWRXSUFqQsiFFp7EuNGVlSSrSYUOn1OiH48pXC3uIp68pWe_EKWP9cI93b2EtiovNzeNypYfrcXclzy85dTasVnvl727xgZiw_2VNWcYMWsiMWtxwWjaMc37GmoYQShZoTBDFfzoeDU5uf_X8_ALNfozv.aw4BEQ.2IXPIO2GEyu7D0jCghsMZsuAQSI; HttpOnly; Path=/; SameSite=Lax
```

### 693-fwd-clear-missing

Arguments: `POST /customer-webhooks/00000000-0000-4000-8000-000000000699/deliveries/clear`

at header set-cookie, line 1, column 467, char 466: expected "…J-6_PgEvufOhA.aw⟨3⟩", got "…J-6_PgEvufOhA.aw⟨4⟩BEg.2LCruNJ0k2Jo…"

header set-cookie:

```diff
- session=.eJyVkUFOwzAQRe-SNUGxm8RJDoBEEaxAlCJkTeNJY5HYkT1tVRB3xw0NLbBiY_k__T-eGb9HsKFWertxNUZV1NkauuhipG9_ce1dI8m-ogmQJbxhwGDFeZEAy9OCKSVYljERzqTmTDRJkfOQG9D1PqqeQ12lqXIIKlAFvl1ZcGoCaNRgtaEKXN3qLZ6j3xZCT-d65zQdAq32ZN2-UtjhD3AscJLk9kF7rMM1yC2OI07aEoxxj0TarP2U_9bTg4QGDPUwTI4TmCwbj67qwcD6W43el-NmJA62bqOKswlstAobRlWXGQDEiqUQp6LJ41Uyg5hnTTpLGyHSMgkFne0OnwSq12bs0HttjRxLLK_md0vg8VDKGy_pqct4DoZli_UsXuT3hcEH9ng9L-a727OoJ3CESgJFFRNlnoiiLMvLjIs0Kb4mkP_p8BAw0J-6_PgEvufOhA.aw3[..]; HttpOnly; Path=/; SameSite=Lax
+ session=.eJyVkUFOwzAQRe-SNUGxm8RJDoBEEaxAlCJkTeNJY5HYkT1tVRB3xw0NLbBiY_k__T-eGb9HsKFWertxNUZV1NkauuhipG9_ce1dI8m-ogmQJbxhwGDFeZEAy9OCKSVYljERzqTmTDRJkfOQG9D1PqqeQ12lqXIIKlAFvl1ZcGoCaNRgtaEKXN3qLZ6j3xZCT-d65zQdAq32ZN2-UtjhD3AscJLk9kF7rMM1yC2OI07aEoxxj0TarP2U_9bTg4QGDPUwTI4TmCwbj67qwcD6W43el-NmJA62bqOKswlstAobRlWXGQDEiqUQp6LJ41Uyg5hnTTpLGyHSMgkFne0OnwSq12bs0HttjRxLLK_md0vg8VDKGy_pqct4DoZli_UsXuT3hcEH9ng9L-a727OoJ3CESgJFFRNlnoiiLMvLjIs0Kb4mkP_p8BAw0J-6_PgEvufOhA.aw4BEg.2LCruNJ0k2JoiE-cwmK8r8Git0s; HttpOnly; Path=/; SameSite=Lax
```

at body, line 23, column 97, char 1402: expected "…jMjE3ZjA4NjIi.aw⟨3⟩", got "…jMjE3ZjA4NjIi.aw⟨4⟩BEg.fz5KFM_x7Zmw…"

body:

```diff
  ⋮
      <link href="/static/css/hookwise-console.css?v=5eb33b94e179" rel="stylesheet">
      <meta name="hookwise-logo-url" content="/static/img/logo.png?v=6bac096cb166">
      <meta name="hookwise-ticket-url-template" content="http://127.0.0.1:38923/v4_6_release/services/system_io/Service/fv_sr100_request.rails?service_recid={ticket_id}">
-     <meta name="csrf-token" content="IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw3[..]">
+     <meta name="csrf-token" content="IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw4BEg.fz5KFM_x7ZmwX70CO3xUMew0P5g">
      <meta name="hw-account" content="[..]">
      
      <meta name="hw-perms" content="audit:read dashboard:read endpoint:archive endpoint:read endpoint:test endpoint:write history:delete history:read history:retry secret:reveal secret:rotate settings:read settings:write tenantmap:read tenantmap:write user:manage user:read">
  ⋮
  </head>
  
  <body class="" hx-boost="true"
-     hx-headers='{"X-CSRFToken": "IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw3[..]"}'>
+     hx-headers='{"X-CSRFToken": "IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw4BEg.fz5KFM_x7ZmwX70CO3xUMew0P5g"}'>
      
      
  <svg xmlns="http://www.w3.org/2000/svg" class="hw-sprite" aria-hidden="true" focusable="false">
  ⋮
                  </a>
                  
                  <form action="/logout" method="POST" hx-boost="false" style="display: contents">
-                     <input type="hidden" name="csrf_token" value="IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw3[..]">
+                     <input type="hidden" name="csrf_token" value="IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw4BEg.fz5KFM_x7ZmwX70CO3xUMew0P5g">
                      <button type="submit" class="nav-link nav-logout">
                          
  <svg class="nav-icon" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true" focusable="false">
  ⋮
```

### 801-dry-run-down

Arguments: `POST /endpoint/dry-run/cfg-alpha-0000000000000000000000000000000000000000000000000001`

at header set-cookie, line 1, column 453, char 452: expected "…wZ_U-vwCrDrzL.aw⟨3⟩", got "…wZ_U-vwCrDrzL.aw⟨4⟩BEw.7dsyosa4S9E0…"

header set-cookie:

```diff
- session=.eJyVkU9PwzAMxb9LzytKaZv-uXGAgrggDTZNCFVu4tBqXVMSt9NAfHeyQsXETtzyfvKzn50PDwaqS6sHI9DLvVYLaL3FRN_PsbBGlaS32DmYZplkIgMRCs5QVVGYhVIlikPEKwVchUJmgeTO16PZWS9_dn1lQ7lBkI5KsHWlwcgZYCd73XSUgxF1M-Ip-ltCaOlU701DR0PdWNLmMNf_SjIHpy0K93RyxGmjWWuCyW6RqOle7ewn7KCjHfTn4Hviy892JfZa1F5-GcxgaKS7EuMxBCqWPk_D2I8YQz9jUvmViqswqlQgo9i1Nbo9HnqwaKYU1ja6K6cOxV3R7rfrR0wLfour0VxtlsUG7pfVKnl6eGPjDV37fB3HiT2xWgJDKEsgLw-SjLPE_Vd2kQQsjXmymCaV_0l4NHSwO6bUbkFwZ_U-vwCrDrzL.aw3[..]; HttpOnly; Path=/; SameSite=Lax
+ session=.eJyVkU9PwzAMxb9LzytKaZv-uXGAgrggDTZNCFVu4tBqXVMSt9NAfHeyQsXETtzyfvKzn50PDwaqS6sHI9DLvVYLaL3FRN_PsbBGlaS32DmYZplkIgMRCs5QVVGYhVIlikPEKwVchUJmgeTO16PZWS9_dn1lQ7lBkI5KsHWlwcgZYCd73XSUgxF1M-Ip-ltCaOlU701DR0PdWNLmMNf_SjIHpy0K93RyxGmjWWuCyW6RqOle7ewn7KCjHfTn4Hviy892JfZa1F5-GcxgaKS7EuMxBCqWPk_D2I8YQz9jUvmViqswqlQgo9i1Nbo9HnqwaKYU1ja6K6cOxV3R7rfrR0wLfour0VxtlsUG7pfVKnl6eGPjDV37fB3HiT2xWgJDKEsgLw-SjLPE_Vd2kQQsjXmymCaV_0l4NHSwO6bUbkFwZ_U-vwCrDrzL.aw4BEw.7dsyosa4S9E0PIkFA5dlCzdxno0; HttpOnly; Path=/; SameSite=Lax
```

### 802-dry-run-rule

Arguments: `POST /endpoint/dry-run/cfg-bravo-0000000000000000000000000000000000000000000000000002`

at header set-cookie, line 1, column 467, char 466: expected "…J-6_PgEvufOhA.aw⟨3⟩", got "…J-6_PgEvufOhA.aw⟨4⟩BEw.Bynf5rUZC_NT…"

header set-cookie:

```diff
- session=.eJyVkUFOwzAQRe-SNUGxm8RJDoBEEaxAlCJkTeNJY5HYkT1tVRB3xw0NLbBiY_k__T-eGb9HsKFWertxNUZV1NkauuhipG9_ce1dI8m-ogmQJbxhwGDFeZEAy9OCKSVYljERzqTmTDRJkfOQG9D1PqqeQ12lqXIIKlAFvl1ZcGoCaNRgtaEKXN3qLZ6j3xZCT-d65zQdAq32ZN2-UtjhD3AscJLk9kF7rMM1yC2OI07aEoxxj0TarP2U_9bTg4QGDPUwTI4TmCwbj67qwcD6W43el-NmJA62bqOKswlstAobRlWXGQDEiqUQp6LJ41Uyg5hnTTpLGyHSMgkFne0OnwSq12bs0HttjRxLLK_md0vg8VDKGy_pqct4DoZli_UsXuT3hcEH9ng9L-a727OoJ3CESgJFFRNlnoiiLMvLjIs0Kb4mkP_p8BAw0J-6_PgEvufOhA.aw3[..]; HttpOnly; Path=/; SameSite=Lax
+ session=.eJyVkUFOwzAQRe-SNUGxm8RJDoBEEaxAlCJkTeNJY5HYkT1tVRB3xw0NLbBiY_k__T-eGb9HsKFWertxNUZV1NkauuhipG9_ce1dI8m-ogmQJbxhwGDFeZEAy9OCKSVYljERzqTmTDRJkfOQG9D1PqqeQ12lqXIIKlAFvl1ZcGoCaNRgtaEKXN3qLZ6j3xZCT-d65zQdAq32ZN2-UtjhD3AscJLk9kF7rMM1yC2OI07aEoxxj0TarP2U_9bTg4QGDPUwTI4TmCwbj67qwcD6W43el-NmJA62bqOKswlstAobRlWXGQDEiqUQp6LJ41Uyg5hnTTpLGyHSMgkFne0OnwSq12bs0HttjRxLLK_md0vg8VDKGy_pqct4DoZli_UsXuT3hcEH9ng9L-a727OoJ3CESgJFFRNlnoiiLMvLjIs0Kb4mkP_p8BAw0J-6_PgEvufOhA.aw4BEw.Bynf5rUZC_NT8mQ8flsBkpZlUSA; HttpOnly; Path=/; SameSite=Lax
```

### 803-dry-run-list-body

Arguments: `POST /endpoint/dry-run/cfg-alpha-0000000000000000000000000000000000000000000000000001`

at header set-cookie, line 1, column 467, char 466: expected "…J-6_PgEvufOhA.aw⟨3⟩", got "…J-6_PgEvufOhA.aw⟨4⟩BEw.Bynf5rUZC_NT…"

header set-cookie:

```diff
- session=.eJyVkUFOwzAQRe-SNUGxm8RJDoBEEaxAlCJkTeNJY5HYkT1tVRB3xw0NLbBiY_k__T-eGb9HsKFWertxNUZV1NkauuhipG9_ce1dI8m-ogmQJbxhwGDFeZEAy9OCKSVYljERzqTmTDRJkfOQG9D1PqqeQ12lqXIIKlAFvl1ZcGoCaNRgtaEKXN3qLZ6j3xZCT-d65zQdAq32ZN2-UtjhD3AscJLk9kF7rMM1yC2OI07aEoxxj0TarP2U_9bTg4QGDPUwTI4TmCwbj67qwcD6W43el-NmJA62bqOKswlstAobRlWXGQDEiqUQp6LJ41Uyg5hnTTpLGyHSMgkFne0OnwSq12bs0HttjRxLLK_md0vg8VDKGy_pqct4DoZli_UsXuT3hcEH9ng9L-a727OoJ3CESgJFFRNlnoiiLMvLjIs0Kb4mkP_p8BAw0J-6_PgEvufOhA.aw3[..]; HttpOnly; Path=/; SameSite=Lax
+ session=.eJyVkUFOwzAQRe-SNUGxm8RJDoBEEaxAlCJkTeNJY5HYkT1tVRB3xw0NLbBiY_k__T-eGb9HsKFWertxNUZV1NkauuhipG9_ce1dI8m-ogmQJbxhwGDFeZEAy9OCKSVYljERzqTmTDRJkfOQG9D1PqqeQ12lqXIIKlAFvl1ZcGoCaNRgtaEKXN3qLZ6j3xZCT-d65zQdAq32ZN2-UtjhD3AscJLk9kF7rMM1yC2OI07aEoxxj0TarP2U_9bTg4QGDPUwTI4TmCwbj67qwcD6W43el-NmJA62bqOKswlstAobRlWXGQDEiqUQp6LJ41Uyg5hnTTpLGyHSMgkFne0OnwSq12bs0HttjRxLLK_md0vg8VDKGy_pqct4DoZli_UsXuT3hcEH9ng9L-a727OoJ3CESgJFFRNlnoiiLMvLjIs0Kb4mkP_p8BAw0J-6_PgEvufOhA.aw4BEw.Bynf5rUZC_NT8mQ8flsBkpZlUSA; HttpOnly; Path=/; SameSite=Lax
```

### 804-dry-run-unknown

Arguments: `POST /endpoint/dry-run/nope`

at header set-cookie, line 1, column 467, char 466: expected "…J-6_PgEvufOhA.aw⟨3⟩", got "…J-6_PgEvufOhA.aw⟨4⟩BFA.NbiuIIX2dBKf…"

header set-cookie:

```diff
- session=.eJyVkUFOwzAQRe-SNUGxm8RJDoBEEaxAlCJkTeNJY5HYkT1tVRB3xw0NLbBiY_k__T-eGb9HsKFWertxNUZV1NkauuhipG9_ce1dI8m-ogmQJbxhwGDFeZEAy9OCKSVYljERzqTmTDRJkfOQG9D1PqqeQ12lqXIIKlAFvl1ZcGoCaNRgtaEKXN3qLZ6j3xZCT-d65zQdAq32ZN2-UtjhD3AscJLk9kF7rMM1yC2OI07aEoxxj0TarP2U_9bTg4QGDPUwTI4TmCwbj67qwcD6W43el-NmJA62bqOKswlstAobRlWXGQDEiqUQp6LJ41Uyg5hnTTpLGyHSMgkFne0OnwSq12bs0HttjRxLLK_md0vg8VDKGy_pqct4DoZli_UsXuT3hcEH9ng9L-a727OoJ3CESgJFFRNlnoiiLMvLjIs0Kb4mkP_p8BAw0J-6_PgEvufOhA.aw3[..]; HttpOnly; Path=/; SameSite=Lax
+ session=.eJyVkUFOwzAQRe-SNUGxm8RJDoBEEaxAlCJkTeNJY5HYkT1tVRB3xw0NLbBiY_k__T-eGb9HsKFWertxNUZV1NkauuhipG9_ce1dI8m-ogmQJbxhwGDFeZEAy9OCKSVYljERzqTmTDRJkfOQG9D1PqqeQ12lqXIIKlAFvl1ZcGoCaNRgtaEKXN3qLZ6j3xZCT-d65zQdAq32ZN2-UtjhD3AscJLk9kF7rMM1yC2OI07aEoxxj0TarP2U_9bTg4QGDPUwTI4TmCwbj67qwcD6W43el-NmJA62bqOKswlstAobRlWXGQDEiqUQp6LJ41Uyg5hnTTpLGyHSMgkFne0OnwSq12bs0HttjRxLLK_md0vg8VDKGy_pqct4DoZli_UsXuT3hcEH9ng9L-a727OoJ3CESgJFFRNlnoiiLMvLjIs0Kb4mkP_p8BAw0J-6_PgEvufOhA.aw4BFA.NbiuIIX2dBKfWrasgqWS-r4JZdY; HttpOnly; Path=/; SameSite=Lax
```

at body, line 23, column 97, char 1402: expected "…jMjE3ZjA4NjIi.aw⟨3⟩", got "…jMjE3ZjA4NjIi.aw⟨4⟩BFA.glaDL86SeX2G…"

body:

```diff
  ⋮
      <link href="/static/css/hookwise-console.css?v=5eb33b94e179" rel="stylesheet">
      <meta name="hookwise-logo-url" content="/static/img/logo.png?v=6bac096cb166">
      <meta name="hookwise-ticket-url-template" content="http://127.0.0.1:38923/v4_6_release/services/system_io/Service/fv_sr100_request.rails?service_recid={ticket_id}">
-     <meta name="csrf-token" content="IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw3[..]">
+     <meta name="csrf-token" content="IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw4BFA.glaDL86SeX2G15339YzPBcZDaQ8">
      <meta name="hw-account" content="[..]">
      
      <meta name="hw-perms" content="audit:read dashboard:read endpoint:archive endpoint:read endpoint:test endpoint:write history:delete history:read history:retry secret:reveal secret:rotate settings:read settings:write tenantmap:read tenantmap:write user:manage user:read">
  ⋮
  </head>
  
  <body class="" hx-boost="true"
-     hx-headers='{"X-CSRFToken": "IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw3[..]"}'>
+     hx-headers='{"X-CSRFToken": "IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw4BFA.glaDL86SeX2G15339YzPBcZDaQ8"}'>
      
      
  <svg xmlns="http://www.w3.org/2000/svg" class="hw-sprite" aria-hidden="true" focusable="false">
  ⋮
                  </a>
                  
                  <form action="/logout" method="POST" hx-boost="false" style="display: contents">
-                     <input type="hidden" name="csrf_token" value="IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw3[..]">
+                     <input type="hidden" name="csrf_token" value="IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw4BFA.glaDL86SeX2G15339YzPBcZDaQ8">
                      <button type="submit" class="nav-link nav-logout">
                          
  <svg class="nav-icon" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true" focusable="false">
  ⋮
```

### 805-dry-run-viewer

Arguments: `POST /endpoint/dry-run/cfg-alpha-0000000000000000000000000000000000000000000000000001`

at header set-cookie, line 1, column 389, char 388: expected "…uf_X8_ALNfozv.aw⟨3⟩", got "…uf_X8_ALNfozv.aw⟨4⟩BFA.hNXO-AyFqgDG…"

header set-cookie:

```diff
- session=.eJyVj0FPxCAUhP8L560pXUqhNzXezKqbqAdjCIXHltgFFqira_zvdlebmHjyON_LzJv5QHLMvUh-jApQiwav5IAWJ3r4i1WKRmT_Am6CROFa07o2YDpCSKcZLQ03VU2ZqTsCuCLAmcaTL0DcJtQ-IS1T33kZdRtB6ukCTgdvXZ51b1P28X2WCXK2bpNmncFJl7cyfIPnn2gBwasetRWewWj1VJFVtVRsWRXSUFqQsiFFp7EuNGVlSSrSYUOn1OiH48pXC3uIp68pWe_EKWP9cI93b2EtiovNzeNypYfrcXclzy85dTasVnvl727xgZiw_2VNWcYMWsiMWtxwWjaMc37GmoYQShZoTBDFfzoeDU5uf_X8_ALNfozv.aw3[..]; HttpOnly; Path=/; SameSite=Lax
+ session=.eJyVj0FPxCAUhP8L560pXUqhNzXezKqbqAdjCIXHltgFFqira_zvdlebmHjyON_LzJv5QHLMvUh-jApQiwav5IAWJ3r4i1WKRmT_Am6CROFa07o2YDpCSKcZLQ03VU2ZqTsCuCLAmcaTL0DcJtQ-IS1T33kZdRtB6ukCTgdvXZ51b1P28X2WCXK2bpNmncFJl7cyfIPnn2gBwasetRWewWj1VJFVtVRsWRXSUFqQsiFFp7EuNGVlSSrSYUOn1OiH48pXC3uIp68pWe_EKWP9cI93b2EtiovNzeNypYfrcXclzy85dTasVnvl727xgZiw_2VNWcYMWsiMWtxwWjaMc37GmoYQShZoTBDFfzoeDU5uf_X8_ALNfozv.aw4BFA.hNXO-AyFqgDGB0S4NuEP8M1ytEM; HttpOnly; Path=/; SameSite=Lax
```

### 806-dry-run-generic

Arguments: `POST /endpoint/dry-run/cfg-alpha-0000000000000000000000000000000000000000000000000001`

at header set-cookie, line 1, column 467, char 466: expected "…J-6_PgEvufOhA.aw⟨3⟩", got "…J-6_PgEvufOhA.aw⟨4⟩BFQ.5vgZ7I7mSfYD…"

header set-cookie:

```diff
- session=.eJyVkUFOwzAQRe-SNUGxm8RJDoBEEaxAlCJkTeNJY5HYkT1tVRB3xw0NLbBiY_k__T-eGb9HsKFWertxNUZV1NkauuhipG9_ce1dI8m-ogmQJbxhwGDFeZEAy9OCKSVYljERzqTmTDRJkfOQG9D1PqqeQ12lqXIIKlAFvl1ZcGoCaNRgtaEKXN3qLZ6j3xZCT-d65zQdAq32ZN2-UtjhD3AscJLk9kF7rMM1yC2OI07aEoxxj0TarP2U_9bTg4QGDPUwTI4TmCwbj67qwcD6W43el-NmJA62bqOKswlstAobRlWXGQDEiqUQp6LJ41Uyg5hnTTpLGyHSMgkFne0OnwSq12bs0HttjRxLLK_md0vg8VDKGy_pqct4DoZli_UsXuT3hcEH9ng9L-a727OoJ3CESgJFFRNlnoiiLMvLjIs0Kb4mkP_p8BAw0J-6_PgEvufOhA.aw3[..]; HttpOnly; Path=/; SameSite=Lax
+ session=.eJyVkUFOwzAQRe-SNUGxm8RJDoBEEaxAlCJkTeNJY5HYkT1tVRB3xw0NLbBiY_k__T-eGb9HsKFWertxNUZV1NkauuhipG9_ce1dI8m-ogmQJbxhwGDFeZEAy9OCKSVYljERzqTmTDRJkfOQG9D1PqqeQ12lqXIIKlAFvl1ZcGoCaNRgtaEKXN3qLZ6j3xZCT-d65zQdAq32ZN2-UtjhD3AscJLk9kF7rMM1yC2OI07aEoxxj0TarP2U_9bTg4QGDPUwTI4TmCwbj67qwcD6W43el-NmJA62bqOKswlstAobRlWXGQDEiqUQp6LJ41Uyg5hnTTpLGyHSMgkFne0OnwSq12bs0HttjRxLLK_md0vg8VDKGy_pqct4DoZli_UsXuT3hcEH9ng9L-a727OoJ3CESgJFFRNlnoiiLMvLjIs0Kb4mkP_p8BAw0J-6_PgEvufOhA.aw4BFQ.5vgZ7I7mSfYDNO40LKLu_ofU6Vg; HttpOnly; Path=/; SameSite=Lax
```

### 810-debug-ok

Arguments: `POST /api/debug/process`

at header set-cookie, line 1, column 453, char 452: expected "…wZ_U-vwCrDrzL.aw⟨3⟩", got "…wZ_U-vwCrDrzL.aw⟨4⟩BFQ.yfkAt5ytVJHF…"

header set-cookie:

```diff
- session=.eJyVkU9PwzAMxb9LzytKaZv-uXGAgrggDTZNCFVu4tBqXVMSt9NAfHeyQsXETtzyfvKzn50PDwaqS6sHI9DLvVYLaL3FRN_PsbBGlaS32DmYZplkIgMRCs5QVVGYhVIlikPEKwVchUJmgeTO16PZWS9_dn1lQ7lBkI5KsHWlwcgZYCd73XSUgxF1M-Ip-ltCaOlU701DR0PdWNLmMNf_SjIHpy0K93RyxGmjWWuCyW6RqOle7ewn7KCjHfTn4Hviy892JfZa1F5-GcxgaKS7EuMxBCqWPk_D2I8YQz9jUvmViqswqlQgo9i1Nbo9HnqwaKYU1ja6K6cOxV3R7rfrR0wLfour0VxtlsUG7pfVKnl6eGPjDV37fB3HiT2xWgJDKEsgLw-SjLPE_Vd2kQQsjXmymCaV_0l4NHSwO6bUbkFwZ_U-vwCrDrzL.aw3[..]; HttpOnly; Path=/; SameSite=Lax
+ session=.eJyVkU9PwzAMxb9LzytKaZv-uXGAgrggDTZNCFVu4tBqXVMSt9NAfHeyQsXETtzyfvKzn50PDwaqS6sHI9DLvVYLaL3FRN_PsbBGlaS32DmYZplkIgMRCs5QVVGYhVIlikPEKwVchUJmgeTO16PZWS9_dn1lQ7lBkI5KsHWlwcgZYCd73XSUgxF1M-Ip-ltCaOlU701DR0PdWNLmMNf_SjIHpy0K93RyxGmjWWuCyW6RqOle7ewn7KCjHfTn4Hviy892JfZa1F5-GcxgaKS7EuMxBCqWPk_D2I8YQz9jUvmViqswqlQgo9i1Nbo9HnqwaKYU1ja6K6cOxV3R7rfrR0wLfour0VxtlsUG7pfVKnl6eGPjDV37fB3HiT2xWgJDKEsgLw-SjLPE_Vd2kQQsjXmymCaV_0l4NHSwO6bUbkFwZ_U-vwCrDrzL.aw4BFQ.yfkAt5ytVJHFjvOn8UIWc5-ryoI; HttpOnly; Path=/; SameSite=Lax
```

### 811-debug-no-payload

Arguments: `POST /api/debug/process`

at header set-cookie, line 1, column 453, char 452: expected "…wZ_U-vwCrDrzL.aw⟨3⟩", got "…wZ_U-vwCrDrzL.aw⟨4⟩BFQ.yfkAt5ytVJHF…"

header set-cookie:

```diff
- session=.eJyVkU9PwzAMxb9LzytKaZv-uXGAgrggDTZNCFVu4tBqXVMSt9NAfHeyQsXETtzyfvKzn50PDwaqS6sHI9DLvVYLaL3FRN_PsbBGlaS32DmYZplkIgMRCs5QVVGYhVIlikPEKwVchUJmgeTO16PZWS9_dn1lQ7lBkI5KsHWlwcgZYCd73XSUgxF1M-Ip-ltCaOlU701DR0PdWNLmMNf_SjIHpy0K93RyxGmjWWuCyW6RqOle7ewn7KCjHfTn4Hviy892JfZa1F5-GcxgaKS7EuMxBCqWPk_D2I8YQz9jUvmViqswqlQgo9i1Nbo9HnqwaKYU1ja6K6cOxV3R7rfrR0wLfour0VxtlsUG7pfVKnl6eGPjDV37fB3HiT2xWgJDKEsgLw-SjLPE_Vd2kQQsjXmymCaV_0l4NHSwO6bUbkFwZ_U-vwCrDrzL.aw3[..]; HttpOnly; Path=/; SameSite=Lax
+ session=.eJyVkU9PwzAMxb9LzytKaZv-uXGAgrggDTZNCFVu4tBqXVMSt9NAfHeyQsXETtzyfvKzn50PDwaqS6sHI9DLvVYLaL3FRN_PsbBGlaS32DmYZplkIgMRCs5QVVGYhVIlikPEKwVchUJmgeTO16PZWS9_dn1lQ7lBkI5KsHWlwcgZYCd73XSUgxF1M-Ip-ltCaOlU701DR0PdWNLmMNf_SjIHpy0K93RyxGmjWWuCyW6RqOle7ewn7KCjHfTn4Hviy892JfZa1F5-GcxgaKS7EuMxBCqWPk_D2I8YQz9jUvmViqswqlQgo9i1Nbo9HnqwaKYU1ja6K6cOxV3R7rfrR0wLfour0VxtlsUG7pfVKnl6eGPjDV37fB3HiT2xWgJDKEsgLw-SjLPE_Vd2kQQsjXmymCaV_0l4NHSwO6bUbkFwZ_U-vwCrDrzL.aw4BFQ.yfkAt5ytVJHFjvOn8UIWc5-ryoI; HttpOnly; Path=/; SameSite=Lax
```

### 812-debug-bad-json

Arguments: `POST /api/debug/process`

at header set-cookie, line 1, column 453, char 452: expected "…wZ_U-vwCrDrzL.aw⟨3⟩", got "…wZ_U-vwCrDrzL.aw⟨4⟩BFg.rrfC3aFsMnF1…"

header set-cookie:

```diff
- session=.eJyVkU9PwzAMxb9LzytKaZv-uXGAgrggDTZNCFVu4tBqXVMSt9NAfHeyQsXETtzyfvKzn50PDwaqS6sHI9DLvVYLaL3FRN_PsbBGlaS32DmYZplkIgMRCs5QVVGYhVIlikPEKwVchUJmgeTO16PZWS9_dn1lQ7lBkI5KsHWlwcgZYCd73XSUgxF1M-Ip-ltCaOlU701DR0PdWNLmMNf_SjIHpy0K93RyxGmjWWuCyW6RqOle7ewn7KCjHfTn4Hviy892JfZa1F5-GcxgaKS7EuMxBCqWPk_D2I8YQz9jUvmViqswqlQgo9i1Nbo9HnqwaKYU1ja6K6cOxV3R7rfrR0wLfour0VxtlsUG7pfVKnl6eGPjDV37fB3HiT2xWgJDKEsgLw-SjLPE_Vd2kQQsjXmymCaV_0l4NHSwO6bUbkFwZ_U-vwCrDrzL.aw3[..]; HttpOnly; Path=/; SameSite=Lax
+ session=.eJyVkU9PwzAMxb9LzytKaZv-uXGAgrggDTZNCFVu4tBqXVMSt9NAfHeyQsXETtzyfvKzn50PDwaqS6sHI9DLvVYLaL3FRN_PsbBGlaS32DmYZplkIgMRCs5QVVGYhVIlikPEKwVchUJmgeTO16PZWS9_dn1lQ7lBkI5KsHWlwcgZYCd73XSUgxF1M-Ip-ltCaOlU701DR0PdWNLmMNf_SjIHpy0K93RyxGmjWWuCyW6RqOle7ewn7KCjHfTn4Hviy892JfZa1F5-GcxgaKS7EuMxBCqWPk_D2I8YQz9jUvmViqswqlQgo9i1Nbo9HnqwaKYU1ja6K6cOxV3R7rfrR0wLfour0VxtlsUG7pfVKnl6eGPjDV37fB3HiT2xWgJDKEsgLw-SjLPE_Vd2kQQsjXmymCaV_0l4NHSwO6bUbkFwZ_U-vwCrDrzL.aw4BFg.rrfC3aFsMnF1Simu4VQv7EMjaLc; HttpOnly; Path=/; SameSite=Lax
```

### 813-debug-wrong-type

Arguments: `POST /api/debug/process`

at header set-cookie, line 1, column 453, char 452: expected "…wZ_U-vwCrDrzL.aw⟨3⟩", got "…wZ_U-vwCrDrzL.aw⟨4⟩BFg.rrfC3aFsMnF1…"

header set-cookie:

```diff
- session=.eJyVkU9PwzAMxb9LzytKaZv-uXGAgrggDTZNCFVu4tBqXVMSt9NAfHeyQsXETtzyfvKzn50PDwaqS6sHI9DLvVYLaL3FRN_PsbBGlaS32DmYZplkIgMRCs5QVVGYhVIlikPEKwVchUJmgeTO16PZWS9_dn1lQ7lBkI5KsHWlwcgZYCd73XSUgxF1M-Ip-ltCaOlU701DR0PdWNLmMNf_SjIHpy0K93RyxGmjWWuCyW6RqOle7ewn7KCjHfTn4Hviy892JfZa1F5-GcxgaKS7EuMxBCqWPk_D2I8YQz9jUvmViqswqlQgo9i1Nbo9HnqwaKYU1ja6K6cOxV3R7rfrR0wLfour0VxtlsUG7pfVKnl6eGPjDV37fB3HiT2xWgJDKEsgLw-SjLPE_Vd2kQQsjXmymCaV_0l4NHSwO6bUbkFwZ_U-vwCrDrzL.aw3[..]; HttpOnly; Path=/; SameSite=Lax
+ session=.eJyVkU9PwzAMxb9LzytKaZv-uXGAgrggDTZNCFVu4tBqXVMSt9NAfHeyQsXETtzyfvKzn50PDwaqS6sHI9DLvVYLaL3FRN_PsbBGlaS32DmYZplkIgMRCs5QVVGYhVIlikPEKwVchUJmgeTO16PZWS9_dn1lQ7lBkI5KsHWlwcgZYCd73XSUgxF1M-Ip-ltCaOlU701DR0PdWNLmMNf_SjIHpy0K93RyxGmjWWuCyW6RqOle7ewn7KCjHfTn4Hviy892JfZa1F5-GcxgaKS7EuMxBCqWPk_D2I8YQz9jUvmViqswqlQgo9i1Nbo9HnqwaKYU1ja6K6cOxV3R7rfrR0wLfour0VxtlsUG7pfVKnl6eGPjDV37fB3HiT2xWgJDKEsgLw-SjLPE_Vd2kQQsjXmymCaV_0l4NHSwO6bUbkFwZ_U-vwCrDrzL.aw4BFg.rrfC3aFsMnF1Simu4VQv7EMjaLc; HttpOnly; Path=/; SameSite=Lax
```

### 814-debug-list-body

Arguments: `POST /api/debug/process`

at header set-cookie, line 1, column 453, char 452: expected "…wZ_U-vwCrDrzL.aw⟨3⟩", got "…wZ_U-vwCrDrzL.aw⟨4⟩BFg.rrfC3aFsMnF1…"

header set-cookie:

```diff
- session=.eJyVkU9PwzAMxb9LzytKaZv-uXGAgrggDTZNCFVu4tBqXVMSt9NAfHeyQsXETtzyfvKzn50PDwaqS6sHI9DLvVYLaL3FRN_PsbBGlaS32DmYZplkIgMRCs5QVVGYhVIlikPEKwVchUJmgeTO16PZWS9_dn1lQ7lBkI5KsHWlwcgZYCd73XSUgxF1M-Ip-ltCaOlU701DR0PdWNLmMNf_SjIHpy0K93RyxGmjWWuCyW6RqOle7ewn7KCjHfTn4Hviy892JfZa1F5-GcxgaKS7EuMxBCqWPk_D2I8YQz9jUvmViqswqlQgo9i1Nbo9HnqwaKYU1ja6K6cOxV3R7rfrR0wLfour0VxtlsUG7pfVKnl6eGPjDV37fB3HiT2xWgJDKEsgLw-SjLPE_Vd2kQQsjXmymCaV_0l4NHSwO6bUbkFwZ_U-vwCrDrzL.aw3[..]; HttpOnly; Path=/; SameSite=Lax
+ session=.eJyVkU9PwzAMxb9LzytKaZv-uXGAgrggDTZNCFVu4tBqXVMSt9NAfHeyQsXETtzyfvKzn50PDwaqS6sHI9DLvVYLaL3FRN_PsbBGlaS32DmYZplkIgMRCs5QVVGYhVIlikPEKwVchUJmgeTO16PZWS9_dn1lQ7lBkI5KsHWlwcgZYCd73XSUgxF1M-Ip-ltCaOlU701DR0PdWNLmMNf_SjIHpy0K93RyxGmjWWuCyW6RqOle7ewn7KCjHfTn4Hviy892JfZa1F5-GcxgaKS7EuMxBCqWPk_D2I8YQz9jUvmViqswqlQgo9i1Nbo9HnqwaKYU1ja6K6cOxV3R7rfrR0wLfour0VxtlsUG7pfVKnl6eGPjDV37fB3HiT2xWgJDKEsgLw-SjLPE_Vd2kQQsjXmymCaV_0l4NHSwO6bUbkFwZ_U-vwCrDrzL.aw4BFg.rrfC3aFsMnF1Simu4VQv7EMjaLc; HttpOnly; Path=/; SameSite=Lax
```

at body, line 23, column 97, char 1402: expected "…2ZjNjZDkxZDYi.aw⟨3⟩", got "…2ZjNjZDkxZDYi.aw⟨4⟩BFg.V7x6Bhrd48BL…"

body:

```diff
  ⋮
      <link href="/static/css/hookwise-console.css?v=5eb33b94e179" rel="stylesheet">
      <meta name="hookwise-logo-url" content="/static/img/logo.png?v=6bac096cb166">
      <meta name="hookwise-ticket-url-template" content="http://127.0.0.1:38923/v4_6_release/services/system_io/Service/fv_sr100_request.rails?service_recid={ticket_id}">
-     <meta name="csrf-token" content="Ijg5OWQwYzlhYzNjNjBlZmI0MzkzZGY3ZjZhNDZiZmE2ZjNjZDkxZDYi.aw3[..]">
+     <meta name="csrf-token" content="Ijg5OWQwYzlhYzNjNjBlZmI0MzkzZGY3ZjZhNDZiZmE2ZjNjZDkxZDYi.aw4BFg.V7x6Bhrd48BLW8dm4gfnrDul4SI">
      <meta name="hw-account" content="[..]">
      
      <meta name="hw-perms" content="audit:read dashboard:read endpoint:archive endpoint:read endpoint:test endpoint:write history:read history:retry secret:reveal secret:rotate settings:read tenantmap:read tenantmap:write">
  ⋮
  </head>
  
  <body class="" hx-boost="true"
-     hx-headers='{"X-CSRFToken": "Ijg5OWQwYzlhYzNjNjBlZmI0MzkzZGY3ZjZhNDZiZmE2ZjNjZDkxZDYi.aw3[..]"}'>
+     hx-headers='{"X-CSRFToken": "Ijg5OWQwYzlhYzNjNjBlZmI0MzkzZGY3ZjZhNDZiZmE2ZjNjZDkxZDYi.aw4BFg.V7x6Bhrd48BLW8dm4gfnrDul4SI"}'>
      
      
  <svg xmlns="http://www.w3.org/2000/svg" class="hw-sprite" aria-hidden="true" focusable="false">
  ⋮
                  </a>
                  
                  <form action="/logout" method="POST" hx-boost="false" style="display: contents">
-                     <input type="hidden" name="csrf_token" value="Ijg5OWQwYzlhYzNjNjBlZmI0MzkzZGY3ZjZhNDZiZmE2ZjNjZDkxZDYi.aw3[..]">
+                     <input type="hidden" name="csrf_token" value="Ijg5OWQwYzlhYzNjNjBlZmI0MzkzZGY3ZjZhNDZiZmE2ZjNjZDkxZDYi.aw4BFg.V7x6Bhrd48BLW8dm4gfnrDul4SI">
                      <button type="submit" class="nav-link nav-logout">
                          
  <svg class="nav-icon" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true" focusable="false">
  ⋮
```

### 815-debug-bad-config

Arguments: `POST /api/debug/process`

at header set-cookie, line 1, column 467, char 466: expected "…J-6_PgEvufOhA.aw⟨3⟩", got "…J-6_PgEvufOhA.aw⟨4⟩BFw.P6y5ZI3rrC6V…"

header set-cookie:

```diff
- session=.eJyVkUFOwzAQRe-SNUGxm8RJDoBEEaxAlCJkTeNJY5HYkT1tVRB3xw0NLbBiY_k__T-eGb9HsKFWertxNUZV1NkauuhipG9_ce1dI8m-ogmQJbxhwGDFeZEAy9OCKSVYljERzqTmTDRJkfOQG9D1PqqeQ12lqXIIKlAFvl1ZcGoCaNRgtaEKXN3qLZ6j3xZCT-d65zQdAq32ZN2-UtjhD3AscJLk9kF7rMM1yC2OI07aEoxxj0TarP2U_9bTg4QGDPUwTI4TmCwbj67qwcD6W43el-NmJA62bqOKswlstAobRlWXGQDEiqUQp6LJ41Uyg5hnTTpLGyHSMgkFne0OnwSq12bs0HttjRxLLK_md0vg8VDKGy_pqct4DoZli_UsXuT3hcEH9ng9L-a727OoJ3CESgJFFRNlnoiiLMvLjIs0Kb4mkP_p8BAw0J-6_PgEvufOhA.aw3[..]; HttpOnly; Path=/; SameSite=Lax
+ session=.eJyVkUFOwzAQRe-SNUGxm8RJDoBEEaxAlCJkTeNJY5HYkT1tVRB3xw0NLbBiY_k__T-eGb9HsKFWertxNUZV1NkauuhipG9_ce1dI8m-ogmQJbxhwGDFeZEAy9OCKSVYljERzqTmTDRJkfOQG9D1PqqeQ12lqXIIKlAFvl1ZcGoCaNRgtaEKXN3qLZ6j3xZCT-d65zQdAq32ZN2-UtjhD3AscJLk9kF7rMM1yC2OI07aEoxxj0TarP2U_9bTg4QGDPUwTI4TmCwbj67qwcD6W43el-NmJA62bqOKswlstAobRlWXGQDEiqUQp6LJ41Uyg5hnTTpLGyHSMgkFne0OnwSq12bs0HttjRxLLK_md0vg8VDKGy_pqct4DoZli_UsXuT3hcEH9ng9L-a727OoJ3CESgJFFRNlnoiiLMvLjIs0Kb4mkP_p8BAw0J-6_PgEvufOhA.aw4BFw.P6y5ZI3rrC6VqKY8cH8PnKjgRyU; HttpOnly; Path=/; SameSite=Lax
```

### 820-dry-run-llm

Arguments: `POST /endpoint/dry-run-llm/cfg-alpha-0000000000000000000000000000000000000000000000000001`

at header set-cookie, line 1, column 453, char 452: expected "…wZ_U-vwCrDrzL.aw⟨3⟩", got "…wZ_U-vwCrDrzL.aw⟨4⟩BGA.TsqU1fE7wY3e…"

header set-cookie:

```diff
- session=.eJyVkU9PwzAMxb9LzytKaZv-uXGAgrggDTZNCFVu4tBqXVMSt9NAfHeyQsXETtzyfvKzn50PDwaqS6sHI9DLvVYLaL3FRN_PsbBGlaS32DmYZplkIgMRCs5QVVGYhVIlikPEKwVchUJmgeTO16PZWS9_dn1lQ7lBkI5KsHWlwcgZYCd73XSUgxF1M-Ip-ltCaOlU701DR0PdWNLmMNf_SjIHpy0K93RyxGmjWWuCyW6RqOle7ewn7KCjHfTn4Hviy892JfZa1F5-GcxgaKS7EuMxBCqWPk_D2I8YQz9jUvmViqswqlQgo9i1Nbo9HnqwaKYU1ja6K6cOxV3R7rfrR0wLfour0VxtlsUG7pfVKnl6eGPjDV37fB3HiT2xWgJDKEsgLw-SjLPE_Vd2kQQsjXmymCaV_0l4NHSwO6bUbkFwZ_U-vwCrDrzL.aw3[..]; HttpOnly; Path=/; SameSite=Lax
+ session=.eJyVkU9PwzAMxb9LzytKaZv-uXGAgrggDTZNCFVu4tBqXVMSt9NAfHeyQsXETtzyfvKzn50PDwaqS6sHI9DLvVYLaL3FRN_PsbBGlaS32DmYZplkIgMRCs5QVVGYhVIlikPEKwVchUJmgeTO16PZWS9_dn1lQ7lBkI5KsHWlwcgZYCd73XSUgxF1M-Ip-ltCaOlU701DR0PdWNLmMNf_SjIHpy0K93RyxGmjWWuCyW6RqOle7ewn7KCjHfTn4Hviy892JfZa1F5-GcxgaKS7EuMxBCqWPk_D2I8YQz9jUvmViqswqlQgo9i1Nbo9HnqwaKYU1ja6K6cOxV3R7rfrR0wLfour0VxtlsUG7pfVKnl6eGPjDV37fB3HiT2xWgJDKEsgLw-SjLPE_Vd2kQQsjXmymCaV_0l4NHSwO6bUbkFwZ_U-vwCrDrzL.aw4BGA.TsqU1fE7wY3e-KDW-tXr-T7n414; HttpOnly; Path=/; SameSite=Lax
```

### 821-dry-run-llm-unknown

Arguments: `POST /endpoint/dry-run-llm/nope`

at header set-cookie, line 1, column 453, char 452: expected "…wZ_U-vwCrDrzL.aw⟨3⟩", got "…wZ_U-vwCrDrzL.aw⟨4⟩BGA.TsqU1fE7wY3e…"

header set-cookie:

```diff
- session=.eJyVkU9PwzAMxb9LzytKaZv-uXGAgrggDTZNCFVu4tBqXVMSt9NAfHeyQsXETtzyfvKzn50PDwaqS6sHI9DLvVYLaL3FRN_PsbBGlaS32DmYZplkIgMRCs5QVVGYhVIlikPEKwVchUJmgeTO16PZWS9_dn1lQ7lBkI5KsHWlwcgZYCd73XSUgxF1M-Ip-ltCaOlU701DR0PdWNLmMNf_SjIHpy0K93RyxGmjWWuCyW6RqOle7ewn7KCjHfTn4Hviy892JfZa1F5-GcxgaKS7EuMxBCqWPk_D2I8YQz9jUvmViqswqlQgo9i1Nbo9HnqwaKYU1ja6K6cOxV3R7rfrR0wLfour0VxtlsUG7pfVKnl6eGPjDV37fB3HiT2xWgJDKEsgLw-SjLPE_Vd2kQQsjXmymCaV_0l4NHSwO6bUbkFwZ_U-vwCrDrzL.aw3[..]; HttpOnly; Path=/; SameSite=Lax
+ session=.eJyVkU9PwzAMxb9LzytKaZv-uXGAgrggDTZNCFVu4tBqXVMSt9NAfHeyQsXETtzyfvKzn50PDwaqS6sHI9DLvVYLaL3FRN_PsbBGlaS32DmYZplkIgMRCs5QVVGYhVIlikPEKwVchUJmgeTO16PZWS9_dn1lQ7lBkI5KsHWlwcgZYCd73XSUgxF1M-Ip-ltCaOlU701DR0PdWNLmMNf_SjIHpy0K93RyxGmjWWuCyW6RqOle7ewn7KCjHfTn4Hviy892JfZa1F5-GcxgaKS7EuMxBCqWPk_D2I8YQz9jUvmViqswqlQgo9i1Nbo9HnqwaKYU1ja6K6cOxV3R7rfrR0wLfour0VxtlsUG7pfVKnl6eGPjDV37fB3HiT2xWgJDKEsgLw-SjLPE_Vd2kQQsjXmymCaV_0l4NHSwO6bUbkFwZ_U-vwCrDrzL.aw4BGA.TsqU1fE7wY3e-KDW-tXr-T7n414; HttpOnly; Path=/; SameSite=Lax
```

### 822-dry-run-llm-status

Arguments: `GET /endpoint/dry-run-llm/status/0b7e1a52-3f7c-4a0e-9a59-1f0d2c3b4a5d`

at header set-cookie, line 1, column 453, char 452: expected "…wZ_U-vwCrDrzL.aw⟨3⟩", got "…wZ_U-vwCrDrzL.aw⟨4⟩BGQ.hng3mSxea7YF…"

header set-cookie:

```diff
- session=.eJyVkU9PwzAMxb9LzytKaZv-uXGAgrggDTZNCFVu4tBqXVMSt9NAfHeyQsXETtzyfvKzn50PDwaqS6sHI9DLvVYLaL3FRN_PsbBGlaS32DmYZplkIgMRCs5QVVGYhVIlikPEKwVchUJmgeTO16PZWS9_dn1lQ7lBkI5KsHWlwcgZYCd73XSUgxF1M-Ip-ltCaOlU701DR0PdWNLmMNf_SjIHpy0K93RyxGmjWWuCyW6RqOle7ewn7KCjHfTn4Hviy892JfZa1F5-GcxgaKS7EuMxBCqWPk_D2I8YQz9jUvmViqswqlQgo9i1Nbo9HnqwaKYU1ja6K6cOxV3R7rfrR0wLfour0VxtlsUG7pfVKnl6eGPjDV37fB3HiT2xWgJDKEsgLw-SjLPE_Vd2kQQsjXmymCaV_0l4NHSwO6bUbkFwZ_U-vwCrDrzL.aw3[..]; HttpOnly; Path=/; SameSite=Lax
+ session=.eJyVkU9PwzAMxb9LzytKaZv-uXGAgrggDTZNCFVu4tBqXVMSt9NAfHeyQsXETtzyfvKzn50PDwaqS6sHI9DLvVYLaL3FRN_PsbBGlaS32DmYZplkIgMRCs5QVVGYhVIlikPEKwVchUJmgeTO16PZWS9_dn1lQ7lBkI5KsHWlwcgZYCd73XSUgxF1M-Ip-ltCaOlU701DR0PdWNLmMNf_SjIHpy0K93RyxGmjWWuCyW6RqOle7ewn7KCjHfTn4Hviy892JfZa1F5-GcxgaKS7EuMxBCqWPk_D2I8YQz9jUvmViqswqlQgo9i1Nbo9HnqwaKYU1ja6K6cOxV3R7rfrR0wLfour0VxtlsUG7pfVKnl6eGPjDV37fB3HiT2xWgJDKEsgLw-SjLPE_Vd2kQQsjXmymCaV_0l4NHSwO6bUbkFwZ_U-vwCrDrzL.aw4BGQ.hng3mSxea7YFyxLdk8sfH60ITcc; HttpOnly; Path=/; SameSite=Lax
```

### 823-dry-run-llm-no-body

Arguments: `POST /endpoint/dry-run-llm/cfg-bravo-0000000000000000000000000000000000000000000000000002`

at header set-cookie, line 1, column 467, char 466: expected "…J-6_PgEvufOhA.aw⟨3⟩", got "…J-6_PgEvufOhA.aw⟨4⟩BGQ.5S7rr1noSirl…"

header set-cookie:

```diff
- session=.eJyVkUFOwzAQRe-SNUGxm8RJDoBEEaxAlCJkTeNJY5HYkT1tVRB3xw0NLbBiY_k__T-eGb9HsKFWertxNUZV1NkauuhipG9_ce1dI8m-ogmQJbxhwGDFeZEAy9OCKSVYljERzqTmTDRJkfOQG9D1PqqeQ12lqXIIKlAFvl1ZcGoCaNRgtaEKXN3qLZ6j3xZCT-d65zQdAq32ZN2-UtjhD3AscJLk9kF7rMM1yC2OI07aEoxxj0TarP2U_9bTg4QGDPUwTI4TmCwbj67qwcD6W43el-NmJA62bqOKswlstAobRlWXGQDEiqUQp6LJ41Uyg5hnTTpLGyHSMgkFne0OnwSq12bs0HttjRxLLK_md0vg8VDKGy_pqct4DoZli_UsXuT3hcEH9ng9L-a727OoJ3CESgJFFRNlnoiiLMvLjIs0Kb4mkP_p8BAw0J-6_PgEvufOhA.aw3[..]; HttpOnly; Path=/; SameSite=Lax
+ session=.eJyVkUFOwzAQRe-SNUGxm8RJDoBEEaxAlCJkTeNJY5HYkT1tVRB3xw0NLbBiY_k__T-eGb9HsKFWertxNUZV1NkauuhipG9_ce1dI8m-ogmQJbxhwGDFeZEAy9OCKSVYljERzqTmTDRJkfOQG9D1PqqeQ12lqXIIKlAFvl1ZcGoCaNRgtaEKXN3qLZ6j3xZCT-d65zQdAq32ZN2-UtjhD3AscJLk9kF7rMM1yC2OI07aEoxxj0TarP2U_9bTg4QGDPUwTI4TmCwbj67qwcD6W43el-NmJA62bqOKswlstAobRlWXGQDEiqUQp6LJ41Uyg5hnTTpLGyHSMgkFne0OnwSq12bs0HttjRxLLK_md0vg8VDKGy_pqct4DoZli_UsXuT3hcEH9ng9L-a727OoJ3CESgJFFRNlnoiiLMvLjIs0Kb4mkP_p8BAw0J-6_PgEvufOhA.aw4BGQ.5S7rr1noSirlJdSHhDHNCR_wo3Y; HttpOnly; Path=/; SameSite=Lax
```

### 830-test-endpoint

Arguments: `POST /endpoint/test/cfg-alpha-0000000000000000000000000000000000000000000000000001`

at header set-cookie, line 1, column 453, char 452: expected "…wZ_U-vwCrDrzL.aw⟨3⟩", got "…wZ_U-vwCrDrzL.aw⟨4⟩BGQ.hng3mSxea7YF…"

header set-cookie:

```diff
- session=.eJyVkU9PwzAMxb9LzytKaZv-uXGAgrggDTZNCFVu4tBqXVMSt9NAfHeyQsXETtzyfvKzn50PDwaqS6sHI9DLvVYLaL3FRN_PsbBGlaS32DmYZplkIgMRCs5QVVGYhVIlikPEKwVchUJmgeTO16PZWS9_dn1lQ7lBkI5KsHWlwcgZYCd73XSUgxF1M-Ip-ltCaOlU701DR0PdWNLmMNf_SjIHpy0K93RyxGmjWWuCyW6RqOle7ewn7KCjHfTn4Hviy892JfZa1F5-GcxgaKS7EuMxBCqWPk_D2I8YQz9jUvmViqswqlQgo9i1Nbo9HnqwaKYU1ja6K6cOxV3R7rfrR0wLfour0VxtlsUG7pfVKnl6eGPjDV37fB3HiT2xWgJDKEsgLw-SjLPE_Vd2kQQsjXmymCaV_0l4NHSwO6bUbkFwZ_U-vwCrDrzL.aw3[..]; HttpOnly; Path=/; SameSite=Lax
+ session=.eJyVkU9PwzAMxb9LzytKaZv-uXGAgrggDTZNCFVu4tBqXVMSt9NAfHeyQsXETtzyfvKzn50PDwaqS6sHI9DLvVYLaL3FRN_PsbBGlaS32DmYZplkIgMRCs5QVVGYhVIlikPEKwVchUJmgeTO16PZWS9_dn1lQ7lBkI5KsHWlwcgZYCd73XSUgxF1M-Ip-ltCaOlU701DR0PdWNLmMNf_SjIHpy0K93RyxGmjWWuCyW6RqOle7ewn7KCjHfTn4Hviy892JfZa1F5-GcxgaKS7EuMxBCqWPk_D2I8YQz9jUvmViqswqlQgo9i1Nbo9HnqwaKYU1ja6K6cOxV3R7rfrR0wLfour0VxtlsUG7pfVKnl6eGPjDV37fB3HiT2xWgJDKEsgLw-SjLPE_Vd2kQQsjXmymCaV_0l4NHSwO6bUbkFwZ_U-vwCrDrzL.aw4BGQ.hng3mSxea7YFyxLdk8sfH60ITcc; HttpOnly; Path=/; SameSite=Lax
```

### 831-test-endpoint-paused

Arguments: `POST /endpoint/test/cfg-bravo-0000000000000000000000000000000000000000000000000002`

at header set-cookie, line 1, column 467, char 466: expected "…J-6_PgEvufOhA.aw⟨3⟩", got "…J-6_PgEvufOhA.aw⟨4⟩BGg.UeyNcvrei5H5…"

header set-cookie:

```diff
- session=.eJyVkUFOwzAQRe-SNUGxm8RJDoBEEaxAlCJkTeNJY5HYkT1tVRB3xw0NLbBiY_k__T-eGb9HsKFWertxNUZV1NkauuhipG9_ce1dI8m-ogmQJbxhwGDFeZEAy9OCKSVYljERzqTmTDRJkfOQG9D1PqqeQ12lqXIIKlAFvl1ZcGoCaNRgtaEKXN3qLZ6j3xZCT-d65zQdAq32ZN2-UtjhD3AscJLk9kF7rMM1yC2OI07aEoxxj0TarP2U_9bTg4QGDPUwTI4TmCwbj67qwcD6W43el-NmJA62bqOKswlstAobRlWXGQDEiqUQp6LJ41Uyg5hnTTpLGyHSMgkFne0OnwSq12bs0HttjRxLLK_md0vg8VDKGy_pqct4DoZli_UsXuT3hcEH9ng9L-a727OoJ3CESgJFFRNlnoiiLMvLjIs0Kb4mkP_p8BAw0J-6_PgEvufOhA.aw3[..]; HttpOnly; Path=/; SameSite=Lax
+ session=.eJyVkUFOwzAQRe-SNUGxm8RJDoBEEaxAlCJkTeNJY5HYkT1tVRB3xw0NLbBiY_k__T-eGb9HsKFWertxNUZV1NkauuhipG9_ce1dI8m-ogmQJbxhwGDFeZEAy9OCKSVYljERzqTmTDRJkfOQG9D1PqqeQ12lqXIIKlAFvl1ZcGoCaNRgtaEKXN3qLZ6j3xZCT-d65zQdAq32ZN2-UtjhD3AscJLk9kF7rMM1yC2OI07aEoxxj0TarP2U_9bTg4QGDPUwTI4TmCwbj67qwcD6W43el-NmJA62bqOKswlstAobRlWXGQDEiqUQp6LJ41Uyg5hnTTpLGyHSMgkFne0OnwSq12bs0HttjRxLLK_md0vg8VDKGy_pqct4DoZli_UsXuT3hcEH9ng9L-a727OoJ3CESgJFFRNlnoiiLMvLjIs0Kb4mkP_p8BAw0J-6_PgEvufOhA.aw4BGg.UeyNcvrei5H5qFVt3521aHIbK58; HttpOnly; Path=/; SameSite=Lax
```

### 832-test-endpoint-unknown

Arguments: `POST /endpoint/test/nope`

at header set-cookie, line 1, column 467, char 466: expected "…J-6_PgEvufOhA.aw⟨3⟩", got "…J-6_PgEvufOhA.aw⟨4⟩BGg.UeyNcvrei5H5…"

header set-cookie:

```diff
- session=.eJyVkUFOwzAQRe-SNUGxm8RJDoBEEaxAlCJkTeNJY5HYkT1tVRB3xw0NLbBiY_k__T-eGb9HsKFWertxNUZV1NkauuhipG9_ce1dI8m-ogmQJbxhwGDFeZEAy9OCKSVYljERzqTmTDRJkfOQG9D1PqqeQ12lqXIIKlAFvl1ZcGoCaNRgtaEKXN3qLZ6j3xZCT-d65zQdAq32ZN2-UtjhD3AscJLk9kF7rMM1yC2OI07aEoxxj0TarP2U_9bTg4QGDPUwTI4TmCwbj67qwcD6W43el-NmJA62bqOKswlstAobRlWXGQDEiqUQp6LJ41Uyg5hnTTpLGyHSMgkFne0OnwSq12bs0HttjRxLLK_md0vg8VDKGy_pqct4DoZli_UsXuT3hcEH9ng9L-a727OoJ3CESgJFFRNlnoiiLMvLjIs0Kb4mkP_p8BAw0J-6_PgEvufOhA.aw3[..]; HttpOnly; Path=/; SameSite=Lax
+ session=.eJyVkUFOwzAQRe-SNUGxm8RJDoBEEaxAlCJkTeNJY5HYkT1tVRB3xw0NLbBiY_k__T-eGb9HsKFWertxNUZV1NkauuhipG9_ce1dI8m-ogmQJbxhwGDFeZEAy9OCKSVYljERzqTmTDRJkfOQG9D1PqqeQ12lqXIIKlAFvl1ZcGoCaNRgtaEKXN3qLZ6j3xZCT-d65zQdAq32ZN2-UtjhD3AscJLk9kF7rMM1yC2OI07aEoxxj0TarP2U_9bTg4QGDPUwTI4TmCwbj67qwcD6W43el-NmJA62bqOKswlstAobRlWXGQDEiqUQp6LJ41Uyg5hnTTpLGyHSMgkFne0OnwSq12bs0HttjRxLLK_md0vg8VDKGy_pqct4DoZli_UsXuT3hcEH9ng9L-a727OoJ3CESgJFFRNlnoiiLMvLjIs0Kb4mkP_p8BAw0J-6_PgEvufOhA.aw4BGg.UeyNcvrei5H5qFVt3521aHIbK58; HttpOnly; Path=/; SameSite=Lax
```

at body, line 23, column 97, char 1402: expected "…jMjE3ZjA4NjIi.aw⟨3⟩", got "…jMjE3ZjA4NjIi.aw⟨4⟩BGg.PBRB2cJv4CIC…"

body:

```diff
  ⋮
      <link href="/static/css/hookwise-console.css?v=5eb33b94e179" rel="stylesheet">
      <meta name="hookwise-logo-url" content="/static/img/logo.png?v=6bac096cb166">
      <meta name="hookwise-ticket-url-template" content="http://127.0.0.1:38923/v4_6_release/services/system_io/Service/fv_sr100_request.rails?service_recid={ticket_id}">
-     <meta name="csrf-token" content="IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw3[..]">
+     <meta name="csrf-token" content="IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw4BGg.PBRB2cJv4CICH04Q7UTUWAPhToA">
      <meta name="hw-account" content="[..]">
      
      <meta name="hw-perms" content="audit:read dashboard:read endpoint:archive endpoint:read endpoint:test endpoint:write history:delete history:read history:retry secret:reveal secret:rotate settings:read settings:write tenantmap:read tenantmap:write user:manage user:read">
  ⋮
  </head>
  
  <body class="" hx-boost="true"
-     hx-headers='{"X-CSRFToken": "IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw3[..]"}'>
+     hx-headers='{"X-CSRFToken": "IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw4BGg.PBRB2cJv4CICH04Q7UTUWAPhToA"}'>
      
      
  <svg xmlns="http://www.w3.org/2000/svg" class="hw-sprite" aria-hidden="true" focusable="false">
  ⋮
                  </a>
                  
                  <form action="/logout" method="POST" hx-boost="false" style="display: contents">
-                     <input type="hidden" name="csrf_token" value="IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw3[..]">
+                     <input type="hidden" name="csrf_token" value="IjEwMmYxYTFhYjIyODBhMTY0ODFkZDcxNTUxNzcxNTBjMjE3ZjA4NjIi.aw4BGg.PBRB2cJv4CICH04Q7UTUWAPhToA">
                      <button type="submit" class="nav-link nav-logout">
                          
  <svg class="nav-icon" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true" focusable="false">
  ⋮
```

### 833-test-endpoint-viewer

Arguments: `POST /endpoint/test/cfg-alpha-0000000000000000000000000000000000000000000000000001`

at header set-cookie, line 1, column 389, char 388: expected "…uf_X8_ALNfozv.aw⟨3⟩", got "…uf_X8_ALNfozv.aw⟨4⟩BGw.buJG52d1XsdP…"

header set-cookie:

```diff
- session=.eJyVj0FPxCAUhP8L560pXUqhNzXezKqbqAdjCIXHltgFFqira_zvdlebmHjyON_LzJv5QHLMvUh-jApQiwav5IAWJ3r4i1WKRmT_Am6CROFa07o2YDpCSKcZLQ03VU2ZqTsCuCLAmcaTL0DcJtQ-IS1T33kZdRtB6ukCTgdvXZ51b1P28X2WCXK2bpNmncFJl7cyfIPnn2gBwasetRWewWj1VJFVtVRsWRXSUFqQsiFFp7EuNGVlSSrSYUOn1OiH48pXC3uIp68pWe_EKWP9cI93b2EtiovNzeNypYfrcXclzy85dTasVnvl727xgZiw_2VNWcYMWsiMWtxwWjaMc37GmoYQShZoTBDFfzoeDU5uf_X8_ALNfozv.aw3[..]; HttpOnly; Path=/; SameSite=Lax
+ session=.eJyVj0FPxCAUhP8L560pXUqhNzXezKqbqAdjCIXHltgFFqira_zvdlebmHjyON_LzJv5QHLMvUh-jApQiwav5IAWJ3r4i1WKRmT_Am6CROFa07o2YDpCSKcZLQ03VU2ZqTsCuCLAmcaTL0DcJtQ-IS1T33kZdRtB6ukCTgdvXZ51b1P28X2WCXK2bpNmncFJl7cyfIPnn2gBwasetRWewWj1VJFVtVRsWRXSUFqQsiFFp7EuNGVlSSrSYUOn1OiH48pXC3uIp68pWe_EKWP9cI93b2EtiovNzeNypYfrcXclzy85dTasVnvl727xgZiw_2VNWcYMWsiMWtxwWjaMc37GmoYQShZoTBDFfzoeDU5uf_X8_ALNfozv.aw4BGw.buJG52d1XsdPlW08zYMf-pSiM00; HttpOnly; Path=/; SameSite=Lax
```

### 840-cw-boards

Arguments: `GET /api/cw/boards`

at header set-cookie, line 1, column 453, char 452: expected "…wZ_U-vwCrDrzL.aw⟨3⟩", got "…wZ_U-vwCrDrzL.aw⟨4⟩BGw.lZKnsKqkiVJI…"

header set-cookie:

```diff
- session=.eJyVkU9PwzAMxb9LzytKaZv-uXGAgrggDTZNCFVu4tBqXVMSt9NAfHeyQsXETtzyfvKzn50PDwaqS6sHI9DLvVYLaL3FRN_PsbBGlaS32DmYZplkIgMRCs5QVVGYhVIlikPEKwVchUJmgeTO16PZWS9_dn1lQ7lBkI5KsHWlwcgZYCd73XSUgxF1M-Ip-ltCaOlU701DR0PdWNLmMNf_SjIHpy0K93RyxGmjWWuCyW6RqOle7ewn7KCjHfTn4Hviy892JfZa1F5-GcxgaKS7EuMxBCqWPk_D2I8YQz9jUvmViqswqlQgo9i1Nbo9HnqwaKYU1ja6K6cOxV3R7rfrR0wLfour0VxtlsUG7pfVKnl6eGPjDV37fB3HiT2xWgJDKEsgLw-SjLPE_Vd2kQQsjXmymCaV_0l4NHSwO6bUbkFwZ_U-vwCrDrzL.aw3[..]; HttpOnly; Path=/; SameSite=Lax
+ session=.eJyVkU9PwzAMxb9LzytKaZv-uXGAgrggDTZNCFVu4tBqXVMSt9NAfHeyQsXETtzyfvKzn50PDwaqS6sHI9DLvVYLaL3FRN_PsbBGlaS32DmYZplkIgMRCs5QVVGYhVIlikPEKwVchUJmgeTO16PZWS9_dn1lQ7lBkI5KsHWlwcgZYCd73XSUgxF1M-Ip-ltCaOlU701DR0PdWNLmMNf_SjIHpy0K93RyxGmjWWuCyW6RqOle7ewn7KCjHfTn4Hviy892JfZa1F5-GcxgaKS7EuMxBCqWPk_D2I8YQz9jUvmViqswqlQgo9i1Nbo9HnqwaKYU1ja6K6cOxV3R7rfrR0wLfour0VxtlsUG7pfVKnl6eGPjDV37fB3HiT2xWgJDKEsgLw-SjLPE_Vd2kQQsjXmymCaV_0l4NHSwO6bUbkFwZ_U-vwCrDrzL.aw4BGw.lZKnsKqkiVJIaV90muPfslGd4hU; HttpOnly; Path=/; SameSite=Lax
```

### 841-cw-boards-cached

Arguments: `GET /api/cw/boards`

at header set-cookie, line 1, column 453, char 452: expected "…wZ_U-vwCrDrzL.aw⟨3⟩", got "…wZ_U-vwCrDrzL.aw⟨4⟩BGw.lZKnsKqkiVJI…"

header set-cookie:

```diff
- session=.eJyVkU9PwzAMxb9LzytKaZv-uXGAgrggDTZNCFVu4tBqXVMSt9NAfHeyQsXETtzyfvKzn50PDwaqS6sHI9DLvVYLaL3FRN_PsbBGlaS32DmYZplkIgMRCs5QVVGYhVIlikPEKwVchUJmgeTO16PZWS9_dn1lQ7lBkI5KsHWlwcgZYCd73XSUgxF1M-Ip-ltCaOlU701DR0PdWNLmMNf_SjIHpy0K93RyxGmjWWuCyW6RqOle7ewn7KCjHfTn4Hviy892JfZa1F5-GcxgaKS7EuMxBCqWPk_D2I8YQz9jUvmViqswqlQgo9i1Nbo9HnqwaKYU1ja6K6cOxV3R7rfrR0wLfour0VxtlsUG7pfVKnl6eGPjDV37fB3HiT2xWgJDKEsgLw-SjLPE_Vd2kQQsjXmymCaV_0l4NHSwO6bUbkFwZ_U-vwCrDrzL.aw3[..]; HttpOnly; Path=/; SameSite=Lax
+ session=.eJyVkU9PwzAMxb9LzytKaZv-uXGAgrggDTZNCFVu4tBqXVMSt9NAfHeyQsXETtzyfvKzn50PDwaqS6sHI9DLvVYLaL3FRN_PsbBGlaS32DmYZplkIgMRCs5QVVGYhVIlikPEKwVchUJmgeTO16PZWS9_dn1lQ7lBkI5KsHWlwcgZYCd73XSUgxF1M-Ip-ltCaOlU701DR0PdWNLmMNf_SjIHpy0K93RyxGmjWWuCyW6RqOle7ewn7KCjHfTn4Hviy892JfZa1F5-GcxgaKS7EuMxBCqWPk_D2I8YQz9jUvmViqswqlQgo9i1Nbo9HnqwaKYU1ja6K6cOxV3R7rfrR0wLfour0VxtlsUG7pfVKnl6eGPjDV37fB3HiT2xWgJDKEsgLw-SjLPE_Vd2kQQsjXmymCaV_0l4NHSwO6bUbkFwZ_U-vwCrDrzL.aw4BGw.lZKnsKqkiVJIaV90muPfslGd4hU; HttpOnly; Path=/; SameSite=Lax
```

### 842-cw-priorities

Arguments: `GET /api/cw/priorities`

at header set-cookie, line 1, column 389, char 388: expected "…uf_X8_ALNfozv.aw⟨3⟩", got "…uf_X8_ALNfozv.aw⟨4⟩BHA.pCNwV_4P3V9E…"

header set-cookie:

```diff
- session=.eJyVj0FPxCAUhP8L560pXUqhNzXezKqbqAdjCIXHltgFFqira_zvdlebmHjyON_LzJv5QHLMvUh-jApQiwav5IAWJ3r4i1WKRmT_Am6CROFa07o2YDpCSKcZLQ03VU2ZqTsCuCLAmcaTL0DcJtQ-IS1T33kZdRtB6ukCTgdvXZ51b1P28X2WCXK2bpNmncFJl7cyfIPnn2gBwasetRWewWj1VJFVtVRsWRXSUFqQsiFFp7EuNGVlSSrSYUOn1OiH48pXC3uIp68pWe_EKWP9cI93b2EtiovNzeNypYfrcXclzy85dTasVnvl727xgZiw_2VNWcYMWsiMWtxwWjaMc37GmoYQShZoTBDFfzoeDU5uf_X8_ALNfozv.aw3[..]; HttpOnly; Path=/; SameSite=Lax
+ session=.eJyVj0FPxCAUhP8L560pXUqhNzXezKqbqAdjCIXHltgFFqira_zvdlebmHjyON_LzJv5QHLMvUh-jApQiwav5IAWJ3r4i1WKRmT_Am6CROFa07o2YDpCSKcZLQ03VU2ZqTsCuCLAmcaTL0DcJtQ-IS1T33kZdRtB6ukCTgdvXZ51b1P28X2WCXK2bpNmncFJl7cyfIPnn2gBwasetRWewWj1VJFVtVRsWRXSUFqQsiFFp7EuNGVlSSrSYUOn1OiH48pXC3uIp68pWe_EKWP9cI93b2EtiovNzeNypYfrcXclzy85dTasVnvl727xgZiw_2VNWcYMWsiMWtxwWjaMc37GmoYQShZoTBDFfzoeDU5uf_X8_ALNfozv.aw4BHA.pCNwV_4P3V9E8JeNvFJ3aDvCfqk; HttpOnly; Path=/; SameSite=Lax
```

### 843-cw-statuses

Arguments: `GET /api/cw/statuses/1`

at header set-cookie, line 1, column 453, char 452: expected "…wZ_U-vwCrDrzL.aw⟨3⟩", got "…wZ_U-vwCrDrzL.aw⟨4⟩BHA.dGeyfy-MC3Eq…"

header set-cookie:

```diff
- session=.eJyVkU9PwzAMxb9LzytKaZv-uXGAgrggDTZNCFVu4tBqXVMSt9NAfHeyQsXETtzyfvKzn50PDwaqS6sHI9DLvVYLaL3FRN_PsbBGlaS32DmYZplkIgMRCs5QVVGYhVIlikPEKwVchUJmgeTO16PZWS9_dn1lQ7lBkI5KsHWlwcgZYCd73XSUgxF1M-Ip-ltCaOlU701DR0PdWNLmMNf_SjIHpy0K93RyxGmjWWuCyW6RqOle7ewn7KCjHfTn4Hviy892JfZa1F5-GcxgaKS7EuMxBCqWPk_D2I8YQz9jUvmViqswqlQgo9i1Nbo9HnqwaKYU1ja6K6cOxV3R7rfrR0wLfour0VxtlsUG7pfVKnl6eGPjDV37fB3HiT2xWgJDKEsgLw-SjLPE_Vd2kQQsjXmymCaV_0l4NHSwO6bUbkFwZ_U-vwCrDrzL.aw3[..]; HttpOnly; Path=/; SameSite=Lax
+ session=.eJyVkU9PwzAMxb9LzytKaZv-uXGAgrggDTZNCFVu4tBqXVMSt9NAfHeyQsXETtzyfvKzn50PDwaqS6sHI9DLvVYLaL3FRN_PsbBGlaS32DmYZplkIgMRCs5QVVGYhVIlikPEKwVchUJmgeTO16PZWS9_dn1lQ7lBkI5KsHWlwcgZYCd73XSUgxF1M-Ip-ltCaOlU701DR0PdWNLmMNf_SjIHpy0K93RyxGmjWWuCyW6RqOle7ewn7KCjHfTn4Hviy892JfZa1F5-GcxgaKS7EuMxBCqWPk_D2I8YQz9jUvmViqswqlQgo9i1Nbo9HnqwaKYU1ja6K6cOxV3R7rfrR0wLfour0VxtlsUG7pfVKnl6eGPjDV37fB3HiT2xWgJDKEsgLw-SjLPE_Vd2kQQsjXmymCaV_0l4NHSwO6bUbkFwZ_U-vwCrDrzL.aw4BHA.dGeyfy-MC3Eqzg1KvwTj2kez66E; HttpOnly; Path=/; SameSite=Lax
```

### 844-cw-statuses-bad-id

Arguments: `GET /api/cw/statuses/abc`

at header set-cookie, line 1, column 453, char 452: expected "…wZ_U-vwCrDrzL.aw⟨3⟩", got "…wZ_U-vwCrDrzL.aw⟨4⟩BHQ.AFOMjQD9IUEu…"

header set-cookie:

```diff
- session=.eJyVkU9PwzAMxb9LzytKaZv-uXGAgrggDTZNCFVu4tBqXVMSt9NAfHeyQsXETtzyfvKzn50PDwaqS6sHI9DLvVYLaL3FRN_PsbBGlaS32DmYZplkIgMRCs5QVVGYhVIlikPEKwVchUJmgeTO16PZWS9_dn1lQ7lBkI5KsHWlwcgZYCd73XSUgxF1M-Ip-ltCaOlU701DR0PdWNLmMNf_SjIHpy0K93RyxGmjWWuCyW6RqOle7ewn7KCjHfTn4Hviy892JfZa1F5-GcxgaKS7EuMxBCqWPk_D2I8YQz9jUvmViqswqlQgo9i1Nbo9HnqwaKYU1ja6K6cOxV3R7rfrR0wLfour0VxtlsUG7pfVKnl6eGPjDV37fB3HiT2xWgJDKEsgLw-SjLPE_Vd2kQQsjXmymCaV_0l4NHSwO6bUbkFwZ_U-vwCrDrzL.aw3[..]; HttpOnly; Path=/; SameSite=Lax
+ session=.eJyVkU9PwzAMxb9LzytKaZv-uXGAgrggDTZNCFVu4tBqXVMSt9NAfHeyQsXETtzyfvKzn50PDwaqS6sHI9DLvVYLaL3FRN_PsbBGlaS32DmYZplkIgMRCs5QVVGYhVIlikPEKwVchUJmgeTO16PZWS9_dn1lQ7lBkI5KsHWlwcgZYCd73XSUgxF1M-Ip-ltCaOlU701DR0PdWNLmMNf_SjIHpy0K93RyxGmjWWuCyW6RqOle7ewn7KCjHfTn4Hviy892JfZa1F5-GcxgaKS7EuMxBCqWPk_D2I8YQz9jUvmViqswqlQgo9i1Nbo9HnqwaKYU1ja6K6cOxV3R7rfrR0wLfour0VxtlsUG7pfVKnl6eGPjDV37fB3HiT2xWgJDKEsgLw-SjLPE_Vd2kQQsjXmymCaV_0l4NHSwO6bUbkFwZ_U-vwCrDrzL.aw4BHQ.AFOMjQD9IUEu9pnkg1-RacIMB5c; HttpOnly; Path=/; SameSite=Lax
```

at body, line 23, column 97, char 1402: expected "…2ZjNjZDkxZDYi.aw⟨3⟩", got "…2ZjNjZDkxZDYi.aw⟨4⟩BHQ.5Q1Rq9_qAP1U…"

body:

```diff
  ⋮
      <link href="/static/css/hookwise-console.css?v=5eb33b94e179" rel="stylesheet">
      <meta name="hookwise-logo-url" content="/static/img/logo.png?v=6bac096cb166">
      <meta name="hookwise-ticket-url-template" content="http://127.0.0.1:38923/v4_6_release/services/system_io/Service/fv_sr100_request.rails?service_recid={ticket_id}">
-     <meta name="csrf-token" content="Ijg5OWQwYzlhYzNjNjBlZmI0MzkzZGY3ZjZhNDZiZmE2ZjNjZDkxZDYi.aw3[..]">
+     <meta name="csrf-token" content="Ijg5OWQwYzlhYzNjNjBlZmI0MzkzZGY3ZjZhNDZiZmE2ZjNjZDkxZDYi.aw4BHQ.5Q1Rq9_qAP1U2XJrB3EgweZiJaM">
      <meta name="hw-account" content="[..]">
      
      <meta name="hw-perms" content="audit:read dashboard:read endpoint:archive endpoint:read endpoint:test endpoint:write history:read history:retry secret:reveal secret:rotate settings:read tenantmap:read tenantmap:write">
  ⋮
  </head>
  
  <body class="" hx-boost="true"
-     hx-headers='{"X-CSRFToken": "Ijg5OWQwYzlhYzNjNjBlZmI0MzkzZGY3ZjZhNDZiZmE2ZjNjZDkxZDYi.aw3[..]"}'>
+     hx-headers='{"X-CSRFToken": "Ijg5OWQwYzlhYzNjNjBlZmI0MzkzZGY3ZjZhNDZiZmE2ZjNjZDkxZDYi.aw4BHQ.5Q1Rq9_qAP1U2XJrB3EgweZiJaM"}'>
      
      
  <svg xmlns="http://www.w3.org/2000/svg" class="hw-sprite" aria-hidden="true" focusable="false">
  ⋮
                  </a>
                  
                  <form action="/logout" method="POST" hx-boost="false" style="display: contents">
-                     <input type="hidden" name="csrf_token" value="Ijg5OWQwYzlhYzNjNjBlZmI0MzkzZGY3ZjZhNDZiZmE2ZjNjZDkxZDYi.aw3[..]">
+                     <input type="hidden" name="csrf_token" value="Ijg5OWQwYzlhYzNjNjBlZmI0MzkzZGY3ZjZhNDZiZmE2ZjNjZDkxZDYi.aw4BHQ.5Q1Rq9_qAP1U2XJrB3EgweZiJaM">
                      <button type="submit" class="nav-link nav-logout">
                          
  <svg class="nav-icon" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true" focusable="false">
  ⋮
```

### 845-cw-types

Arguments: `GET /api/cw/types/1`

at header set-cookie, line 1, column 453, char 452: expected "…wZ_U-vwCrDrzL.aw⟨3⟩", got "…wZ_U-vwCrDrzL.aw⟨4⟩BHQ.AFOMjQD9IUEu…"

header set-cookie:

```diff
- session=.eJyVkU9PwzAMxb9LzytKaZv-uXGAgrggDTZNCFVu4tBqXVMSt9NAfHeyQsXETtzyfvKzn50PDwaqS6sHI9DLvVYLaL3FRN_PsbBGlaS32DmYZplkIgMRCs5QVVGYhVIlikPEKwVchUJmgeTO16PZWS9_dn1lQ7lBkI5KsHWlwcgZYCd73XSUgxF1M-Ip-ltCaOlU701DR0PdWNLmMNf_SjIHpy0K93RyxGmjWWuCyW6RqOle7ewn7KCjHfTn4Hviy892JfZa1F5-GcxgaKS7EuMxBCqWPk_D2I8YQz9jUvmViqswqlQgo9i1Nbo9HnqwaKYU1ja6K6cOxV3R7rfrR0wLfour0VxtlsUG7pfVKnl6eGPjDV37fB3HiT2xWgJDKEsgLw-SjLPE_Vd2kQQsjXmymCaV_0l4NHSwO6bUbkFwZ_U-vwCrDrzL.aw3[..]; HttpOnly; Path=/; SameSite=Lax
+ session=.eJyVkU9PwzAMxb9LzytKaZv-uXGAgrggDTZNCFVu4tBqXVMSt9NAfHeyQsXETtzyfvKzn50PDwaqS6sHI9DLvVYLaL3FRN_PsbBGlaS32DmYZplkIgMRCs5QVVGYhVIlikPEKwVchUJmgeTO16PZWS9_dn1lQ7lBkI5KsHWlwcgZYCd73XSUgxF1M-Ip-ltCaOlU701DR0PdWNLmMNf_SjIHpy0K93RyxGmjWWuCyW6RqOle7ewn7KCjHfTn4Hviy892JfZa1F5-GcxgaKS7EuMxBCqWPk_D2I8YQz9jUvmViqswqlQgo9i1Nbo9HnqwaKYU1ja6K6cOxV3R7rfrR0wLfour0VxtlsUG7pfVKnl6eGPjDV37fB3HiT2xWgJDKEsgLw-SjLPE_Vd2kQQsjXmymCaV_0l4NHSwO6bUbkFwZ_U-vwCrDrzL.aw4BHQ.AFOMjQD9IUEu9pnkg1-RacIMB5c; HttpOnly; Path=/; SameSite=Lax
```

### 846-cw-subtypes

Arguments: `GET /api/cw/subtypes/1`

at header set-cookie, line 1, column 453, char 452: expected "…wZ_U-vwCrDrzL.aw⟨3⟩", got "…wZ_U-vwCrDrzL.aw⟨4⟩BHQ.AFOMjQD9IUEu…"

header set-cookie:

```diff
- session=.eJyVkU9PwzAMxb9LzytKaZv-uXGAgrggDTZNCFVu4tBqXVMSt9NAfHeyQsXETtzyfvKzn50PDwaqS6sHI9DLvVYLaL3FRN_PsbBGlaS32DmYZplkIgMRCs5QVVGYhVIlikPEKwVchUJmgeTO16PZWS9_dn1lQ7lBkI5KsHWlwcgZYCd73XSUgxF1M-Ip-ltCaOlU701DR0PdWNLmMNf_SjIHpy0K93RyxGmjWWuCyW6RqOle7ewn7KCjHfTn4Hviy892JfZa1F5-GcxgaKS7EuMxBCqWPk_D2I8YQz9jUvmViqswqlQgo9i1Nbo9HnqwaKYU1ja6K6cOxV3R7rfrR0wLfour0VxtlsUG7pfVKnl6eGPjDV37fB3HiT2xWgJDKEsgLw-SjLPE_Vd2kQQsjXmymCaV_0l4NHSwO6bUbkFwZ_U-vwCrDrzL.aw3[..]; HttpOnly; Path=/; SameSite=Lax
+ session=.eJyVkU9PwzAMxb9LzytKaZv-uXGAgrggDTZNCFVu4tBqXVMSt9NAfHeyQsXETtzyfvKzn50PDwaqS6sHI9DLvVYLaL3FRN_PsbBGlaS32DmYZplkIgMRCs5QVVGYhVIlikPEKwVchUJmgeTO16PZWS9_dn1lQ7lBkI5KsHWlwcgZYCd73XSUgxF1M-Ip-ltCaOlU701DR0PdWNLmMNf_SjIHpy0K93RyxGmjWWuCyW6RqOle7ewn7KCjHfTn4Hviy892JfZa1F5-GcxgaKS7EuMxBCqWPk_D2I8YQz9jUvmViqswqlQgo9i1Nbo9HnqwaKYU1ja6K6cOxV3R7rfrR0wLfour0VxtlsUG7pfVKnl6eGPjDV37fB3HiT2xWgJDKEsgLw-SjLPE_Vd2kQQsjXmymCaV_0l4NHSwO6bUbkFwZ_U-vwCrDrzL.aw4BHQ.AFOMjQD9IUEu9pnkg1-RacIMB5c; HttpOnly; Path=/; SameSite=Lax
```

### 847-cw-items

Arguments: `GET /api/cw/items/2`

at header set-cookie, line 1, column 453, char 452: expected "…wZ_U-vwCrDrzL.aw⟨3⟩", got "…wZ_U-vwCrDrzL.aw⟨4⟩BHg.0TE6aakSBAYL…"

header set-cookie:

```diff
- session=.eJyVkU9PwzAMxb9LzytKaZv-uXGAgrggDTZNCFVu4tBqXVMSt9NAfHeyQsXETtzyfvKzn50PDwaqS6sHI9DLvVYLaL3FRN_PsbBGlaS32DmYZplkIgMRCs5QVVGYhVIlikPEKwVchUJmgeTO16PZWS9_dn1lQ7lBkI5KsHWlwcgZYCd73XSUgxF1M-Ip-ltCaOlU701DR0PdWNLmMNf_SjIHpy0K93RyxGmjWWuCyW6RqOle7ewn7KCjHfTn4Hviy892JfZa1F5-GcxgaKS7EuMxBCqWPk_D2I8YQz9jUvmViqswqlQgo9i1Nbo9HnqwaKYU1ja6K6cOxV3R7rfrR0wLfour0VxtlsUG7pfVKnl6eGPjDV37fB3HiT2xWgJDKEsgLw-SjLPE_Vd2kQQsjXmymCaV_0l4NHSwO6bUbkFwZ_U-vwCrDrzL.aw3[..]; HttpOnly; Path=/; SameSite=Lax
+ session=.eJyVkU9PwzAMxb9LzytKaZv-uXGAgrggDTZNCFVu4tBqXVMSt9NAfHeyQsXETtzyfvKzn50PDwaqS6sHI9DLvVYLaL3FRN_PsbBGlaS32DmYZplkIgMRCs5QVVGYhVIlikPEKwVchUJmgeTO16PZWS9_dn1lQ7lBkI5KsHWlwcgZYCd73XSUgxF1M-Ip-ltCaOlU701DR0PdWNLmMNf_SjIHpy0K93RyxGmjWWuCyW6RqOle7ewn7KCjHfTn4Hviy892JfZa1F5-GcxgaKS7EuMxBCqWPk_D2I8YQz9jUvmViqswqlQgo9i1Nbo9HnqwaKYU1ja6K6cOxV3R7rfrR0wLfour0VxtlsUG7pfVKnl6eGPjDV37fB3HiT2xWgJDKEsgLw-SjLPE_Vd2kQQsjXmymCaV_0l4NHSwO6bUbkFwZ_U-vwCrDrzL.aw4BHg.0TE6aakSBAYL07eyTaNZ-MOBdEk; HttpOnly; Path=/; SameSite=Lax
```

### 848-cw-companies

Arguments: `GET /api/cw/companies`

at header set-cookie, line 1, column 453, char 452: expected "…wZ_U-vwCrDrzL.aw⟨3⟩", got "…wZ_U-vwCrDrzL.aw⟨4⟩BHg.0TE6aakSBAYL…"

header set-cookie:

```diff
- session=.eJyVkU9PwzAMxb9LzytKaZv-uXGAgrggDTZNCFVu4tBqXVMSt9NAfHeyQsXETtzyfvKzn50PDwaqS6sHI9DLvVYLaL3FRN_PsbBGlaS32DmYZplkIgMRCs5QVVGYhVIlikPEKwVchUJmgeTO16PZWS9_dn1lQ7lBkI5KsHWlwcgZYCd73XSUgxF1M-Ip-ltCaOlU701DR0PdWNLmMNf_SjIHpy0K93RyxGmjWWuCyW6RqOle7ewn7KCjHfTn4Hviy892JfZa1F5-GcxgaKS7EuMxBCqWPk_D2I8YQz9jUvmViqswqlQgo9i1Nbo9HnqwaKYU1ja6K6cOxV3R7rfrR0wLfour0VxtlsUG7pfVKnl6eGPjDV37fB3HiT2xWgJDKEsgLw-SjLPE_Vd2kQQsjXmymCaV_0l4NHSwO6bUbkFwZ_U-vwCrDrzL.aw3[..]; HttpOnly; Path=/; SameSite=Lax
+ session=.eJyVkU9PwzAMxb9LzytKaZv-uXGAgrggDTZNCFVu4tBqXVMSt9NAfHeyQsXETtzyfvKzn50PDwaqS6sHI9DLvVYLaL3FRN_PsbBGlaS32DmYZplkIgMRCs5QVVGYhVIlikPEKwVchUJmgeTO16PZWS9_dn1lQ7lBkI5KsHWlwcgZYCd73XSUgxF1M-Ip-ltCaOlU701DR0PdWNLmMNf_SjIHpy0K93RyxGmjWWuCyW6RqOle7ewn7KCjHfTn4Hviy892JfZa1F5-GcxgaKS7EuMxBCqWPk_D2I8YQz9jUvmViqswqlQgo9i1Nbo9HnqwaKYU1ja6K6cOxV3R7rfrR0wLfour0VxtlsUG7pfVKnl6eGPjDV37fB3HiT2xWgJDKEsgLw-SjLPE_Vd2kQQsjXmymCaV_0l4NHSwO6bUbkFwZ_U-vwCrDrzL.aw4BHg.0TE6aakSBAYL07eyTaNZ-MOBdEk; HttpOnly; Path=/; SameSite=Lax
```

### 849-cw-companies-search

Arguments: `GET '/api/cw/companies?search=O%27Brien+%26+Co'`

at header set-cookie, line 1, column 453, char 452: expected "…wZ_U-vwCrDrzL.aw⟨3⟩", got "…wZ_U-vwCrDrzL.aw⟨4⟩BHw.aSalfnAi5DD6…"

header set-cookie:

```diff
- session=.eJyVkU9PwzAMxb9LzytKaZv-uXGAgrggDTZNCFVu4tBqXVMSt9NAfHeyQsXETtzyfvKzn50PDwaqS6sHI9DLvVYLaL3FRN_PsbBGlaS32DmYZplkIgMRCs5QVVGYhVIlikPEKwVchUJmgeTO16PZWS9_dn1lQ7lBkI5KsHWlwcgZYCd73XSUgxF1M-Ip-ltCaOlU701DR0PdWNLmMNf_SjIHpy0K93RyxGmjWWuCyW6RqOle7ewn7KCjHfTn4Hviy892JfZa1F5-GcxgaKS7EuMxBCqWPk_D2I8YQz9jUvmViqswqlQgo9i1Nbo9HnqwaKYU1ja6K6cOxV3R7rfrR0wLfour0VxtlsUG7pfVKnl6eGPjDV37fB3HiT2xWgJDKEsgLw-SjLPE_Vd2kQQsjXmymCaV_0l4NHSwO6bUbkFwZ_U-vwCrDrzL.aw3[..]; HttpOnly; Path=/; SameSite=Lax
+ session=.eJyVkU9PwzAMxb9LzytKaZv-uXGAgrggDTZNCFVu4tBqXVMSt9NAfHeyQsXETtzyfvKzn50PDwaqS6sHI9DLvVYLaL3FRN_PsbBGlaS32DmYZplkIgMRCs5QVVGYhVIlikPEKwVchUJmgeTO16PZWS9_dn1lQ7lBkI5KsHWlwcgZYCd73XSUgxF1M-Ip-ltCaOlU701DR0PdWNLmMNf_SjIHpy0K93RyxGmjWWuCyW6RqOle7ewn7KCjHfTn4Hviy892JfZa1F5-GcxgaKS7EuMxBCqWPk_D2I8YQz9jUvmViqswqlQgo9i1Nbo9HnqwaKYU1ja6K6cOxV3R7rfrR0wLfour0VxtlsUG7pfVKnl6eGPjDV37fB3HiT2xWgJDKEsgLw-SjLPE_Vd2kQQsjXmymCaV_0l4NHSwO6bUbkFwZ_U-vwCrDrzL.aw4BHw.aSalfnAi5DD68JP_1gjNCcQKwx4; HttpOnly; Path=/; SameSite=Lax
```

### 851-cw-companies-cached

Arguments: `GET /api/cw/companies`

at header set-cookie, line 1, column 467, char 466: expected "…J-6_PgEvufOhA.aw⟨3⟩", got "…J-6_PgEvufOhA.aw⟨4⟩BIA.4slNN2G7WMHX…"

header set-cookie:

```diff
- session=.eJyVkUFOwzAQRe-SNUGxm8RJDoBEEaxAlCJkTeNJY5HYkT1tVRB3xw0NLbBiY_k__T-eGb9HsKFWertxNUZV1NkauuhipG9_ce1dI8m-ogmQJbxhwGDFeZEAy9OCKSVYljERzqTmTDRJkfOQG9D1PqqeQ12lqXIIKlAFvl1ZcGoCaNRgtaEKXN3qLZ6j3xZCT-d65zQdAq32ZN2-UtjhD3AscJLk9kF7rMM1yC2OI07aEoxxj0TarP2U_9bTg4QGDPUwTI4TmCwbj67qwcD6W43el-NmJA62bqOKswlstAobRlWXGQDEiqUQp6LJ41Uyg5hnTTpLGyHSMgkFne0OnwSq12bs0HttjRxLLK_md0vg8VDKGy_pqct4DoZli_UsXuT3hcEH9ng9L-a727OoJ3CESgJFFRNlnoiiLMvLjIs0Kb4mkP_p8BAw0J-6_PgEvufOhA.aw3[..]; HttpOnly; Path=/; SameSite=Lax
+ session=.eJyVkUFOwzAQRe-SNUGxm8RJDoBEEaxAlCJkTeNJY5HYkT1tVRB3xw0NLbBiY_k__T-eGb9HsKFWertxNUZV1NkauuhipG9_ce1dI8m-ogmQJbxhwGDFeZEAy9OCKSVYljERzqTmTDRJkfOQG9D1PqqeQ12lqXIIKlAFvl1ZcGoCaNRgtaEKXN3qLZ6j3xZCT-d65zQdAq32ZN2-UtjhD3AscJLk9kF7rMM1yC2OI07aEoxxj0TarP2U_9bTg4QGDPUwTI4TmCwbj67qwcD6W43el-NmJA62bqOKswlstAobRlWXGQDEiqUQp6LJ41Uyg5hnTTpLGyHSMgkFne0OnwSq12bs0HttjRxLLK_md0vg8VDKGy_pqct4DoZli_UsXuT3hcEH9ng9L-a727OoJ3CESgJFFRNlnoiiLMvLjIs0Kb4mkP_p8BAw0J-6_PgEvufOhA.aw4BIA.4slNN2G7WMHXYEz_l6fnCqvfawQ; HttpOnly; Path=/; SameSite=Lax
```
