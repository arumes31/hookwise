# App replay

Build: `rust/app/target/debug/run-original`

Passed: 82/119

Fallback rate: 7.6% (9/119 cases answered by the original)

## Distinct differences

| Cases | Id | Where | Kind |
| ---: | --- | --- | --- |
| 36 | `e636aa60` | `effects` | lines missing |
| 1 | `1fee5463` | `header allow` | text |

## Failing cases

### 050-logout-get-not-allowed

Arguments: `GET /logout`

at header allow, line 1, column 1, char 0: expected "⟨P⟩OST, OPTIONS", got "⟨O⟩PTIONS, POST"

header allow:

```diff
- POST, OPTIONS
+ OPTIONS, POST
```

### 463-override-unknown-inactive

Arguments: `PUT /api/users/40000000-0000-4000-8000-000000000002/authorization-override`

at effects (lines missing), line 128, length 11163 expected, 11638 got

effects:

```diff
  ⋮
  ## redis
  hookwise:metrics:counter:hookwise_webhooks_received_total:{"config_name": "Alpha uptime", "status": "queued"} string persistent "1"
  hookwise:metrics:counter:hookwise_webhooks_received_total:{"config_name": "Alpha uptime", "status": "unauthorized"} string persistent "1"
- hookwise:rate-limit:cfg-alpha-0000000000000000000000000000000000000000000000000001:[..] string expiring "2"
  hookwise:user-session:<sid> string expiring "{\"id\":\"<sid>\",\"user_id\":\"[..]\",\"username\":\"viewer\",\"auth_source\":\"local\",\"created_at\":\"[..]\",\"last_seen_at\":\"[..]\",\"ip_address\":\"127.0.0.1\",\"user_agent\":\"hookwise-harness/1\"}"
  hookwise:user-session:<sid> string expiring "{\"id\":\"<sid>\",\"user_id\":\"[..]\",\"username\":\"operator\",\"auth_source\":\"local\",\"created_at\":\"[..]\",\"last_seen_at\":\"[..]\",\"ip_address\":\"127.0.0.1\",\"user_agent\":\"hookwise-harness/1\"}"
  hookwise:user-session:<sid> string expiring "{\"id\":\"<sid>\",\"user_id\":\"[..]\",\"username\":\"operator\",\"auth_source\":\"local\",\"created_at\":\"[..]\",\"last_seen_at\":\"[..]\",\"ip_address\":\"127.0.0.1\",\"user_agent\":\"hookwise-harness/1\"}"
  ⋮
```

### 464-override-on

Arguments: `PUT /api/users/40000000-0000-4000-8000-000000000002/authorization-override`

at effects (lines missing), line 129, length 11248 expected, 11723 got

effects:

```diff
  ⋮
  ## redis
  hookwise:metrics:counter:hookwise_webhooks_received_total:{"config_name": "Alpha uptime", "status": "queued"} string persistent "1"
  hookwise:metrics:counter:hookwise_webhooks_received_total:{"config_name": "Alpha uptime", "status": "unauthorized"} string persistent "1"
- hookwise:rate-limit:cfg-alpha-0000000000000000000000000000000000000000000000000001:[..] string expiring "2"
  hookwise:user-session:<sid> string expiring "{\"id\":\"<sid>\",\"user_id\":\"[..]\",\"username\":\"viewer\",\"auth_source\":\"local\",\"created_at\":\"[..]\",\"last_seen_at\":\"[..]\",\"ip_address\":\"127.0.0.1\",\"user_agent\":\"hookwise-harness/1\"}"
  hookwise:user-session:<sid> string expiring "{\"id\":\"<sid>\",\"user_id\":\"[..]\",\"username\":\"operator\",\"auth_source\":\"local\",\"created_at\":\"[..]\",\"last_seen_at\":\"[..]\",\"ip_address\":\"127.0.0.1\",\"user_agent\":\"hookwise-harness/1\"}"
  hookwise:user-session:<sid> string expiring "{\"id\":\"<sid>\",\"user_id\":\"[..]\",\"username\":\"operator\",\"auth_source\":\"local\",\"created_at\":\"[..]\",\"last_seen_at\":\"[..]\",\"ip_address\":\"127.0.0.1\",\"user_agent\":\"hookwise-harness/1\"}"
  ⋮
```

### 465-override-off

Arguments: `PUT /api/users/40000000-0000-4000-8000-000000000002/authorization-override`

at effects (lines missing), line 130, length 11338 expected, 11813 got

effects:

```diff
  ⋮
  ## redis
  hookwise:metrics:counter:hookwise_webhooks_received_total:{"config_name": "Alpha uptime", "status": "queued"} string persistent "1"
  hookwise:metrics:counter:hookwise_webhooks_received_total:{"config_name": "Alpha uptime", "status": "unauthorized"} string persistent "1"
- hookwise:rate-limit:cfg-alpha-0000000000000000000000000000000000000000000000000001:[..] string expiring "2"
  hookwise:user-session:<sid> string expiring "{\"id\":\"<sid>\",\"user_id\":\"[..]\",\"username\":\"viewer\",\"auth_source\":\"local\",\"created_at\":\"[..]\",\"last_seen_at\":\"[..]\",\"ip_address\":\"127.0.0.1\",\"user_agent\":\"hookwise-harness/1\"}"
  hookwise:user-session:<sid> string expiring "{\"id\":\"<sid>\",\"user_id\":\"[..]\",\"username\":\"operator\",\"auth_source\":\"local\",\"created_at\":\"[..]\",\"last_seen_at\":\"[..]\",\"ip_address\":\"127.0.0.1\",\"user_agent\":\"hookwise-harness/1\"}"
  hookwise:user-session:<sid> string expiring "{\"id\":\"<sid>\",\"user_id\":\"[..]\",\"username\":\"operator\",\"auth_source\":\"local\",\"created_at\":\"[..]\",\"last_seen_at\":\"[..]\",\"ip_address\":\"127.0.0.1\",\"user_agent\":\"hookwise-harness/1\"}"
  ⋮
```

### 466-users-list-after-override

Arguments: `GET /api/users`

at effects (lines missing), line 130, length 11338 expected, 11813 got

effects:

```diff
  ⋮
  ## redis
  hookwise:metrics:counter:hookwise_webhooks_received_total:{"config_name": "Alpha uptime", "status": "queued"} string persistent "1"
  hookwise:metrics:counter:hookwise_webhooks_received_total:{"config_name": "Alpha uptime", "status": "unauthorized"} string persistent "1"
- hookwise:rate-limit:cfg-alpha-0000000000000000000000000000000000000000000000000001:[..] string expiring "2"
  hookwise:user-session:<sid> string expiring "{\"id\":\"<sid>\",\"user_id\":\"[..]\",\"username\":\"viewer\",\"auth_source\":\"local\",\"created_at\":\"[..]\",\"last_seen_at\":\"[..]\",\"ip_address\":\"127.0.0.1\",\"user_agent\":\"hookwise-harness/1\"}"
  hookwise:user-session:<sid> string expiring "{\"id\":\"<sid>\",\"user_id\":\"[..]\",\"username\":\"operator\",\"auth_source\":\"local\",\"created_at\":\"[..]\",\"last_seen_at\":\"[..]\",\"ip_address\":\"127.0.0.1\",\"user_agent\":\"hookwise-harness/1\"}"
  hookwise:user-session:<sid> string expiring "{\"id\":\"<sid>\",\"user_id\":\"[..]\",\"username\":\"operator\",\"auth_source\":\"local\",\"created_at\":\"[..]\",\"last_seen_at\":\"[..]\",\"ip_address\":\"127.0.0.1\",\"user_agent\":\"hookwise-harness/1\"}"
  ⋮
```

### 467-override-missing

Arguments: `PUT /api/users/40000000-0000-4000-8000-000000000999/authorization-override`

at effects (lines missing), line 130, length 11338 expected, 11813 got

effects:

```diff
  ⋮
  ## redis
  hookwise:metrics:counter:hookwise_webhooks_received_total:{"config_name": "Alpha uptime", "status": "queued"} string persistent "1"
  hookwise:metrics:counter:hookwise_webhooks_received_total:{"config_name": "Alpha uptime", "status": "unauthorized"} string persistent "1"
- hookwise:rate-limit:cfg-alpha-0000000000000000000000000000000000000000000000000001:[..] string expiring "2"
  hookwise:user-session:<sid> string expiring "{\"id\":\"<sid>\",\"user_id\":\"[..]\",\"username\":\"viewer\",\"auth_source\":\"local\",\"created_at\":\"[..]\",\"last_seen_at\":\"[..]\",\"ip_address\":\"127.0.0.1\",\"user_agent\":\"hookwise-harness/1\"}"
  hookwise:user-session:<sid> string expiring "{\"id\":\"<sid>\",\"user_id\":\"[..]\",\"username\":\"operator\",\"auth_source\":\"local\",\"created_at\":\"[..]\",\"last_seen_at\":\"[..]\",\"ip_address\":\"127.0.0.1\",\"user_agent\":\"hookwise-harness/1\"}"
  hookwise:user-session:<sid> string expiring "{\"id\":\"<sid>\",\"user_id\":\"[..]\",\"username\":\"operator\",\"auth_source\":\"local\",\"created_at\":\"[..]\",\"last_seen_at\":\"[..]\",\"ip_address\":\"127.0.0.1\",\"user_agent\":\"hookwise-harness/1\"}"
  ⋮
```

### 468-entra-binding-reset

Arguments: `DELETE /api/users/40000000-0000-4000-8000-000000000002/entra-binding`

at effects (lines missing), line 131, length 11392 expected, 11867 got

effects:

```diff
  ⋮
  ## redis
  hookwise:metrics:counter:hookwise_webhooks_received_total:{"config_name": "Alpha uptime", "status": "queued"} string persistent "1"
  hookwise:metrics:counter:hookwise_webhooks_received_total:{"config_name": "Alpha uptime", "status": "unauthorized"} string persistent "1"
- hookwise:rate-limit:cfg-alpha-0000000000000000000000000000000000000000000000000001:[..] string expiring "2"
  hookwise:user-session:<sid> string expiring "{\"id\":\"<sid>\",\"user_id\":\"[..]\",\"username\":\"viewer\",\"auth_source\":\"local\",\"created_at\":\"[..]\",\"last_seen_at\":\"[..]\",\"ip_address\":\"127.0.0.1\",\"user_agent\":\"hookwise-harness/1\"}"
  hookwise:user-session:<sid> string expiring "{\"id\":\"<sid>\",\"user_id\":\"[..]\",\"username\":\"operator\",\"auth_source\":\"local\",\"created_at\":\"[..]\",\"last_seen_at\":\"[..]\",\"ip_address\":\"127.0.0.1\",\"user_agent\":\"hookwise-harness/1\"}"
  hookwise:user-session:<sid> string expiring "{\"id\":\"<sid>\",\"user_id\":\"[..]\",\"username\":\"operator\",\"auth_source\":\"local\",\"created_at\":\"[..]\",\"last_seen_at\":\"[..]\",\"ip_address\":\"127.0.0.1\",\"user_agent\":\"hookwise-harness/1\"}"
  ⋮
```

### 469-entra-binding-missing

Arguments: `DELETE /api/users/40000000-0000-4000-8000-000000000999/entra-binding`

at effects (lines missing), line 131, length 11392 expected, 11867 got

effects:

```diff
  ⋮
  ## redis
  hookwise:metrics:counter:hookwise_webhooks_received_total:{"config_name": "Alpha uptime", "status": "queued"} string persistent "1"
  hookwise:metrics:counter:hookwise_webhooks_received_total:{"config_name": "Alpha uptime", "status": "unauthorized"} string persistent "1"
- hookwise:rate-limit:cfg-alpha-0000000000000000000000000000000000000000000000000001:[..] string expiring "2"
  hookwise:user-session:<sid> string expiring "{\"id\":\"<sid>\",\"user_id\":\"[..]\",\"username\":\"viewer\",\"auth_source\":\"local\",\"created_at\":\"[..]\",\"last_seen_at\":\"[..]\",\"ip_address\":\"127.0.0.1\",\"user_agent\":\"hookwise-harness/1\"}"
  hookwise:user-session:<sid> string expiring "{\"id\":\"<sid>\",\"user_id\":\"[..]\",\"username\":\"operator\",\"auth_source\":\"local\",\"created_at\":\"[..]\",\"last_seen_at\":\"[..]\",\"ip_address\":\"127.0.0.1\",\"user_agent\":\"hookwise-harness/1\"}"
  hookwise:user-session:<sid> string expiring "{\"id\":\"<sid>\",\"user_id\":\"[..]\",\"username\":\"operator\",\"auth_source\":\"local\",\"created_at\":\"[..]\",\"last_seen_at\":\"[..]\",\"ip_address\":\"127.0.0.1\",\"user_agent\":\"hookwise-harness/1\"}"
  ⋮
```

### 470-role-create-no-key

Arguments: `POST /api/roles`

at effects (lines missing), line 131, length 11392 expected, 11867 got

effects:

```diff
  ⋮
  ## redis
  hookwise:metrics:counter:hookwise_webhooks_received_total:{"config_name": "Alpha uptime", "status": "queued"} string persistent "1"
  hookwise:metrics:counter:hookwise_webhooks_received_total:{"config_name": "Alpha uptime", "status": "unauthorized"} string persistent "1"
- hookwise:rate-limit:cfg-alpha-0000000000000000000000000000000000000000000000000001:[..] string expiring "2"
  hookwise:user-session:<sid> string expiring "{\"id\":\"<sid>\",\"user_id\":\"[..]\",\"username\":\"viewer\",\"auth_source\":\"local\",\"created_at\":\"[..]\",\"last_seen_at\":\"[..]\",\"ip_address\":\"127.0.0.1\",\"user_agent\":\"hookwise-harness/1\"}"
  hookwise:user-session:<sid> string expiring "{\"id\":\"<sid>\",\"user_id\":\"[..]\",\"username\":\"operator\",\"auth_source\":\"local\",\"created_at\":\"[..]\",\"last_seen_at\":\"[..]\",\"ip_address\":\"127.0.0.1\",\"user_agent\":\"hookwise-harness/1\"}"
  hookwise:user-session:<sid> string expiring "{\"id\":\"<sid>\",\"user_id\":\"[..]\",\"username\":\"operator\",\"auth_source\":\"local\",\"created_at\":\"[..]\",\"last_seen_at\":\"[..]\",\"ip_address\":\"127.0.0.1\",\"user_agent\":\"hookwise-harness/1\"}"
  ⋮
```

### 471-role-create-duplicate

Arguments: `POST /api/roles`

at effects (lines missing), line 131, length 11392 expected, 11867 got

effects:

```diff
  ⋮
  ## redis
  hookwise:metrics:counter:hookwise_webhooks_received_total:{"config_name": "Alpha uptime", "status": "queued"} string persistent "1"
  hookwise:metrics:counter:hookwise_webhooks_received_total:{"config_name": "Alpha uptime", "status": "unauthorized"} string persistent "1"
- hookwise:rate-limit:cfg-alpha-0000000000000000000000000000000000000000000000000001:[..] string expiring "2"
  hookwise:user-session:<sid> string expiring "{\"id\":\"<sid>\",\"user_id\":\"[..]\",\"username\":\"viewer\",\"auth_source\":\"local\",\"created_at\":\"[..]\",\"last_seen_at\":\"[..]\",\"ip_address\":\"127.0.0.1\",\"user_agent\":\"hookwise-harness/1\"}"
  hookwise:user-session:<sid> string expiring "{\"id\":\"<sid>\",\"user_id\":\"[..]\",\"username\":\"operator\",\"auth_source\":\"local\",\"created_at\":\"[..]\",\"last_seen_at\":\"[..]\",\"ip_address\":\"127.0.0.1\",\"user_agent\":\"hookwise-harness/1\"}"
  hookwise:user-session:<sid> string expiring "{\"id\":\"<sid>\",\"user_id\":\"[..]\",\"username\":\"operator\",\"auth_source\":\"local\",\"created_at\":\"[..]\",\"last_seen_at\":\"[..]\",\"ip_address\":\"127.0.0.1\",\"user_agent\":\"hookwise-harness/1\"}"
  ⋮
```

### 472-role-create-unknown-perm

Arguments: `POST /api/roles`

at effects (lines missing), line 131, length 11392 expected, 11867 got

effects:

```diff
  ⋮
  ## redis
  hookwise:metrics:counter:hookwise_webhooks_received_total:{"config_name": "Alpha uptime", "status": "queued"} string persistent "1"
  hookwise:metrics:counter:hookwise_webhooks_received_total:{"config_name": "Alpha uptime", "status": "unauthorized"} string persistent "1"
- hookwise:rate-limit:cfg-alpha-0000000000000000000000000000000000000000000000000001:[..] string expiring "2"
  hookwise:user-session:<sid> string expiring "{\"id\":\"<sid>\",\"user_id\":\"[..]\",\"username\":\"viewer\",\"auth_source\":\"local\",\"created_at\":\"[..]\",\"last_seen_at\":\"[..]\",\"ip_address\":\"127.0.0.1\",\"user_agent\":\"hookwise-harness/1\"}"
  hookwise:user-session:<sid> string expiring "{\"id\":\"<sid>\",\"user_id\":\"[..]\",\"username\":\"operator\",\"auth_source\":\"local\",\"created_at\":\"[..]\",\"last_seen_at\":\"[..]\",\"ip_address\":\"127.0.0.1\",\"user_agent\":\"hookwise-harness/1\"}"
  hookwise:user-session:<sid> string expiring "{\"id\":\"<sid>\",\"user_id\":\"[..]\",\"username\":\"operator\",\"auth_source\":\"local\",\"created_at\":\"[..]\",\"last_seen_at\":\"[..]\",\"ip_address\":\"127.0.0.1\",\"user_agent\":\"hookwise-harness/1\"}"
  ⋮
```

### 473-role-create

Arguments: `POST /api/roles`

at effects (lines missing), line 135, length 11519 expected, 11994 got

effects:

```diff
  ⋮
  ## redis
  hookwise:metrics:counter:hookwise_webhooks_received_total:{"config_name": "Alpha uptime", "status": "queued"} string persistent "1"
  hookwise:metrics:counter:hookwise_webhooks_received_total:{"config_name": "Alpha uptime", "status": "unauthorized"} string persistent "1"
- hookwise:rate-limit:cfg-alpha-0000000000000000000000000000000000000000000000000001:[..] string expiring "2"
  hookwise:user-session:<sid> string expiring "{\"id\":\"<sid>\",\"user_id\":\"[..]\",\"username\":\"viewer\",\"auth_source\":\"local\",\"created_at\":\"[..]\",\"last_seen_at\":\"[..]\",\"ip_address\":\"127.0.0.1\",\"user_agent\":\"hookwise-harness/1\"}"
  hookwise:user-session:<sid> string expiring "{\"id\":\"<sid>\",\"user_id\":\"[..]\",\"username\":\"operator\",\"auth_source\":\"local\",\"created_at\":\"[..]\",\"last_seen_at\":\"[..]\",\"ip_address\":\"127.0.0.1\",\"user_agent\":\"hookwise-harness/1\"}"
  hookwise:user-session:<sid> string expiring "{\"id\":\"<sid>\",\"user_id\":\"[..]\",\"username\":\"operator\",\"auth_source\":\"local\",\"created_at\":\"[..]\",\"last_seen_at\":\"[..]\",\"ip_address\":\"127.0.0.1\",\"user_agent\":\"hookwise-harness/1\"}"
  ⋮
```

### 474-role-create-viewer-denied

Arguments: `POST /api/roles`

at effects (lines missing), line 136, length 11593 expected, 12068 got

effects:

```diff
  ⋮
  ## redis
  hookwise:metrics:counter:hookwise_webhooks_received_total:{"config_name": "Alpha uptime", "status": "queued"} string persistent "1"
  hookwise:metrics:counter:hookwise_webhooks_received_total:{"config_name": "Alpha uptime", "status": "unauthorized"} string persistent "1"
- hookwise:rate-limit:cfg-alpha-0000000000000000000000000000000000000000000000000001:[..] string expiring "2"
  hookwise:user-session:<sid> string expiring "{\"id\":\"<sid>\",\"user_id\":\"[..]\",\"username\":\"viewer\",\"auth_source\":\"local\",\"created_at\":\"[..]\",\"last_seen_at\":\"[..]\",\"ip_address\":\"127.0.0.1\",\"user_agent\":\"hookwise-harness/1\"}"
  hookwise:user-session:<sid> string expiring "{\"id\":\"<sid>\",\"user_id\":\"[..]\",\"username\":\"operator\",\"auth_source\":\"local\",\"created_at\":\"[..]\",\"last_seen_at\":\"[..]\",\"ip_address\":\"127.0.0.1\",\"user_agent\":\"hookwise-harness/1\"}"
  hookwise:user-session:<sid> string expiring "{\"id\":\"<sid>\",\"user_id\":\"[..]\",\"username\":\"operator\",\"auth_source\":\"local\",\"created_at\":\"[..]\",\"last_seen_at\":\"[..]\",\"ip_address\":\"127.0.0.1\",\"user_agent\":\"hookwise-harness/1\"}"
  ⋮
```

### 475-role-update-builtin

Arguments: `PATCH /api/roles/35fd1a9d-b93c-4f58-8c7c-0fb4cfe913f2`

at effects (lines missing), line 136, length 11593 expected, 12068 got

effects:

```diff
  ⋮
  ## redis
  hookwise:metrics:counter:hookwise_webhooks_received_total:{"config_name": "Alpha uptime", "status": "queued"} string persistent "1"
  hookwise:metrics:counter:hookwise_webhooks_received_total:{"config_name": "Alpha uptime", "status": "unauthorized"} string persistent "1"
- hookwise:rate-limit:cfg-alpha-0000000000000000000000000000000000000000000000000001:[..] string expiring "2"
  hookwise:user-session:<sid> string expiring "{\"id\":\"<sid>\",\"user_id\":\"[..]\",\"username\":\"viewer\",\"auth_source\":\"local\",\"created_at\":\"[..]\",\"last_seen_at\":\"[..]\",\"ip_address\":\"127.0.0.1\",\"user_agent\":\"hookwise-harness/1\"}"
  hookwise:user-session:<sid> string expiring "{\"id\":\"<sid>\",\"user_id\":\"[..]\",\"username\":\"operator\",\"auth_source\":\"local\",\"created_at\":\"[..]\",\"last_seen_at\":\"[..]\",\"ip_address\":\"127.0.0.1\",\"user_agent\":\"hookwise-harness/1\"}"
  hookwise:user-session:<sid> string expiring "{\"id\":\"<sid>\",\"user_id\":\"[..]\",\"username\":\"operator\",\"auth_source\":\"local\",\"created_at\":\"[..]\",\"last_seen_at\":\"[..]\",\"ip_address\":\"127.0.0.1\",\"user_agent\":\"hookwise-harness/1\"}"
  ⋮
```

### 476-role-update-missing

Arguments: `PATCH /api/roles/40000000-0000-4000-8000-000000000999`

at effects (lines missing), line 136, length 11593 expected, 12068 got

effects:

```diff
  ⋮
  ## redis
  hookwise:metrics:counter:hookwise_webhooks_received_total:{"config_name": "Alpha uptime", "status": "queued"} string persistent "1"
  hookwise:metrics:counter:hookwise_webhooks_received_total:{"config_name": "Alpha uptime", "status": "unauthorized"} string persistent "1"
- hookwise:rate-limit:cfg-alpha-0000000000000000000000000000000000000000000000000001:[..] string expiring "2"
  hookwise:user-session:<sid> string expiring "{\"id\":\"<sid>\",\"user_id\":\"[..]\",\"username\":\"viewer\",\"auth_source\":\"local\",\"created_at\":\"[..]\",\"last_seen_at\":\"[..]\",\"ip_address\":\"127.0.0.1\",\"user_agent\":\"hookwise-harness/1\"}"
  hookwise:user-session:<sid> string expiring "{\"id\":\"<sid>\",\"user_id\":\"[..]\",\"username\":\"operator\",\"auth_source\":\"local\",\"created_at\":\"[..]\",\"last_seen_at\":\"[..]\",\"ip_address\":\"127.0.0.1\",\"user_agent\":\"hookwise-harness/1\"}"
  hookwise:user-session:<sid> string expiring "{\"id\":\"<sid>\",\"user_id\":\"[..]\",\"username\":\"operator\",\"auth_source\":\"local\",\"created_at\":\"[..]\",\"last_seen_at\":\"[..]\",\"ip_address\":\"127.0.0.1\",\"user_agent\":\"hookwise-harness/1\"}"
  ⋮
```

### 477-role-update-unknown-perm

Arguments: `PATCH /api/roles/40000000-0000-4000-8000-000000000101`

at effects (lines missing), line 136, length 11593 expected, 12068 got

effects:

```diff
  ⋮
  ## redis
  hookwise:metrics:counter:hookwise_webhooks_received_total:{"config_name": "Alpha uptime", "status": "queued"} string persistent "1"
  hookwise:metrics:counter:hookwise_webhooks_received_total:{"config_name": "Alpha uptime", "status": "unauthorized"} string persistent "1"
- hookwise:rate-limit:cfg-alpha-0000000000000000000000000000000000000000000000000001:[..] string expiring "2"
  hookwise:user-session:<sid> string expiring "{\"id\":\"<sid>\",\"user_id\":\"[..]\",\"username\":\"viewer\",\"auth_source\":\"local\",\"created_at\":\"[..]\",\"last_seen_at\":\"[..]\",\"ip_address\":\"127.0.0.1\",\"user_agent\":\"hookwise-harness/1\"}"
  hookwise:user-session:<sid> string expiring "{\"id\":\"<sid>\",\"user_id\":\"[..]\",\"username\":\"operator\",\"auth_source\":\"local\",\"created_at\":\"[..]\",\"last_seen_at\":\"[..]\",\"ip_address\":\"127.0.0.1\",\"user_agent\":\"hookwise-harness/1\"}"
  hookwise:user-session:<sid> string expiring "{\"id\":\"<sid>\",\"user_id\":\"[..]\",\"username\":\"operator\",\"auth_source\":\"local\",\"created_at\":\"[..]\",\"last_seen_at\":\"[..]\",\"ip_address\":\"127.0.0.1\",\"user_agent\":\"hookwise-harness/1\"}"
  ⋮
```

### 478-role-update

Arguments: `PATCH /api/roles/40000000-0000-4000-8000-000000000101`

at effects (lines missing), line 138, length 11653 expected, 12128 got

effects:

```diff
  ⋮
  ## redis
  hookwise:metrics:counter:hookwise_webhooks_received_total:{"config_name": "Alpha uptime", "status": "queued"} string persistent "1"
  hookwise:metrics:counter:hookwise_webhooks_received_total:{"config_name": "Alpha uptime", "status": "unauthorized"} string persistent "1"
- hookwise:rate-limit:cfg-alpha-0000000000000000000000000000000000000000000000000001:[..] string expiring "2"
  hookwise:user-session:<sid> string expiring "{\"id\":\"<sid>\",\"user_id\":\"[..]\",\"username\":\"viewer\",\"auth_source\":\"local\",\"created_at\":\"[..]\",\"last_seen_at\":\"[..]\",\"ip_address\":\"127.0.0.1\",\"user_agent\":\"hookwise-harness/1\"}"
  hookwise:user-session:<sid> string expiring "{\"id\":\"<sid>\",\"user_id\":\"[..]\",\"username\":\"operator\",\"auth_source\":\"local\",\"created_at\":\"[..]\",\"last_seen_at\":\"[..]\",\"ip_address\":\"127.0.0.1\",\"user_agent\":\"hookwise-harness/1\"}"
  hookwise:user-session:<sid> string expiring "{\"id\":\"<sid>\",\"user_id\":\"[..]\",\"username\":\"operator\",\"auth_source\":\"local\",\"created_at\":\"[..]\",\"last_seen_at\":\"[..]\",\"ip_address\":\"127.0.0.1\",\"user_agent\":\"hookwise-harness/1\"}"
  ⋮
```

### 479-role-update-last-manager

Arguments: `PATCH /api/roles/40000000-0000-4000-8000-000000000103`

at effects (lines missing), line 138, length 11653 expected, 12128 got

effects:

```diff
  ⋮
  ## redis
  hookwise:metrics:counter:hookwise_webhooks_received_total:{"config_name": "Alpha uptime", "status": "queued"} string persistent "1"
  hookwise:metrics:counter:hookwise_webhooks_received_total:{"config_name": "Alpha uptime", "status": "unauthorized"} string persistent "1"
- hookwise:rate-limit:cfg-alpha-0000000000000000000000000000000000000000000000000001:[..] string expiring "2"
  hookwise:user-session:<sid> string expiring "{\"id\":\"<sid>\",\"user_id\":\"[..]\",\"username\":\"viewer\",\"auth_source\":\"local\",\"created_at\":\"[..]\",\"last_seen_at\":\"[..]\",\"ip_address\":\"127.0.0.1\",\"user_agent\":\"hookwise-harness/1\"}"
  hookwise:user-session:<sid> string expiring "{\"id\":\"<sid>\",\"user_id\":\"[..]\",\"username\":\"operator\",\"auth_source\":\"local\",\"created_at\":\"[..]\",\"last_seen_at\":\"[..]\",\"ip_address\":\"127.0.0.1\",\"user_agent\":\"hookwise-harness/1\"}"
  hookwise:user-session:<sid> string expiring "{\"id\":\"<sid>\",\"user_id\":\"[..]\",\"username\":\"operator\",\"auth_source\":\"local\",\"created_at\":\"[..]\",\"last_seen_at\":\"[..]\",\"ip_address\":\"127.0.0.1\",\"user_agent\":\"hookwise-harness/1\"}"
  ⋮
```

### 480-role-delete-builtin

Arguments: `DELETE /api/roles/18bc4aac-1a1c-4e81-bfe8-4cfd5431cfe4`

at effects (lines missing), line 138, length 11653 expected, 12128 got

effects:

```diff
  ⋮
  ## redis
  hookwise:metrics:counter:hookwise_webhooks_received_total:{"config_name": "Alpha uptime", "status": "queued"} string persistent "1"
  hookwise:metrics:counter:hookwise_webhooks_received_total:{"config_name": "Alpha uptime", "status": "unauthorized"} string persistent "1"
- hookwise:rate-limit:cfg-alpha-0000000000000000000000000000000000000000000000000001:[..] string expiring "2"
  hookwise:user-session:<sid> string expiring "{\"id\":\"<sid>\",\"user_id\":\"[..]\",\"username\":\"viewer\",\"auth_source\":\"local\",\"created_at\":\"[..]\",\"last_seen_at\":\"[..]\",\"ip_address\":\"127.0.0.1\",\"user_agent\":\"hookwise-harness/1\"}"
  hookwise:user-session:<sid> string expiring "{\"id\":\"<sid>\",\"user_id\":\"[..]\",\"username\":\"operator\",\"auth_source\":\"local\",\"created_at\":\"[..]\",\"last_seen_at\":\"[..]\",\"ip_address\":\"127.0.0.1\",\"user_agent\":\"hookwise-harness/1\"}"
  hookwise:user-session:<sid> string expiring "{\"id\":\"<sid>\",\"user_id\":\"[..]\",\"username\":\"operator\",\"auth_source\":\"local\",\"created_at\":\"[..]\",\"last_seen_at\":\"[..]\",\"ip_address\":\"127.0.0.1\",\"user_agent\":\"hookwise-harness/1\"}"
  ⋮
```

### 481-role-delete-held

Arguments: `DELETE /api/roles/40000000-0000-4000-8000-000000000102`

at effects (lines missing), line 137, length 11651 expected, 12126 got

effects:

```diff
  ⋮
  ## redis
  hookwise:metrics:counter:hookwise_webhooks_received_total:{"config_name": "Alpha uptime", "status": "queued"} string persistent "1"
  hookwise:metrics:counter:hookwise_webhooks_received_total:{"config_name": "Alpha uptime", "status": "unauthorized"} string persistent "1"
- hookwise:rate-limit:cfg-alpha-0000000000000000000000000000000000000000000000000001:[..] string expiring "2"
  hookwise:user-session:<sid> string expiring "{\"id\":\"<sid>\",\"user_id\":\"[..]\",\"username\":\"viewer\",\"auth_source\":\"local\",\"created_at\":\"[..]\",\"last_seen_at\":\"[..]\",\"ip_address\":\"127.0.0.1\",\"user_agent\":\"hookwise-harness/1\"}"
  hookwise:user-session:<sid> string expiring "{\"id\":\"<sid>\",\"user_id\":\"[..]\",\"username\":\"operator\",\"auth_source\":\"local\",\"created_at\":\"[..]\",\"last_seen_at\":\"[..]\",\"ip_address\":\"127.0.0.1\",\"user_agent\":\"hookwise-harness/1\"}"
  hookwise:user-session:<sid> string expiring "{\"id\":\"<sid>\",\"user_id\":\"[..]\",\"username\":\"operator\",\"auth_source\":\"local\",\"created_at\":\"[..]\",\"last_seen_at\":\"[..]\",\"ip_address\":\"127.0.0.1\",\"user_agent\":\"hookwise-harness/1\"}"
  ⋮
```

### 482-role-delete

Arguments: `DELETE /api/roles/40000000-0000-4000-8000-000000000101`

at effects (lines missing), line 135, length 11626 expected, 12101 got

effects:

```diff
  ⋮
  ## redis
  hookwise:metrics:counter:hookwise_webhooks_received_total:{"config_name": "Alpha uptime", "status": "queued"} string persistent "1"
  hookwise:metrics:counter:hookwise_webhooks_received_total:{"config_name": "Alpha uptime", "status": "unauthorized"} string persistent "1"
- hookwise:rate-limit:cfg-alpha-0000000000000000000000000000000000000000000000000001:[..] string expiring "2"
  hookwise:user-session:<sid> string expiring "{\"id\":\"<sid>\",\"user_id\":\"[..]\",\"username\":\"viewer\",\"auth_source\":\"local\",\"created_at\":\"[..]\",\"last_seen_at\":\"[..]\",\"ip_address\":\"127.0.0.1\",\"user_agent\":\"hookwise-harness/1\"}"
  hookwise:user-session:<sid> string expiring "{\"id\":\"<sid>\",\"user_id\":\"[..]\",\"username\":\"operator\",\"auth_source\":\"local\",\"created_at\":\"[..]\",\"last_seen_at\":\"[..]\",\"ip_address\":\"127.0.0.1\",\"user_agent\":\"hookwise-harness/1\"}"
  hookwise:user-session:<sid> string expiring "{\"id\":\"<sid>\",\"user_id\":\"[..]\",\"username\":\"operator\",\"auth_source\":\"local\",\"created_at\":\"[..]\",\"last_seen_at\":\"[..]\",\"ip_address\":\"127.0.0.1\",\"user_agent\":\"hookwise-harness/1\"}"
  ⋮
```

### 483-role-delete-missing

Arguments: `DELETE /api/roles/40000000-0000-4000-8000-000000000999`

at effects (lines missing), line 135, length 11626 expected, 12101 got

effects:

```diff
  ⋮
  ## redis
  hookwise:metrics:counter:hookwise_webhooks_received_total:{"config_name": "Alpha uptime", "status": "queued"} string persistent "1"
  hookwise:metrics:counter:hookwise_webhooks_received_total:{"config_name": "Alpha uptime", "status": "unauthorized"} string persistent "1"
- hookwise:rate-limit:cfg-alpha-0000000000000000000000000000000000000000000000000001:[..] string expiring "2"
  hookwise:user-session:<sid> string expiring "{\"id\":\"<sid>\",\"user_id\":\"[..]\",\"username\":\"viewer\",\"auth_source\":\"local\",\"created_at\":\"[..]\",\"last_seen_at\":\"[..]\",\"ip_address\":\"127.0.0.1\",\"user_agent\":\"hookwise-harness/1\"}"
  hookwise:user-session:<sid> string expiring "{\"id\":\"<sid>\",\"user_id\":\"[..]\",\"username\":\"operator\",\"auth_source\":\"local\",\"created_at\":\"[..]\",\"last_seen_at\":\"[..]\",\"ip_address\":\"127.0.0.1\",\"user_agent\":\"hookwise-harness/1\"}"
  hookwise:user-session:<sid> string expiring "{\"id\":\"<sid>\",\"user_id\":\"[..]\",\"username\":\"operator\",\"auth_source\":\"local\",\"created_at\":\"[..]\",\"last_seen_at\":\"[..]\",\"ip_address\":\"127.0.0.1\",\"user_agent\":\"hookwise-harness/1\"}"
  ⋮
```

### 484-roles-list-after

Arguments: `GET /api/roles`

at effects (lines missing), line 135, length 11626 expected, 12101 got

effects:

```diff
  ⋮
  ## redis
  hookwise:metrics:counter:hookwise_webhooks_received_total:{"config_name": "Alpha uptime", "status": "queued"} string persistent "1"
  hookwise:metrics:counter:hookwise_webhooks_received_total:{"config_name": "Alpha uptime", "status": "unauthorized"} string persistent "1"
- hookwise:rate-limit:cfg-alpha-0000000000000000000000000000000000000000000000000001:[..] string expiring "2"
  hookwise:user-session:<sid> string expiring "{\"id\":\"<sid>\",\"user_id\":\"[..]\",\"username\":\"viewer\",\"auth_source\":\"local\",\"created_at\":\"[..]\",\"last_seen_at\":\"[..]\",\"ip_address\":\"127.0.0.1\",\"user_agent\":\"hookwise-harness/1\"}"
  hookwise:user-session:<sid> string expiring "{\"id\":\"<sid>\",\"user_id\":\"[..]\",\"username\":\"operator\",\"auth_source\":\"local\",\"created_at\":\"[..]\",\"last_seen_at\":\"[..]\",\"ip_address\":\"127.0.0.1\",\"user_agent\":\"hookwise-harness/1\"}"
  hookwise:user-session:<sid> string expiring "{\"id\":\"<sid>\",\"user_id\":\"[..]\",\"username\":\"operator\",\"auth_source\":\"local\",\"created_at\":\"[..]\",\"last_seen_at\":\"[..]\",\"ip_address\":\"127.0.0.1\",\"user_agent\":\"hookwise-harness/1\"}"
  ⋮
```

### 485-entra-settings-missing

Arguments: `POST /api/entra/settings`

at effects (lines missing), line 135, length 11626 expected, 12101 got

effects:

```diff
  ⋮
  ## redis
  hookwise:metrics:counter:hookwise_webhooks_received_total:{"config_name": "Alpha uptime", "status": "queued"} string persistent "1"
  hookwise:metrics:counter:hookwise_webhooks_received_total:{"config_name": "Alpha uptime", "status": "unauthorized"} string persistent "1"
- hookwise:rate-limit:cfg-alpha-0000000000000000000000000000000000000000000000000001:[..] string expiring "2"
  hookwise:user-session:<sid> string expiring "{\"id\":\"<sid>\",\"user_id\":\"[..]\",\"username\":\"viewer\",\"auth_source\":\"local\",\"created_at\":\"[..]\",\"last_seen_at\":\"[..]\",\"ip_address\":\"127.0.0.1\",\"user_agent\":\"hookwise-harness/1\"}"
  hookwise:user-session:<sid> string expiring "{\"id\":\"<sid>\",\"user_id\":\"[..]\",\"username\":\"operator\",\"auth_source\":\"local\",\"created_at\":\"[..]\",\"last_seen_at\":\"[..]\",\"ip_address\":\"127.0.0.1\",\"user_agent\":\"hookwise-harness/1\"}"
  hookwise:user-session:<sid> string expiring "{\"id\":\"<sid>\",\"user_id\":\"[..]\",\"username\":\"operator\",\"auth_source\":\"local\",\"created_at\":\"[..]\",\"last_seen_at\":\"[..]\",\"ip_address\":\"127.0.0.1\",\"user_agent\":\"hookwise-harness/1\"}"
  ⋮
```

### 486-entra-settings-same

Arguments: `POST /api/entra/settings`

at effects (lines missing), line 135, length 11626 expected, 12101 got

effects:

```diff
  ⋮
  ## redis
  hookwise:metrics:counter:hookwise_webhooks_received_total:{"config_name": "Alpha uptime", "status": "queued"} string persistent "1"
  hookwise:metrics:counter:hookwise_webhooks_received_total:{"config_name": "Alpha uptime", "status": "unauthorized"} string persistent "1"
- hookwise:rate-limit:cfg-alpha-0000000000000000000000000000000000000000000000000001:[..] string expiring "2"
  hookwise:user-session:<sid> string expiring "{\"id\":\"<sid>\",\"user_id\":\"[..]\",\"username\":\"viewer\",\"auth_source\":\"local\",\"created_at\":\"[..]\",\"last_seen_at\":\"[..]\",\"ip_address\":\"127.0.0.1\",\"user_agent\":\"hookwise-harness/1\"}"
  hookwise:user-session:<sid> string expiring "{\"id\":\"<sid>\",\"user_id\":\"[..]\",\"username\":\"operator\",\"auth_source\":\"local\",\"created_at\":\"[..]\",\"last_seen_at\":\"[..]\",\"ip_address\":\"127.0.0.1\",\"user_agent\":\"hookwise-harness/1\"}"
  hookwise:user-session:<sid> string expiring "{\"id\":\"<sid>\",\"user_id\":\"[..]\",\"username\":\"operator\",\"auth_source\":\"local\",\"created_at\":\"[..]\",\"last_seen_at\":\"[..]\",\"ip_address\":\"127.0.0.1\",\"user_agent\":\"hookwise-harness/1\"}"
  ⋮
```

### 487-entra-settings

Arguments: `POST /api/entra/settings`

at effects (lines missing), line 136, length 11928 expected, 12403 got

effects:

```diff
  ⋮
  ## redis
  hookwise:metrics:counter:hookwise_webhooks_received_total:{"config_name": "Alpha uptime", "status": "queued"} string persistent "1"
  hookwise:metrics:counter:hookwise_webhooks_received_total:{"config_name": "Alpha uptime", "status": "unauthorized"} string persistent "1"
- hookwise:rate-limit:cfg-alpha-0000000000000000000000000000000000000000000000000001:[..] string expiring "2"
  hookwise:user-session:<sid> string expiring "{\"id\":\"<sid>\",\"user_id\":\"[..]\",\"username\":\"viewer\",\"auth_source\":\"local\",\"created_at\":\"[..]\",\"last_seen_at\":\"[..]\",\"ip_address\":\"127.0.0.1\",\"user_agent\":\"hookwise-harness/1\"}"
  hookwise:user-session:<sid> string expiring "{\"id\":\"<sid>\",\"user_id\":\"[..]\",\"username\":\"operator\",\"auth_source\":\"local\",\"created_at\":\"[..]\",\"last_seen_at\":\"[..]\",\"ip_address\":\"127.0.0.1\",\"user_agent\":\"hookwise-harness/1\"}"
  hookwise:user-session:<sid> string expiring "{\"id\":\"<sid>\",\"user_id\":\"[..]\",\"username\":\"operator\",\"auth_source\":\"local\",\"created_at\":\"[..]\",\"last_seen_at\":\"[..]\",\"ip_address\":\"127.0.0.1\",\"user_agent\":\"hookwise-harness/1\"}"
  ⋮
```

### 488-identity-after-settings

Arguments: `GET /settings/identity`

at effects (lines missing), line 136, length 11928 expected, 12403 got

effects:

```diff
  ⋮
  ## redis
  hookwise:metrics:counter:hookwise_webhooks_received_total:{"config_name": "Alpha uptime", "status": "queued"} string persistent "1"
  hookwise:metrics:counter:hookwise_webhooks_received_total:{"config_name": "Alpha uptime", "status": "unauthorized"} string persistent "1"
- hookwise:rate-limit:cfg-alpha-0000000000000000000000000000000000000000000000000001:[..] string expiring "2"
  hookwise:user-session:<sid> string expiring "{\"id\":\"<sid>\",\"user_id\":\"[..]\",\"username\":\"viewer\",\"auth_source\":\"local\",\"created_at\":\"[..]\",\"last_seen_at\":\"[..]\",\"ip_address\":\"127.0.0.1\",\"user_agent\":\"hookwise-harness/1\"}"
  hookwise:user-session:<sid> string expiring "{\"id\":\"<sid>\",\"user_id\":\"[..]\",\"username\":\"operator\",\"auth_source\":\"local\",\"created_at\":\"[..]\",\"last_seen_at\":\"[..]\",\"ip_address\":\"127.0.0.1\",\"user_agent\":\"hookwise-harness/1\"}"
  hookwise:user-session:<sid> string expiring "{\"id\":\"<sid>\",\"user_id\":\"[..]\",\"username\":\"operator\",\"auth_source\":\"local\",\"created_at\":\"[..]\",\"last_seen_at\":\"[..]\",\"ip_address\":\"127.0.0.1\",\"user_agent\":\"hookwise-harness/1\"}"
  ⋮
```

### 489-entra-settings-operator-denied

Arguments: `POST /api/entra/settings`

at effects (lines missing), line 137, length 12015 expected, 12490 got

effects:

```diff
  ⋮
  ## redis
  hookwise:metrics:counter:hookwise_webhooks_received_total:{"config_name": "Alpha uptime", "status": "queued"} string persistent "1"
  hookwise:metrics:counter:hookwise_webhooks_received_total:{"config_name": "Alpha uptime", "status": "unauthorized"} string persistent "1"
- hookwise:rate-limit:cfg-alpha-0000000000000000000000000000000000000000000000000001:[..] string expiring "2"
  hookwise:user-session:<sid> string expiring "{\"id\":\"<sid>\",\"user_id\":\"[..]\",\"username\":\"viewer\",\"auth_source\":\"local\",\"created_at\":\"[..]\",\"last_seen_at\":\"[..]\",\"ip_address\":\"127.0.0.1\",\"user_agent\":\"hookwise-harness/1\"}"
  hookwise:user-session:<sid> string expiring "{\"id\":\"<sid>\",\"user_id\":\"[..]\",\"username\":\"operator\",\"auth_source\":\"local\",\"created_at\":\"[..]\",\"last_seen_at\":\"[..]\",\"ip_address\":\"127.0.0.1\",\"user_agent\":\"hookwise-harness/1\"}"
  hookwise:user-session:<sid> string expiring "{\"id\":\"<sid>\",\"user_id\":\"[..]\",\"username\":\"operator\",\"auth_source\":\"local\",\"created_at\":\"[..]\",\"last_seen_at\":\"[..]\",\"ip_address\":\"127.0.0.1\",\"user_agent\":\"hookwise-harness/1\"}"
  ⋮
```

### 490-delete-self

Arguments: `DELETE /api/users/b80d610c-9d3d-4c66-b2fb-7ba28b7f088c`

at effects (lines missing), line 137, length 12015 expected, 12490 got

effects:

```diff
  ⋮
  ## redis
  hookwise:metrics:counter:hookwise_webhooks_received_total:{"config_name": "Alpha uptime", "status": "queued"} string persistent "1"
  hookwise:metrics:counter:hookwise_webhooks_received_total:{"config_name": "Alpha uptime", "status": "unauthorized"} string persistent "1"
- hookwise:rate-limit:cfg-alpha-0000000000000000000000000000000000000000000000000001:[..] string expiring "2"
  hookwise:user-session:<sid> string expiring "{\"id\":\"<sid>\",\"user_id\":\"[..]\",\"username\":\"viewer\",\"auth_source\":\"local\",\"created_at\":\"[..]\",\"last_seen_at\":\"[..]\",\"ip_address\":\"127.0.0.1\",\"user_agent\":\"hookwise-harness/1\"}"
  hookwise:user-session:<sid> string expiring "{\"id\":\"<sid>\",\"user_id\":\"[..]\",\"username\":\"operator\",\"auth_source\":\"local\",\"created_at\":\"[..]\",\"last_seen_at\":\"[..]\",\"ip_address\":\"127.0.0.1\",\"user_agent\":\"hookwise-harness/1\"}"
  hookwise:user-session:<sid> string expiring "{\"id\":\"<sid>\",\"user_id\":\"[..]\",\"username\":\"operator\",\"auth_source\":\"local\",\"created_at\":\"[..]\",\"last_seen_at\":\"[..]\",\"ip_address\":\"127.0.0.1\",\"user_agent\":\"hookwise-harness/1\"}"
  ⋮
```

### 491-delete-missing

Arguments: `DELETE /api/users/40000000-0000-4000-8000-000000000999`

at effects (lines missing), line 137, length 12015 expected, 12490 got

effects:

```diff
  ⋮
  ## redis
  hookwise:metrics:counter:hookwise_webhooks_received_total:{"config_name": "Alpha uptime", "status": "queued"} string persistent "1"
  hookwise:metrics:counter:hookwise_webhooks_received_total:{"config_name": "Alpha uptime", "status": "unauthorized"} string persistent "1"
- hookwise:rate-limit:cfg-alpha-0000000000000000000000000000000000000000000000000001:[..] string expiring "2"
  hookwise:user-session:<sid> string expiring "{\"id\":\"<sid>\",\"user_id\":\"[..]\",\"username\":\"viewer\",\"auth_source\":\"local\",\"created_at\":\"[..]\",\"last_seen_at\":\"[..]\",\"ip_address\":\"127.0.0.1\",\"user_agent\":\"hookwise-harness/1\"}"
  hookwise:user-session:<sid> string expiring "{\"id\":\"<sid>\",\"user_id\":\"[..]\",\"username\":\"operator\",\"auth_source\":\"local\",\"created_at\":\"[..]\",\"last_seen_at\":\"[..]\",\"ip_address\":\"127.0.0.1\",\"user_agent\":\"hookwise-harness/1\"}"
  hookwise:user-session:<sid> string expiring "{\"id\":\"<sid>\",\"user_id\":\"[..]\",\"username\":\"operator\",\"auth_source\":\"local\",\"created_at\":\"[..]\",\"last_seen_at\":\"[..]\",\"ip_address\":\"127.0.0.1\",\"user_agent\":\"hookwise-harness/1\"}"
  ⋮
```

### 492-delete

Arguments: `DELETE /api/users/40000000-0000-4000-8000-000000000004`

at effects (lines missing), line 137, length 11952 expected, 12441 got

effects:

```diff
  ⋮
  ## redis
  hookwise:metrics:counter:hookwise_webhooks_received_total:{"config_name": "Alpha uptime", "status": "queued"} string persistent "1"
  hookwise:metrics:counter:hookwise_webhooks_received_total:{"config_name": "Alpha uptime", "status": "unauthorized"} string persistent "1"
- hookwise:rate-limit:cfg-alpha-0000000000000000000000000000000000000000000000000001:[..] string expiring "2"
  hookwise:user-session:<sid> string expiring "{\"id\":\"<sid>\",\"user_id\":\"[..]\",\"username\":\"viewer\",\"auth_source\":\"local\",\"created_at\":\"[..]\",\"last_seen_at\":\"[..]\",\"ip_address\":\"127.0.0.1\",\"user_agent\":\"hookwise-harness/1\"}"
  hookwise:user-session:<sid> string expiring "{\"id\":\"<sid>\",\"user_id\":\"[..]\",\"username\":\"operator\",\"auth_source\":\"local\",\"created_at\":\"[..]\",\"last_seen_at\":\"[..]\",\"ip_address\":\"127.0.0.1\",\"user_agent\":\"hookwise-harness/1\"}"
  hookwise:user-session:<sid> string expiring "{\"id\":\"<sid>\",\"user_id\":\"[..]\",\"username\":\"operator\",\"auth_source\":\"local\",\"created_at\":\"[..]\",\"last_seen_at\":\"[..]\",\"ip_address\":\"127.0.0.1\",\"user_agent\":\"hookwise-harness/1\"}"
  ⋮
```

### 493-disable

Arguments: `PATCH /api/users/40000000-0000-4000-8000-000000000003`

at effects (lines missing), line 138, length 12129 expected, 12633 got

effects:

```diff
  ⋮
  ## redis
  hookwise:metrics:counter:hookwise_webhooks_received_total:{"config_name": "Alpha uptime", "status": "queued"} string persistent "1"
  hookwise:metrics:counter:hookwise_webhooks_received_total:{"config_name": "Alpha uptime", "status": "unauthorized"} string persistent "1"
- hookwise:rate-limit:cfg-alpha-0000000000000000000000000000000000000000000000000001:[..] string expiring "2"
  hookwise:user-session:<sid> string expiring "{\"id\":\"<sid>\",\"user_id\":\"[..]\",\"username\":\"viewer\",\"auth_source\":\"local\",\"created_at\":\"[..]\",\"last_seen_at\":\"[..]\",\"ip_address\":\"127.0.0.1\",\"user_agent\":\"hookwise-harness/1\"}"
  hookwise:user-session:<sid> string expiring "{\"id\":\"<sid>\",\"user_id\":\"[..]\",\"username\":\"operator\",\"auth_source\":\"local\",\"created_at\":\"[..]\",\"last_seen_at\":\"[..]\",\"ip_address\":\"127.0.0.1\",\"user_agent\":\"hookwise-harness/1\"}"
  hookwise:user-session:<sid> string expiring "{\"id\":\"<sid>\",\"user_id\":\"[..]\",\"username\":\"operator\",\"auth_source\":\"local\",\"created_at\":\"[..]\",\"last_seen_at\":\"[..]\",\"ip_address\":\"127.0.0.1\",\"user_agent\":\"hookwise-harness/1\"}"
  ⋮
```

### 494-patch-disabled-again

Arguments: `PATCH /api/users/40000000-0000-4000-8000-000000000003`

at effects (lines missing), line 139, length 12186 expected, 12690 got

effects:

```diff
  ⋮
  ## redis
  hookwise:metrics:counter:hookwise_webhooks_received_total:{"config_name": "Alpha uptime", "status": "queued"} string persistent "1"
  hookwise:metrics:counter:hookwise_webhooks_received_total:{"config_name": "Alpha uptime", "status": "unauthorized"} string persistent "1"
- hookwise:rate-limit:cfg-alpha-0000000000000000000000000000000000000000000000000001:[..] string expiring "2"
  hookwise:user-session:<sid> string expiring "{\"id\":\"<sid>\",\"user_id\":\"[..]\",\"username\":\"viewer\",\"auth_source\":\"local\",\"created_at\":\"[..]\",\"last_seen_at\":\"[..]\",\"ip_address\":\"127.0.0.1\",\"user_agent\":\"hookwise-harness/1\"}"
  hookwise:user-session:<sid> string expiring "{\"id\":\"<sid>\",\"user_id\":\"[..]\",\"username\":\"operator\",\"auth_source\":\"local\",\"created_at\":\"[..]\",\"last_seen_at\":\"[..]\",\"ip_address\":\"127.0.0.1\",\"user_agent\":\"hookwise-harness/1\"}"
  hookwise:user-session:<sid> string expiring "{\"id\":\"<sid>\",\"user_id\":\"[..]\",\"username\":\"operator\",\"auth_source\":\"local\",\"created_at\":\"[..]\",\"last_seen_at\":\"[..]\",\"ip_address\":\"127.0.0.1\",\"user_agent\":\"hookwise-harness/1\"}"
  ⋮
```

### 495-delete-viewer-denied

Arguments: `DELETE /api/users/40000000-0000-4000-8000-000000000003`

at effects (lines missing), line 140, length 12267 expected, 12771 got

effects:

```diff
  ⋮
  ## redis
  hookwise:metrics:counter:hookwise_webhooks_received_total:{"config_name": "Alpha uptime", "status": "queued"} string persistent "1"
  hookwise:metrics:counter:hookwise_webhooks_received_total:{"config_name": "Alpha uptime", "status": "unauthorized"} string persistent "1"
- hookwise:rate-limit:cfg-alpha-0000000000000000000000000000000000000000000000000001:[..] string expiring "2"
  hookwise:user-session:<sid> string expiring "{\"id\":\"<sid>\",\"user_id\":\"[..]\",\"username\":\"viewer\",\"auth_source\":\"local\",\"created_at\":\"[..]\",\"last_seen_at\":\"[..]\",\"ip_address\":\"127.0.0.1\",\"user_agent\":\"hookwise-harness/1\"}"
  hookwise:user-session:<sid> string expiring "{\"id\":\"<sid>\",\"user_id\":\"[..]\",\"username\":\"operator\",\"auth_source\":\"local\",\"created_at\":\"[..]\",\"last_seen_at\":\"[..]\",\"ip_address\":\"127.0.0.1\",\"user_agent\":\"hookwise-harness/1\"}"
  hookwise:user-session:<sid> string expiring "{\"id\":\"<sid>\",\"user_id\":\"[..]\",\"username\":\"operator\",\"auth_source\":\"local\",\"created_at\":\"[..]\",\"last_seen_at\":\"[..]\",\"ip_address\":\"127.0.0.1\",\"user_agent\":\"hookwise-harness/1\"}"
  ⋮
```

### 496-users-list-final

Arguments: `GET /api/users`

at effects (lines missing), line 140, length 12267 expected, 12771 got

effects:

```diff
  ⋮
  ## redis
  hookwise:metrics:counter:hookwise_webhooks_received_total:{"config_name": "Alpha uptime", "status": "queued"} string persistent "1"
  hookwise:metrics:counter:hookwise_webhooks_received_total:{"config_name": "Alpha uptime", "status": "unauthorized"} string persistent "1"
- hookwise:rate-limit:cfg-alpha-0000000000000000000000000000000000000000000000000001:[..] string expiring "2"
  hookwise:user-session:<sid> string expiring "{\"id\":\"<sid>\",\"user_id\":\"[..]\",\"username\":\"viewer\",\"auth_source\":\"local\",\"created_at\":\"[..]\",\"last_seen_at\":\"[..]\",\"ip_address\":\"127.0.0.1\",\"user_agent\":\"hookwise-harness/1\"}"
  hookwise:user-session:<sid> string expiring "{\"id\":\"<sid>\",\"user_id\":\"[..]\",\"username\":\"operator\",\"auth_source\":\"local\",\"created_at\":\"[..]\",\"last_seen_at\":\"[..]\",\"ip_address\":\"127.0.0.1\",\"user_agent\":\"hookwise-harness/1\"}"
  hookwise:user-session:<sid> string expiring "{\"id\":\"<sid>\",\"user_id\":\"[..]\",\"username\":\"operator\",\"auth_source\":\"local\",\"created_at\":\"[..]\",\"last_seen_at\":\"[..]\",\"ip_address\":\"127.0.0.1\",\"user_agent\":\"hookwise-harness/1\"}"
  ⋮
```

### 990-logout-viewer

Arguments: `POST /logout`

at effects (lines missing), line 141, length 12066 expected, 12570 got

effects:

```diff
  ⋮
  ## redis
  hookwise:metrics:counter:hookwise_webhooks_received_total:{"config_name": "Alpha uptime", "status": "queued"} string persistent "1"
  hookwise:metrics:counter:hookwise_webhooks_received_total:{"config_name": "Alpha uptime", "status": "unauthorized"} string persistent "1"
- hookwise:rate-limit:cfg-alpha-0000000000000000000000000000000000000000000000000001:[..] string expiring "2"
  hookwise:revoked-session:<sid> string expiring "1"
  hookwise:user-session:<sid> string expiring "{\"id\":\"<sid>\",\"user_id\":\"[..]\",\"username\":\"operator\",\"auth_source\":\"local\",\"created_at\":\"[..]\",\"last_seen_at\":\"[..]\",\"ip_address\":\"127.0.0.1\",\"user_agent\":\"hookwise-harness/1\"}"
  hookwise:user-session:<sid> string expiring "{\"id\":\"<sid>\",\"user_id\":\"[..]\",\"username\":\"operator\",\"auth_source\":\"local\",\"created_at\":\"[..]\",\"last_seen_at\":\"[..]\",\"ip_address\":\"127.0.0.1\",\"user_agent\":\"hookwise-harness/1\"}"
  ⋮
```

### 991-after-logout-viewer

Arguments: `GET /api/stats`

at effects (lines missing), line 141, length 12066 expected, 12570 got

effects:

```diff
  ⋮
  ## redis
  hookwise:metrics:counter:hookwise_webhooks_received_total:{"config_name": "Alpha uptime", "status": "queued"} string persistent "1"
  hookwise:metrics:counter:hookwise_webhooks_received_total:{"config_name": "Alpha uptime", "status": "unauthorized"} string persistent "1"
- hookwise:rate-limit:cfg-alpha-0000000000000000000000000000000000000000000000000001:[..] string expiring "2"
  hookwise:revoked-session:<sid> string expiring "1"
  hookwise:user-session:<sid> string expiring "{\"id\":\"<sid>\",\"user_id\":\"[..]\",\"username\":\"operator\",\"auth_source\":\"local\",\"created_at\":\"[..]\",\"last_seen_at\":\"[..]\",\"ip_address\":\"127.0.0.1\",\"user_agent\":\"hookwise-harness/1\"}"
  hookwise:user-session:<sid> string expiring "{\"id\":\"<sid>\",\"user_id\":\"[..]\",\"username\":\"operator\",\"auth_source\":\"local\",\"created_at\":\"[..]\",\"last_seen_at\":\"[..]\",\"ip_address\":\"127.0.0.1\",\"user_agent\":\"hookwise-harness/1\"}"
  ⋮
```
