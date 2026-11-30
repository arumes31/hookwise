# App replay

Build: `rust/app/target/debug/run-original`

Passed: 10/62

Fallback rate: 45.2% (28/62 cases answered by the original)

## Distinct differences

| Cases | Id | Where | Kind |
| ---: | --- | --- | --- |
| 52 | `6d7a78c6` | `effects` | text |

## Failing cases

### 030-ingest-no-auth

Arguments: `POST /w/cfg-alpha-0000000000000000000000000000000000000000000000000001`

at effects, line 75, column 314, char 3792: expected "…en\t\\N\t<ts>\t\\N\t{\"⟨H⟩ost\": \"127.0.0.1…", got "…en\t\\N\t<ts>\t\\N\t{\"⟨C⟩ontent-Type\": \"a…"

effects:

```diff
  ⋮
  cfg-alpha-0000000000000000000000000000000000000000000000000001	Alpha uptime	fernet(alpha-bearer-token-0001)	ACME	Service Board	New	\N	\N	\N	Priority 3	heartbeat.status	0	1	\N	\N	\N	\N	\N	\N	<ts>	\N	True	False	\N	\N	False	1	\N	False	True	False	OK	\N	\N	\N	\N	False	24	\N	\N	\N	60	True	5	1	300	False	\N	\N	60	\N	False	\N	\N	\N	True	True
  cfg-bravo-0000000000000000000000000000000000000000000000000002	Bravo backups	fernet(bravo-bearer-token-0002)	\N	\N	\N	\N	\N	\N	\N	heartbeat.status	0	1	\N	\N	[{"path": "$.monitor.name", "regex": "^db-(?=prod)", "overrides": {"priority": "Priority 1"}, "stop_processing": true}]	\N	10.0.0.0/8	\N	<ts>	\N	True	False	\N	\N	False	2	\N	False	True	False	OK	\N	\N	\N	\N	False	24	\N	\N	\N	60	True	5	1	300	False	\N	\N	60	\N	False	\N	\N	\N	True	True
  ## table webhook_log
- <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"rejected_body_sha256": "cb755fc252d5f15a58e660e781a8099fa5e0f3d84fba9d0f0356f6020a2cdf99", "rejected_body_bytes": 28, "preview": "{\"heartbeat\": {\"status\": 0}}", "preview_truncated": false}	failed	Missing Bearer Token	\N	<ts>	\N	{"Host": "127.0.0.1:[..]", "Connection": "close", "Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Content-Length": "28"}	\N	0.0	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	<ts>	\N	request_rejected	\N	\N	\N	\N	\N
+ <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"rejected_body_sha256": "cb755fc252d5f15a58e660e781a8099fa5e0f3d84fba9d0f0356f6020a2cdf99", "rejected_body_bytes": 28, "preview": "{\"heartbeat\": {\"status\": 0}}", "preview_truncated": false}	failed	Missing Bearer Token	\N	<ts>	\N	{"Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Accept": "*/*", "Host": "127.0.0.1:43639", "Content-Length": "28"}	\N	0.0	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	<ts>	\N	request_rejected	\N	\N	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	req-0000	{"heartbeat": {"status": 0}, "monitor": {"name": "web-0"}, "msg": "\u00dcn\u00efc\u00f8d\u00e9 \u2713"}	processed	\N	1000	<ts>	create	{"Content-Type": "application/json"}	\N	\N	203.0.113.7	0	\N	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	req-0001	{"heartbeat": {"status": 1}, "monitor": {"name": "web-1"}, "msg": "\u00dcn\u00efc\u00f8d\u00e9 \u2713"}	failed	\N	\N	<ts>	\N	{"Content-Type": "application/json"}	\N	\N	203.0.113.7	0	\N	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	req-0002	{"heartbeat": {"status": 0}, "monitor": {"name": "web-2"}, "msg": "\u00dcn\u00efc\u00f8d\u00e9 \u2713"}	dlq	\N	\N	<ts>	\N	{"Content-Type": "application/json"}	\N	\N	203.0.113.7	0	\N	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
  ⋮
```

### 031-ingest-bearer

Arguments: `POST /w/cfg-alpha-0000000000000000000000000000000000000000000000000001`

at effects, line 14, column 237, char 763: expected "….1\",\"headers\":{\"⟨H⟩ost\":\"127.0.0.1:", got "….1\",\"headers\":{\"⟨C⟩ontent-Type\":\"ap…"

effects:

```diff
  ⋮
  ## table customer_webhook
  ## table customer_webhook_delivery
  ## table delivery_outbox
- <uuid>	<uuid>	hookwise.process_webhook	{"config_id":"cfg-alpha-0000000000000000000000000000000000000000000000000001","data":{"heartbeat":{"status":0},"monitor":{"name":"web-1"}},"request_id":"<uuid>","source_ip":"127.0.0.1","headers":{"Host":"127.0.0.1:[..]","Connection":"close","Content-Type":"application/json","User-Agent":"hookwise-harness/1","Content-Length":"58"},"log_id":"<uuid>"}	dispatched	1	\N	<ts>	<ts>
+ <uuid>	<uuid>	hookwise.process_webhook	{"config_id":"cfg-alpha-0000000000000000000000000000000000000000000000000001","data":{"heartbeat":{"status":0},"monitor":{"name":"web-1"}},"request_id":"<uuid>","source_ip":"127.0.0.1","headers":{"Content-Type":"application/json","User-Agent":"hookwise-harness/1","Accept":"*/*","Host":"127.0.0.1:43639","Content-Length":"58"},"log_id":"<uuid>"}	dispatched	1	\N	<ts>	<ts>
  ## table endpoint_tag
  ## table endpoint_tag_association
  ## table event_annotation
  ⋮
  cfg-alpha-0000000000000000000000000000000000000000000000000001	Alpha uptime	fernet(alpha-bearer-token-0001)	ACME	Service Board	New	\N	\N	\N	Priority 3	heartbeat.status	0	1	\N	\N	\N	\N	\N	\N	<ts>	\N	True	False	\N	\N	False	1	\N	False	True	False	OK	\N	\N	\N	\N	False	24	\N	\N	\N	60	True	5	1	300	False	\N	\N	60	\N	False	\N	\N	\N	True	True
  cfg-bravo-0000000000000000000000000000000000000000000000000002	Bravo backups	fernet(bravo-bearer-token-0002)	\N	\N	\N	\N	\N	\N	\N	heartbeat.status	0	1	\N	\N	[{"path": "$.monitor.name", "regex": "^db-(?=prod)", "overrides": {"priority": "Priority 1"}, "stop_processing": true}]	\N	10.0.0.0/8	\N	<ts>	\N	True	False	\N	\N	False	2	\N	False	True	False	OK	\N	\N	\N	\N	False	24	\N	\N	\N	60	True	5	1	300	False	\N	\N	60	\N	False	\N	\N	\N	True	True
  ## table webhook_log
- <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}	queued	\N	\N	<ts>	\N	{"Host": "127.0.0.1:[..]", "Connection": "close", "Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Content-Length": "58"}	\N	\N	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
- <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"rejected_body_sha256": "cb755fc252d5f15a58e660e781a8099fa5e0f3d84fba9d0f0356f6020a2cdf99", "rejected_body_bytes": 28, "preview": "{\"heartbeat\": {\"status\": 0}}", "preview_truncated": false}	failed	Missing Bearer Token	\N	<ts>	\N	{"Host": "127.0.0.1:[..]", "Connection": "close", "Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Content-Length": "28"}	\N	0.0	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	<ts>	\N	request_rejected	\N	\N	\N	\N	\N
+ <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}	queued	\N	\N	<ts>	\N	{"Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Accept": "*/*", "Host": "127.0.0.1:43639", "Content-Length": "58"}	\N	\N	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
+ <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"rejected_body_sha256": "cb755fc252d5f15a58e660e781a8099fa5e0f3d84fba9d0f0356f6020a2cdf99", "rejected_body_bytes": 28, "preview": "{\"heartbeat\": {\"status\": 0}}", "preview_truncated": false}	failed	Missing Bearer Token	\N	<ts>	\N	{"Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Accept": "*/*", "Host": "127.0.0.1:43639", "Content-Length": "28"}	\N	0.0	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	<ts>	\N	request_rejected	\N	\N	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	req-0000	{"heartbeat": {"status": 0}, "monitor": {"name": "web-0"}, "msg": "\u00dcn\u00efc\u00f8d\u00e9 \u2713"}	processed	\N	1000	<ts>	create	{"Content-Type": "application/json"}	\N	\N	203.0.113.7	0	\N	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	req-0001	{"heartbeat": {"status": 1}, "monitor": {"name": "web-1"}, "msg": "\u00dcn\u00efc\u00f8d\u00e9 \u2713"}	failed	\N	\N	<ts>	\N	{"Content-Type": "application/json"}	\N	\N	203.0.113.7	0	\N	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	req-0002	{"heartbeat": {"status": 0}, "monitor": {"name": "web-2"}, "msg": "\u00dcn\u00efc\u00f8d\u00e9 \u2713"}	dlq	\N	\N	<ts>	\N	{"Content-Type": "application/json"}	\N	\N	203.0.113.7	0	\N	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
  ⋮
  hookwise:user-sessions:[..] set expiring ["<sid>"]
  hookwise:user-sessions:[..] set expiring ["<sid>"]
  ## queued jobs
- {"args": ["cfg-alpha-0000000000000000000000000000000000000000000000000001", {"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}, "[..]"], "kwargs": {"headers": {"Connection": "close", "Content-Length": "58", "Content-Type": "application/json", "Host": "127.0.0.1:[..]", "User-Agent": "hookwise-harness/1"}, "log_id": "[..]", "source_ip": "127.0.0.1"}, "task": "hookwise.process_webhook"}
+ {"args": ["cfg-alpha-0000000000000000000000000000000000000000000000000001", {"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}, "[..]"], "kwargs": {"headers": {"Accept": "*/*", "Content-Length": "58", "Content-Type": "application/json", "Host": "127.0.0.1:43639", "User-Agent": "hookwise-harness/1"}, "log_id": "[..]", "source_ip": "127.0.0.1"}, "task": "hookwise.process_webhook"}
```

### 040-login-wrong-password

Arguments: `POST /login`

at effects, line 15, column 237, char 843: expected "….1\",\"headers\":{\"⟨H⟩ost\":\"127.0.0.1:", got "….1\",\"headers\":{\"⟨C⟩ontent-Type\":\"ap…"

effects:

```diff
  ⋮
  ## table customer_webhook
  ## table customer_webhook_delivery
  ## table delivery_outbox
- <uuid>	<uuid>	hookwise.process_webhook	{"config_id":"cfg-alpha-0000000000000000000000000000000000000000000000000001","data":{"heartbeat":{"status":0},"monitor":{"name":"web-1"}},"request_id":"<uuid>","source_ip":"127.0.0.1","headers":{"Host":"127.0.0.1:[..]","Connection":"close","Content-Type":"application/json","User-Agent":"hookwise-harness/1","Content-Length":"58"},"log_id":"<uuid>"}	dispatched	1	\N	<ts>	<ts>
+ <uuid>	<uuid>	hookwise.process_webhook	{"config_id":"cfg-alpha-0000000000000000000000000000000000000000000000000001","data":{"heartbeat":{"status":0},"monitor":{"name":"web-1"}},"request_id":"<uuid>","source_ip":"127.0.0.1","headers":{"Content-Type":"application/json","User-Agent":"hookwise-harness/1","Accept":"*/*","Host":"127.0.0.1:43639","Content-Length":"58"},"log_id":"<uuid>"}	dispatched	1	\N	<ts>	<ts>
  ## table endpoint_tag
  ## table endpoint_tag_association
  ## table event_annotation
  ⋮
  cfg-alpha-0000000000000000000000000000000000000000000000000001	Alpha uptime	fernet(alpha-bearer-token-0001)	ACME	Service Board	New	\N	\N	\N	Priority 3	heartbeat.status	0	1	\N	\N	\N	\N	\N	\N	<ts>	\N	True	False	\N	\N	False	1	\N	False	True	False	OK	\N	\N	\N	\N	False	24	\N	\N	\N	60	True	5	1	300	False	\N	\N	60	\N	False	\N	\N	\N	True	True
  cfg-bravo-0000000000000000000000000000000000000000000000000002	Bravo backups	fernet(bravo-bearer-token-0002)	\N	\N	\N	\N	\N	\N	\N	heartbeat.status	0	1	\N	\N	[{"path": "$.monitor.name", "regex": "^db-(?=prod)", "overrides": {"priority": "Priority 1"}, "stop_processing": true}]	\N	10.0.0.0/8	\N	<ts>	\N	True	False	\N	\N	False	2	\N	False	True	False	OK	\N	\N	\N	\N	False	24	\N	\N	\N	60	True	5	1	300	False	\N	\N	60	\N	False	\N	\N	\N	True	True
  ## table webhook_log
- <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}	queued	\N	\N	<ts>	\N	{"Host": "127.0.0.1:[..]", "Connection": "close", "Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Content-Length": "58"}	\N	\N	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
- <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"rejected_body_sha256": "cb755fc252d5f15a58e660e781a8099fa5e0f3d84fba9d0f0356f6020a2cdf99", "rejected_body_bytes": 28, "preview": "{\"heartbeat\": {\"status\": 0}}", "preview_truncated": false}	failed	Missing Bearer Token	\N	<ts>	\N	{"Host": "127.0.0.1:[..]", "Connection": "close", "Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Content-Length": "28"}	\N	0.0	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	<ts>	\N	request_rejected	\N	\N	\N	\N	\N
+ <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}	queued	\N	\N	<ts>	\N	{"Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Accept": "*/*", "Host": "127.0.0.1:43639", "Content-Length": "58"}	\N	\N	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
+ <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"rejected_body_sha256": "cb755fc252d5f15a58e660e781a8099fa5e0f3d84fba9d0f0356f6020a2cdf99", "rejected_body_bytes": 28, "preview": "{\"heartbeat\": {\"status\": 0}}", "preview_truncated": false}	failed	Missing Bearer Token	\N	<ts>	\N	{"Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Accept": "*/*", "Host": "127.0.0.1:43639", "Content-Length": "28"}	\N	0.0	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	<ts>	\N	request_rejected	\N	\N	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	req-0000	{"heartbeat": {"status": 0}, "monitor": {"name": "web-0"}, "msg": "\u00dcn\u00efc\u00f8d\u00e9 \u2713"}	processed	\N	1000	<ts>	create	{"Content-Type": "application/json"}	\N	\N	203.0.113.7	0	\N	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	req-0001	{"heartbeat": {"status": 1}, "monitor": {"name": "web-1"}, "msg": "\u00dcn\u00efc\u00f8d\u00e9 \u2713"}	failed	\N	\N	<ts>	\N	{"Content-Type": "application/json"}	\N	\N	203.0.113.7	0	\N	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	req-0002	{"heartbeat": {"status": 0}, "monitor": {"name": "web-2"}, "msg": "\u00dcn\u00efc\u00f8d\u00e9 \u2713"}	dlq	\N	\N	<ts>	\N	{"Content-Type": "application/json"}	\N	\N	203.0.113.7	0	\N	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
  ⋮
  hookwise:user-sessions:[..] set expiring ["<sid>"]
  hookwise:user-sessions:[..] set expiring ["<sid>"]
  ## queued jobs
- {"args": ["cfg-alpha-0000000000000000000000000000000000000000000000000001", {"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}, "[..]"], "kwargs": {"headers": {"Connection": "close", "Content-Length": "58", "Content-Type": "application/json", "Host": "127.0.0.1:[..]", "User-Agent": "hookwise-harness/1"}, "log_id": "[..]", "source_ip": "127.0.0.1"}, "task": "hookwise.process_webhook"}
+ {"args": ["cfg-alpha-0000000000000000000000000000000000000000000000000001", {"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}, "[..]"], "kwargs": {"headers": {"Accept": "*/*", "Content-Length": "58", "Content-Type": "application/json", "Host": "127.0.0.1:43639", "User-Agent": "hookwise-harness/1"}, "log_id": "[..]", "source_ip": "127.0.0.1"}, "task": "hookwise.process_webhook"}
```

### 041-login-unknown-user

Arguments: `POST /login`

at effects, line 16, column 237, char 920: expected "….1\",\"headers\":{\"⟨H⟩ost\":\"127.0.0.1:", got "….1\",\"headers\":{\"⟨C⟩ontent-Type\":\"ap…"

effects:

```diff
  ⋮
  ## table customer_webhook
  ## table customer_webhook_delivery
  ## table delivery_outbox
- <uuid>	<uuid>	hookwise.process_webhook	{"config_id":"cfg-alpha-0000000000000000000000000000000000000000000000000001","data":{"heartbeat":{"status":0},"monitor":{"name":"web-1"}},"request_id":"<uuid>","source_ip":"127.0.0.1","headers":{"Host":"127.0.0.1:[..]","Connection":"close","Content-Type":"application/json","User-Agent":"hookwise-harness/1","Content-Length":"58"},"log_id":"<uuid>"}	dispatched	1	\N	<ts>	<ts>
+ <uuid>	<uuid>	hookwise.process_webhook	{"config_id":"cfg-alpha-0000000000000000000000000000000000000000000000000001","data":{"heartbeat":{"status":0},"monitor":{"name":"web-1"}},"request_id":"<uuid>","source_ip":"127.0.0.1","headers":{"Content-Type":"application/json","User-Agent":"hookwise-harness/1","Accept":"*/*","Host":"127.0.0.1:43639","Content-Length":"58"},"log_id":"<uuid>"}	dispatched	1	\N	<ts>	<ts>
  ## table endpoint_tag
  ## table endpoint_tag_association
  ## table event_annotation
  ⋮
  cfg-alpha-0000000000000000000000000000000000000000000000000001	Alpha uptime	fernet(alpha-bearer-token-0001)	ACME	Service Board	New	\N	\N	\N	Priority 3	heartbeat.status	0	1	\N	\N	\N	\N	\N	\N	<ts>	\N	True	False	\N	\N	False	1	\N	False	True	False	OK	\N	\N	\N	\N	False	24	\N	\N	\N	60	True	5	1	300	False	\N	\N	60	\N	False	\N	\N	\N	True	True
  cfg-bravo-0000000000000000000000000000000000000000000000000002	Bravo backups	fernet(bravo-bearer-token-0002)	\N	\N	\N	\N	\N	\N	\N	heartbeat.status	0	1	\N	\N	[{"path": "$.monitor.name", "regex": "^db-(?=prod)", "overrides": {"priority": "Priority 1"}, "stop_processing": true}]	\N	10.0.0.0/8	\N	<ts>	\N	True	False	\N	\N	False	2	\N	False	True	False	OK	\N	\N	\N	\N	False	24	\N	\N	\N	60	True	5	1	300	False	\N	\N	60	\N	False	\N	\N	\N	True	True
  ## table webhook_log
- <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}	queued	\N	\N	<ts>	\N	{"Host": "127.0.0.1:[..]", "Connection": "close", "Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Content-Length": "58"}	\N	\N	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
- <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"rejected_body_sha256": "cb755fc252d5f15a58e660e781a8099fa5e0f3d84fba9d0f0356f6020a2cdf99", "rejected_body_bytes": 28, "preview": "{\"heartbeat\": {\"status\": 0}}", "preview_truncated": false}	failed	Missing Bearer Token	\N	<ts>	\N	{"Host": "127.0.0.1:[..]", "Connection": "close", "Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Content-Length": "28"}	\N	0.0	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	<ts>	\N	request_rejected	\N	\N	\N	\N	\N
+ <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}	queued	\N	\N	<ts>	\N	{"Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Accept": "*/*", "Host": "127.0.0.1:43639", "Content-Length": "58"}	\N	\N	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
+ <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"rejected_body_sha256": "cb755fc252d5f15a58e660e781a8099fa5e0f3d84fba9d0f0356f6020a2cdf99", "rejected_body_bytes": 28, "preview": "{\"heartbeat\": {\"status\": 0}}", "preview_truncated": false}	failed	Missing Bearer Token	\N	<ts>	\N	{"Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Accept": "*/*", "Host": "127.0.0.1:43639", "Content-Length": "28"}	\N	0.0	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	<ts>	\N	request_rejected	\N	\N	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	req-0000	{"heartbeat": {"status": 0}, "monitor": {"name": "web-0"}, "msg": "\u00dcn\u00efc\u00f8d\u00e9 \u2713"}	processed	\N	1000	<ts>	create	{"Content-Type": "application/json"}	\N	\N	203.0.113.7	0	\N	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	req-0001	{"heartbeat": {"status": 1}, "monitor": {"name": "web-1"}, "msg": "\u00dcn\u00efc\u00f8d\u00e9 \u2713"}	failed	\N	\N	<ts>	\N	{"Content-Type": "application/json"}	\N	\N	203.0.113.7	0	\N	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	req-0002	{"heartbeat": {"status": 0}, "monitor": {"name": "web-2"}, "msg": "\u00dcn\u00efc\u00f8d\u00e9 \u2713"}	dlq	\N	\N	<ts>	\N	{"Content-Type": "application/json"}	\N	\N	203.0.113.7	0	\N	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
  ⋮
  hookwise:user-sessions:[..] set expiring ["<sid>"]
  hookwise:user-sessions:[..] set expiring ["<sid>"]
  ## queued jobs
- {"args": ["cfg-alpha-0000000000000000000000000000000000000000000000000001", {"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}, "[..]"], "kwargs": {"headers": {"Connection": "close", "Content-Length": "58", "Content-Type": "application/json", "Host": "127.0.0.1:[..]", "User-Agent": "hookwise-harness/1"}, "log_id": "[..]", "source_ip": "127.0.0.1"}, "task": "hookwise.process_webhook"}
+ {"args": ["cfg-alpha-0000000000000000000000000000000000000000000000000001", {"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}, "[..]"], "kwargs": {"headers": {"Accept": "*/*", "Content-Length": "58", "Content-Type": "application/json", "Host": "127.0.0.1:43639", "User-Agent": "hookwise-harness/1"}, "log_id": "[..]", "source_ip": "127.0.0.1"}, "task": "hookwise.process_webhook"}
```

### 042-login-no-csrf

Arguments: `POST /login`

at effects, line 16, column 237, char 920: expected "….1\",\"headers\":{\"⟨H⟩ost\":\"127.0.0.1:", got "….1\",\"headers\":{\"⟨C⟩ontent-Type\":\"ap…"

effects:

```diff
  ⋮
  ## table customer_webhook
  ## table customer_webhook_delivery
  ## table delivery_outbox
- <uuid>	<uuid>	hookwise.process_webhook	{"config_id":"cfg-alpha-0000000000000000000000000000000000000000000000000001","data":{"heartbeat":{"status":0},"monitor":{"name":"web-1"}},"request_id":"<uuid>","source_ip":"127.0.0.1","headers":{"Host":"127.0.0.1:[..]","Connection":"close","Content-Type":"application/json","User-Agent":"hookwise-harness/1","Content-Length":"58"},"log_id":"<uuid>"}	dispatched	1	\N	<ts>	<ts>
+ <uuid>	<uuid>	hookwise.process_webhook	{"config_id":"cfg-alpha-0000000000000000000000000000000000000000000000000001","data":{"heartbeat":{"status":0},"monitor":{"name":"web-1"}},"request_id":"<uuid>","source_ip":"127.0.0.1","headers":{"Content-Type":"application/json","User-Agent":"hookwise-harness/1","Accept":"*/*","Host":"127.0.0.1:43639","Content-Length":"58"},"log_id":"<uuid>"}	dispatched	1	\N	<ts>	<ts>
  ## table endpoint_tag
  ## table endpoint_tag_association
  ## table event_annotation
  ⋮
  cfg-alpha-0000000000000000000000000000000000000000000000000001	Alpha uptime	fernet(alpha-bearer-token-0001)	ACME	Service Board	New	\N	\N	\N	Priority 3	heartbeat.status	0	1	\N	\N	\N	\N	\N	\N	<ts>	\N	True	False	\N	\N	False	1	\N	False	True	False	OK	\N	\N	\N	\N	False	24	\N	\N	\N	60	True	5	1	300	False	\N	\N	60	\N	False	\N	\N	\N	True	True
  cfg-bravo-0000000000000000000000000000000000000000000000000002	Bravo backups	fernet(bravo-bearer-token-0002)	\N	\N	\N	\N	\N	\N	\N	heartbeat.status	0	1	\N	\N	[{"path": "$.monitor.name", "regex": "^db-(?=prod)", "overrides": {"priority": "Priority 1"}, "stop_processing": true}]	\N	10.0.0.0/8	\N	<ts>	\N	True	False	\N	\N	False	2	\N	False	True	False	OK	\N	\N	\N	\N	False	24	\N	\N	\N	60	True	5	1	300	False	\N	\N	60	\N	False	\N	\N	\N	True	True
  ## table webhook_log
- <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}	queued	\N	\N	<ts>	\N	{"Host": "127.0.0.1:[..]", "Connection": "close", "Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Content-Length": "58"}	\N	\N	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
- <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"rejected_body_sha256": "cb755fc252d5f15a58e660e781a8099fa5e0f3d84fba9d0f0356f6020a2cdf99", "rejected_body_bytes": 28, "preview": "{\"heartbeat\": {\"status\": 0}}", "preview_truncated": false}	failed	Missing Bearer Token	\N	<ts>	\N	{"Host": "127.0.0.1:[..]", "Connection": "close", "Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Content-Length": "28"}	\N	0.0	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	<ts>	\N	request_rejected	\N	\N	\N	\N	\N
+ <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}	queued	\N	\N	<ts>	\N	{"Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Accept": "*/*", "Host": "127.0.0.1:43639", "Content-Length": "58"}	\N	\N	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
+ <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"rejected_body_sha256": "cb755fc252d5f15a58e660e781a8099fa5e0f3d84fba9d0f0356f6020a2cdf99", "rejected_body_bytes": 28, "preview": "{\"heartbeat\": {\"status\": 0}}", "preview_truncated": false}	failed	Missing Bearer Token	\N	<ts>	\N	{"Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Accept": "*/*", "Host": "127.0.0.1:43639", "Content-Length": "28"}	\N	0.0	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	<ts>	\N	request_rejected	\N	\N	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	req-0000	{"heartbeat": {"status": 0}, "monitor": {"name": "web-0"}, "msg": "\u00dcn\u00efc\u00f8d\u00e9 \u2713"}	processed	\N	1000	<ts>	create	{"Content-Type": "application/json"}	\N	\N	203.0.113.7	0	\N	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	req-0001	{"heartbeat": {"status": 1}, "monitor": {"name": "web-1"}, "msg": "\u00dcn\u00efc\u00f8d\u00e9 \u2713"}	failed	\N	\N	<ts>	\N	{"Content-Type": "application/json"}	\N	\N	203.0.113.7	0	\N	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	req-0002	{"heartbeat": {"status": 0}, "monitor": {"name": "web-2"}, "msg": "\u00dcn\u00efc\u00f8d\u00e9 \u2713"}	dlq	\N	\N	<ts>	\N	{"Content-Type": "application/json"}	\N	\N	203.0.113.7	0	\N	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
  ⋮
  hookwise:user-sessions:[..] set expiring ["<sid>"]
  hookwise:user-sessions:[..] set expiring ["<sid>"]
  ## queued jobs
- {"args": ["cfg-alpha-0000000000000000000000000000000000000000000000000001", {"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}, "[..]"], "kwargs": {"headers": {"Connection": "close", "Content-Length": "58", "Content-Type": "application/json", "Host": "127.0.0.1:[..]", "User-Agent": "hookwise-harness/1"}, "log_id": "[..]", "source_ip": "127.0.0.1"}, "task": "hookwise.process_webhook"}
+ {"args": ["cfg-alpha-0000000000000000000000000000000000000000000000000001", {"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}, "[..]"], "kwargs": {"headers": {"Accept": "*/*", "Content-Length": "58", "Content-Type": "application/json", "Host": "127.0.0.1:43639", "User-Agent": "hookwise-harness/1"}, "log_id": "[..]", "source_ip": "127.0.0.1"}, "task": "hookwise.process_webhook"}
```

### 043-account-settings

Arguments: `GET /settings/account`

at effects, line 16, column 237, char 920: expected "….1\",\"headers\":{\"⟨H⟩ost\":\"127.0.0.1:", got "….1\",\"headers\":{\"⟨C⟩ontent-Type\":\"ap…"

effects:

```diff
  ⋮
  ## table customer_webhook
  ## table customer_webhook_delivery
  ## table delivery_outbox
- <uuid>	<uuid>	hookwise.process_webhook	{"config_id":"cfg-alpha-0000000000000000000000000000000000000000000000000001","data":{"heartbeat":{"status":0},"monitor":{"name":"web-1"}},"request_id":"<uuid>","source_ip":"127.0.0.1","headers":{"Host":"127.0.0.1:[..]","Connection":"close","Content-Type":"application/json","User-Agent":"hookwise-harness/1","Content-Length":"58"},"log_id":"<uuid>"}	dispatched	1	\N	<ts>	<ts>
+ <uuid>	<uuid>	hookwise.process_webhook	{"config_id":"cfg-alpha-0000000000000000000000000000000000000000000000000001","data":{"heartbeat":{"status":0},"monitor":{"name":"web-1"}},"request_id":"<uuid>","source_ip":"127.0.0.1","headers":{"Content-Type":"application/json","User-Agent":"hookwise-harness/1","Accept":"*/*","Host":"127.0.0.1:43639","Content-Length":"58"},"log_id":"<uuid>"}	dispatched	1	\N	<ts>	<ts>
  ## table endpoint_tag
  ## table endpoint_tag_association
  ## table event_annotation
  ⋮
  cfg-alpha-0000000000000000000000000000000000000000000000000001	Alpha uptime	fernet(alpha-bearer-token-0001)	ACME	Service Board	New	\N	\N	\N	Priority 3	heartbeat.status	0	1	\N	\N	\N	\N	\N	\N	<ts>	\N	True	False	\N	\N	False	1	\N	False	True	False	OK	\N	\N	\N	\N	False	24	\N	\N	\N	60	True	5	1	300	False	\N	\N	60	\N	False	\N	\N	\N	True	True
  cfg-bravo-0000000000000000000000000000000000000000000000000002	Bravo backups	fernet(bravo-bearer-token-0002)	\N	\N	\N	\N	\N	\N	\N	heartbeat.status	0	1	\N	\N	[{"path": "$.monitor.name", "regex": "^db-(?=prod)", "overrides": {"priority": "Priority 1"}, "stop_processing": true}]	\N	10.0.0.0/8	\N	<ts>	\N	True	False	\N	\N	False	2	\N	False	True	False	OK	\N	\N	\N	\N	False	24	\N	\N	\N	60	True	5	1	300	False	\N	\N	60	\N	False	\N	\N	\N	True	True
  ## table webhook_log
- <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}	queued	\N	\N	<ts>	\N	{"Host": "127.0.0.1:[..]", "Connection": "close", "Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Content-Length": "58"}	\N	\N	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
- <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"rejected_body_sha256": "cb755fc252d5f15a58e660e781a8099fa5e0f3d84fba9d0f0356f6020a2cdf99", "rejected_body_bytes": 28, "preview": "{\"heartbeat\": {\"status\": 0}}", "preview_truncated": false}	failed	Missing Bearer Token	\N	<ts>	\N	{"Host": "127.0.0.1:[..]", "Connection": "close", "Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Content-Length": "28"}	\N	0.0	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	<ts>	\N	request_rejected	\N	\N	\N	\N	\N
+ <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}	queued	\N	\N	<ts>	\N	{"Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Accept": "*/*", "Host": "127.0.0.1:43639", "Content-Length": "58"}	\N	\N	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
+ <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"rejected_body_sha256": "cb755fc252d5f15a58e660e781a8099fa5e0f3d84fba9d0f0356f6020a2cdf99", "rejected_body_bytes": 28, "preview": "{\"heartbeat\": {\"status\": 0}}", "preview_truncated": false}	failed	Missing Bearer Token	\N	<ts>	\N	{"Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Accept": "*/*", "Host": "127.0.0.1:43639", "Content-Length": "28"}	\N	0.0	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	<ts>	\N	request_rejected	\N	\N	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	req-0000	{"heartbeat": {"status": 0}, "monitor": {"name": "web-0"}, "msg": "\u00dcn\u00efc\u00f8d\u00e9 \u2713"}	processed	\N	1000	<ts>	create	{"Content-Type": "application/json"}	\N	\N	203.0.113.7	0	\N	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	req-0001	{"heartbeat": {"status": 1}, "monitor": {"name": "web-1"}, "msg": "\u00dcn\u00efc\u00f8d\u00e9 \u2713"}	failed	\N	\N	<ts>	\N	{"Content-Type": "application/json"}	\N	\N	203.0.113.7	0	\N	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	req-0002	{"heartbeat": {"status": 0}, "monitor": {"name": "web-2"}, "msg": "\u00dcn\u00efc\u00f8d\u00e9 \u2713"}	dlq	\N	\N	<ts>	\N	{"Content-Type": "application/json"}	\N	\N	203.0.113.7	0	\N	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
  ⋮
  hookwise:user-sessions:[..] set expiring ["<sid>"]
  hookwise:user-sessions:[..] set expiring ["<sid>"]
  ## queued jobs
- {"args": ["cfg-alpha-0000000000000000000000000000000000000000000000000001", {"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}, "[..]"], "kwargs": {"headers": {"Connection": "close", "Content-Length": "58", "Content-Type": "application/json", "Host": "127.0.0.1:[..]", "User-Agent": "hookwise-harness/1"}, "log_id": "[..]", "source_ip": "127.0.0.1"}, "task": "hookwise.process_webhook"}
+ {"args": ["cfg-alpha-0000000000000000000000000000000000000000000000000001", {"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}, "[..]"], "kwargs": {"headers": {"Accept": "*/*", "Content-Length": "58", "Content-Type": "application/json", "Host": "127.0.0.1:43639", "User-Agent": "hookwise-harness/1"}, "log_id": "[..]", "source_ip": "127.0.0.1"}, "task": "hookwise.process_webhook"}
```

### 044-password-wrong-current

Arguments: `POST /settings/account/password`

at effects, line 16, column 237, char 920: expected "….1\",\"headers\":{\"⟨H⟩ost\":\"127.0.0.1:", got "….1\",\"headers\":{\"⟨C⟩ontent-Type\":\"ap…"

effects:

```diff
  ⋮
  ## table customer_webhook
  ## table customer_webhook_delivery
  ## table delivery_outbox
- <uuid>	<uuid>	hookwise.process_webhook	{"config_id":"cfg-alpha-0000000000000000000000000000000000000000000000000001","data":{"heartbeat":{"status":0},"monitor":{"name":"web-1"}},"request_id":"<uuid>","source_ip":"127.0.0.1","headers":{"Host":"127.0.0.1:[..]","Connection":"close","Content-Type":"application/json","User-Agent":"hookwise-harness/1","Content-Length":"58"},"log_id":"<uuid>"}	dispatched	1	\N	<ts>	<ts>
+ <uuid>	<uuid>	hookwise.process_webhook	{"config_id":"cfg-alpha-0000000000000000000000000000000000000000000000000001","data":{"heartbeat":{"status":0},"monitor":{"name":"web-1"}},"request_id":"<uuid>","source_ip":"127.0.0.1","headers":{"Content-Type":"application/json","User-Agent":"hookwise-harness/1","Accept":"*/*","Host":"127.0.0.1:43639","Content-Length":"58"},"log_id":"<uuid>"}	dispatched	1	\N	<ts>	<ts>
  ## table endpoint_tag
  ## table endpoint_tag_association
  ## table event_annotation
  ⋮
  cfg-alpha-0000000000000000000000000000000000000000000000000001	Alpha uptime	fernet(alpha-bearer-token-0001)	ACME	Service Board	New	\N	\N	\N	Priority 3	heartbeat.status	0	1	\N	\N	\N	\N	\N	\N	<ts>	\N	True	False	\N	\N	False	1	\N	False	True	False	OK	\N	\N	\N	\N	False	24	\N	\N	\N	60	True	5	1	300	False	\N	\N	60	\N	False	\N	\N	\N	True	True
  cfg-bravo-0000000000000000000000000000000000000000000000000002	Bravo backups	fernet(bravo-bearer-token-0002)	\N	\N	\N	\N	\N	\N	\N	heartbeat.status	0	1	\N	\N	[{"path": "$.monitor.name", "regex": "^db-(?=prod)", "overrides": {"priority": "Priority 1"}, "stop_processing": true}]	\N	10.0.0.0/8	\N	<ts>	\N	True	False	\N	\N	False	2	\N	False	True	False	OK	\N	\N	\N	\N	False	24	\N	\N	\N	60	True	5	1	300	False	\N	\N	60	\N	False	\N	\N	\N	True	True
  ## table webhook_log
- <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}	queued	\N	\N	<ts>	\N	{"Host": "127.0.0.1:[..]", "Connection": "close", "Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Content-Length": "58"}	\N	\N	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
- <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"rejected_body_sha256": "cb755fc252d5f15a58e660e781a8099fa5e0f3d84fba9d0f0356f6020a2cdf99", "rejected_body_bytes": 28, "preview": "{\"heartbeat\": {\"status\": 0}}", "preview_truncated": false}	failed	Missing Bearer Token	\N	<ts>	\N	{"Host": "127.0.0.1:[..]", "Connection": "close", "Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Content-Length": "28"}	\N	0.0	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	<ts>	\N	request_rejected	\N	\N	\N	\N	\N
+ <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}	queued	\N	\N	<ts>	\N	{"Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Accept": "*/*", "Host": "127.0.0.1:43639", "Content-Length": "58"}	\N	\N	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
+ <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"rejected_body_sha256": "cb755fc252d5f15a58e660e781a8099fa5e0f3d84fba9d0f0356f6020a2cdf99", "rejected_body_bytes": 28, "preview": "{\"heartbeat\": {\"status\": 0}}", "preview_truncated": false}	failed	Missing Bearer Token	\N	<ts>	\N	{"Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Accept": "*/*", "Host": "127.0.0.1:43639", "Content-Length": "28"}	\N	0.0	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	<ts>	\N	request_rejected	\N	\N	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	req-0000	{"heartbeat": {"status": 0}, "monitor": {"name": "web-0"}, "msg": "\u00dcn\u00efc\u00f8d\u00e9 \u2713"}	processed	\N	1000	<ts>	create	{"Content-Type": "application/json"}	\N	\N	203.0.113.7	0	\N	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	req-0001	{"heartbeat": {"status": 1}, "monitor": {"name": "web-1"}, "msg": "\u00dcn\u00efc\u00f8d\u00e9 \u2713"}	failed	\N	\N	<ts>	\N	{"Content-Type": "application/json"}	\N	\N	203.0.113.7	0	\N	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	req-0002	{"heartbeat": {"status": 0}, "monitor": {"name": "web-2"}, "msg": "\u00dcn\u00efc\u00f8d\u00e9 \u2713"}	dlq	\N	\N	<ts>	\N	{"Content-Type": "application/json"}	\N	\N	203.0.113.7	0	\N	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
  ⋮
  hookwise:user-sessions:[..] set expiring ["<sid>"]
  hookwise:user-sessions:[..] set expiring ["<sid>"]
  ## queued jobs
- {"args": ["cfg-alpha-0000000000000000000000000000000000000000000000000001", {"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}, "[..]"], "kwargs": {"headers": {"Connection": "close", "Content-Length": "58", "Content-Type": "application/json", "Host": "127.0.0.1:[..]", "User-Agent": "hookwise-harness/1"}, "log_id": "[..]", "source_ip": "127.0.0.1"}, "task": "hookwise.process_webhook"}
+ {"args": ["cfg-alpha-0000000000000000000000000000000000000000000000000001", {"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}, "[..]"], "kwargs": {"headers": {"Accept": "*/*", "Content-Length": "58", "Content-Type": "application/json", "Host": "127.0.0.1:43639", "User-Agent": "hookwise-harness/1"}, "log_id": "[..]", "source_ip": "127.0.0.1"}, "task": "hookwise.process_webhook"}
```

### 045-password-too-short

Arguments: `POST /settings/account/password`

at effects, line 16, column 237, char 920: expected "….1\",\"headers\":{\"⟨H⟩ost\":\"127.0.0.1:", got "….1\",\"headers\":{\"⟨C⟩ontent-Type\":\"ap…"

effects:

```diff
  ⋮
  ## table customer_webhook
  ## table customer_webhook_delivery
  ## table delivery_outbox
- <uuid>	<uuid>	hookwise.process_webhook	{"config_id":"cfg-alpha-0000000000000000000000000000000000000000000000000001","data":{"heartbeat":{"status":0},"monitor":{"name":"web-1"}},"request_id":"<uuid>","source_ip":"127.0.0.1","headers":{"Host":"127.0.0.1:[..]","Connection":"close","Content-Type":"application/json","User-Agent":"hookwise-harness/1","Content-Length":"58"},"log_id":"<uuid>"}	dispatched	1	\N	<ts>	<ts>
+ <uuid>	<uuid>	hookwise.process_webhook	{"config_id":"cfg-alpha-0000000000000000000000000000000000000000000000000001","data":{"heartbeat":{"status":0},"monitor":{"name":"web-1"}},"request_id":"<uuid>","source_ip":"127.0.0.1","headers":{"Content-Type":"application/json","User-Agent":"hookwise-harness/1","Accept":"*/*","Host":"127.0.0.1:43639","Content-Length":"58"},"log_id":"<uuid>"}	dispatched	1	\N	<ts>	<ts>
  ## table endpoint_tag
  ## table endpoint_tag_association
  ## table event_annotation
  ⋮
  cfg-alpha-0000000000000000000000000000000000000000000000000001	Alpha uptime	fernet(alpha-bearer-token-0001)	ACME	Service Board	New	\N	\N	\N	Priority 3	heartbeat.status	0	1	\N	\N	\N	\N	\N	\N	<ts>	\N	True	False	\N	\N	False	1	\N	False	True	False	OK	\N	\N	\N	\N	False	24	\N	\N	\N	60	True	5	1	300	False	\N	\N	60	\N	False	\N	\N	\N	True	True
  cfg-bravo-0000000000000000000000000000000000000000000000000002	Bravo backups	fernet(bravo-bearer-token-0002)	\N	\N	\N	\N	\N	\N	\N	heartbeat.status	0	1	\N	\N	[{"path": "$.monitor.name", "regex": "^db-(?=prod)", "overrides": {"priority": "Priority 1"}, "stop_processing": true}]	\N	10.0.0.0/8	\N	<ts>	\N	True	False	\N	\N	False	2	\N	False	True	False	OK	\N	\N	\N	\N	False	24	\N	\N	\N	60	True	5	1	300	False	\N	\N	60	\N	False	\N	\N	\N	True	True
  ## table webhook_log
- <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}	queued	\N	\N	<ts>	\N	{"Host": "127.0.0.1:[..]", "Connection": "close", "Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Content-Length": "58"}	\N	\N	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
- <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"rejected_body_sha256": "cb755fc252d5f15a58e660e781a8099fa5e0f3d84fba9d0f0356f6020a2cdf99", "rejected_body_bytes": 28, "preview": "{\"heartbeat\": {\"status\": 0}}", "preview_truncated": false}	failed	Missing Bearer Token	\N	<ts>	\N	{"Host": "127.0.0.1:[..]", "Connection": "close", "Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Content-Length": "28"}	\N	0.0	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	<ts>	\N	request_rejected	\N	\N	\N	\N	\N
+ <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}	queued	\N	\N	<ts>	\N	{"Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Accept": "*/*", "Host": "127.0.0.1:43639", "Content-Length": "58"}	\N	\N	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
+ <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"rejected_body_sha256": "cb755fc252d5f15a58e660e781a8099fa5e0f3d84fba9d0f0356f6020a2cdf99", "rejected_body_bytes": 28, "preview": "{\"heartbeat\": {\"status\": 0}}", "preview_truncated": false}	failed	Missing Bearer Token	\N	<ts>	\N	{"Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Accept": "*/*", "Host": "127.0.0.1:43639", "Content-Length": "28"}	\N	0.0	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	<ts>	\N	request_rejected	\N	\N	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	req-0000	{"heartbeat": {"status": 0}, "monitor": {"name": "web-0"}, "msg": "\u00dcn\u00efc\u00f8d\u00e9 \u2713"}	processed	\N	1000	<ts>	create	{"Content-Type": "application/json"}	\N	\N	203.0.113.7	0	\N	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	req-0001	{"heartbeat": {"status": 1}, "monitor": {"name": "web-1"}, "msg": "\u00dcn\u00efc\u00f8d\u00e9 \u2713"}	failed	\N	\N	<ts>	\N	{"Content-Type": "application/json"}	\N	\N	203.0.113.7	0	\N	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	req-0002	{"heartbeat": {"status": 0}, "monitor": {"name": "web-2"}, "msg": "\u00dcn\u00efc\u00f8d\u00e9 \u2713"}	dlq	\N	\N	<ts>	\N	{"Content-Type": "application/json"}	\N	\N	203.0.113.7	0	\N	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
  ⋮
  hookwise:user-sessions:[..] set expiring ["<sid>"]
  hookwise:user-sessions:[..] set expiring ["<sid>"]
  ## queued jobs
- {"args": ["cfg-alpha-0000000000000000000000000000000000000000000000000001", {"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}, "[..]"], "kwargs": {"headers": {"Connection": "close", "Content-Length": "58", "Content-Type": "application/json", "Host": "127.0.0.1:[..]", "User-Agent": "hookwise-harness/1"}, "log_id": "[..]", "source_ip": "127.0.0.1"}, "task": "hookwise.process_webhook"}
+ {"args": ["cfg-alpha-0000000000000000000000000000000000000000000000000001", {"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}, "[..]"], "kwargs": {"headers": {"Accept": "*/*", "Content-Length": "58", "Content-Type": "application/json", "Host": "127.0.0.1:43639", "User-Agent": "hookwise-harness/1"}, "log_id": "[..]", "source_ip": "127.0.0.1"}, "task": "hookwise.process_webhook"}
```

### 046-password-mismatch

Arguments: `POST /settings/account/password`

at effects, line 16, column 237, char 920: expected "….1\",\"headers\":{\"⟨H⟩ost\":\"127.0.0.1:", got "….1\",\"headers\":{\"⟨C⟩ontent-Type\":\"ap…"

effects:

```diff
  ⋮
  ## table customer_webhook
  ## table customer_webhook_delivery
  ## table delivery_outbox
- <uuid>	<uuid>	hookwise.process_webhook	{"config_id":"cfg-alpha-0000000000000000000000000000000000000000000000000001","data":{"heartbeat":{"status":0},"monitor":{"name":"web-1"}},"request_id":"<uuid>","source_ip":"127.0.0.1","headers":{"Host":"127.0.0.1:[..]","Connection":"close","Content-Type":"application/json","User-Agent":"hookwise-harness/1","Content-Length":"58"},"log_id":"<uuid>"}	dispatched	1	\N	<ts>	<ts>
+ <uuid>	<uuid>	hookwise.process_webhook	{"config_id":"cfg-alpha-0000000000000000000000000000000000000000000000000001","data":{"heartbeat":{"status":0},"monitor":{"name":"web-1"}},"request_id":"<uuid>","source_ip":"127.0.0.1","headers":{"Content-Type":"application/json","User-Agent":"hookwise-harness/1","Accept":"*/*","Host":"127.0.0.1:43639","Content-Length":"58"},"log_id":"<uuid>"}	dispatched	1	\N	<ts>	<ts>
  ## table endpoint_tag
  ## table endpoint_tag_association
  ## table event_annotation
  ⋮
  cfg-alpha-0000000000000000000000000000000000000000000000000001	Alpha uptime	fernet(alpha-bearer-token-0001)	ACME	Service Board	New	\N	\N	\N	Priority 3	heartbeat.status	0	1	\N	\N	\N	\N	\N	\N	<ts>	\N	True	False	\N	\N	False	1	\N	False	True	False	OK	\N	\N	\N	\N	False	24	\N	\N	\N	60	True	5	1	300	False	\N	\N	60	\N	False	\N	\N	\N	True	True
  cfg-bravo-0000000000000000000000000000000000000000000000000002	Bravo backups	fernet(bravo-bearer-token-0002)	\N	\N	\N	\N	\N	\N	\N	heartbeat.status	0	1	\N	\N	[{"path": "$.monitor.name", "regex": "^db-(?=prod)", "overrides": {"priority": "Priority 1"}, "stop_processing": true}]	\N	10.0.0.0/8	\N	<ts>	\N	True	False	\N	\N	False	2	\N	False	True	False	OK	\N	\N	\N	\N	False	24	\N	\N	\N	60	True	5	1	300	False	\N	\N	60	\N	False	\N	\N	\N	True	True
  ## table webhook_log
- <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}	queued	\N	\N	<ts>	\N	{"Host": "127.0.0.1:[..]", "Connection": "close", "Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Content-Length": "58"}	\N	\N	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
- <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"rejected_body_sha256": "cb755fc252d5f15a58e660e781a8099fa5e0f3d84fba9d0f0356f6020a2cdf99", "rejected_body_bytes": 28, "preview": "{\"heartbeat\": {\"status\": 0}}", "preview_truncated": false}	failed	Missing Bearer Token	\N	<ts>	\N	{"Host": "127.0.0.1:[..]", "Connection": "close", "Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Content-Length": "28"}	\N	0.0	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	<ts>	\N	request_rejected	\N	\N	\N	\N	\N
+ <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}	queued	\N	\N	<ts>	\N	{"Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Accept": "*/*", "Host": "127.0.0.1:43639", "Content-Length": "58"}	\N	\N	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
+ <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"rejected_body_sha256": "cb755fc252d5f15a58e660e781a8099fa5e0f3d84fba9d0f0356f6020a2cdf99", "rejected_body_bytes": 28, "preview": "{\"heartbeat\": {\"status\": 0}}", "preview_truncated": false}	failed	Missing Bearer Token	\N	<ts>	\N	{"Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Accept": "*/*", "Host": "127.0.0.1:43639", "Content-Length": "28"}	\N	0.0	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	<ts>	\N	request_rejected	\N	\N	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	req-0000	{"heartbeat": {"status": 0}, "monitor": {"name": "web-0"}, "msg": "\u00dcn\u00efc\u00f8d\u00e9 \u2713"}	processed	\N	1000	<ts>	create	{"Content-Type": "application/json"}	\N	\N	203.0.113.7	0	\N	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	req-0001	{"heartbeat": {"status": 1}, "monitor": {"name": "web-1"}, "msg": "\u00dcn\u00efc\u00f8d\u00e9 \u2713"}	failed	\N	\N	<ts>	\N	{"Content-Type": "application/json"}	\N	\N	203.0.113.7	0	\N	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	req-0002	{"heartbeat": {"status": 0}, "monitor": {"name": "web-2"}, "msg": "\u00dcn\u00efc\u00f8d\u00e9 \u2713"}	dlq	\N	\N	<ts>	\N	{"Content-Type": "application/json"}	\N	\N	203.0.113.7	0	\N	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
  ⋮
  hookwise:user-sessions:[..] set expiring ["<sid>"]
  hookwise:user-sessions:[..] set expiring ["<sid>"]
  ## queued jobs
- {"args": ["cfg-alpha-0000000000000000000000000000000000000000000000000001", {"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}, "[..]"], "kwargs": {"headers": {"Connection": "close", "Content-Length": "58", "Content-Type": "application/json", "Host": "127.0.0.1:[..]", "User-Agent": "hookwise-harness/1"}, "log_id": "[..]", "source_ip": "127.0.0.1"}, "task": "hookwise.process_webhook"}
+ {"args": ["cfg-alpha-0000000000000000000000000000000000000000000000000001", {"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}, "[..]"], "kwargs": {"headers": {"Accept": "*/*", "Content-Length": "58", "Content-Type": "application/json", "Host": "127.0.0.1:43639", "User-Agent": "hookwise-harness/1"}, "log_id": "[..]", "source_ip": "127.0.0.1"}, "task": "hookwise.process_webhook"}
```

### 047-2fa-disable-wrong-password

Arguments: `POST /settings/2fa/disable`

at effects, line 17, column 237, char 1010: expected "….1\",\"headers\":{\"⟨H⟩ost\":\"127.0.0.1:", got "….1\",\"headers\":{\"⟨C⟩ontent-Type\":\"ap…"

effects:

```diff
  ⋮
  ## table customer_webhook
  ## table customer_webhook_delivery
  ## table delivery_outbox
- <uuid>	<uuid>	hookwise.process_webhook	{"config_id":"cfg-alpha-0000000000000000000000000000000000000000000000000001","data":{"heartbeat":{"status":0},"monitor":{"name":"web-1"}},"request_id":"<uuid>","source_ip":"127.0.0.1","headers":{"Host":"127.0.0.1:[..]","Connection":"close","Content-Type":"application/json","User-Agent":"hookwise-harness/1","Content-Length":"58"},"log_id":"<uuid>"}	dispatched	1	\N	<ts>	<ts>
+ <uuid>	<uuid>	hookwise.process_webhook	{"config_id":"cfg-alpha-0000000000000000000000000000000000000000000000000001","data":{"heartbeat":{"status":0},"monitor":{"name":"web-1"}},"request_id":"<uuid>","source_ip":"127.0.0.1","headers":{"Content-Type":"application/json","User-Agent":"hookwise-harness/1","Accept":"*/*","Host":"127.0.0.1:43639","Content-Length":"58"},"log_id":"<uuid>"}	dispatched	1	\N	<ts>	<ts>
  ## table endpoint_tag
  ## table endpoint_tag_association
  ## table event_annotation
  ⋮
  cfg-alpha-0000000000000000000000000000000000000000000000000001	Alpha uptime	fernet(alpha-bearer-token-0001)	ACME	Service Board	New	\N	\N	\N	Priority 3	heartbeat.status	0	1	\N	\N	\N	\N	\N	\N	<ts>	\N	True	False	\N	\N	False	1	\N	False	True	False	OK	\N	\N	\N	\N	False	24	\N	\N	\N	60	True	5	1	300	False	\N	\N	60	\N	False	\N	\N	\N	True	True
  cfg-bravo-0000000000000000000000000000000000000000000000000002	Bravo backups	fernet(bravo-bearer-token-0002)	\N	\N	\N	\N	\N	\N	\N	heartbeat.status	0	1	\N	\N	[{"path": "$.monitor.name", "regex": "^db-(?=prod)", "overrides": {"priority": "Priority 1"}, "stop_processing": true}]	\N	10.0.0.0/8	\N	<ts>	\N	True	False	\N	\N	False	2	\N	False	True	False	OK	\N	\N	\N	\N	False	24	\N	\N	\N	60	True	5	1	300	False	\N	\N	60	\N	False	\N	\N	\N	True	True
  ## table webhook_log
- <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}	queued	\N	\N	<ts>	\N	{"Host": "127.0.0.1:[..]", "Connection": "close", "Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Content-Length": "58"}	\N	\N	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
- <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"rejected_body_sha256": "cb755fc252d5f15a58e660e781a8099fa5e0f3d84fba9d0f0356f6020a2cdf99", "rejected_body_bytes": 28, "preview": "{\"heartbeat\": {\"status\": 0}}", "preview_truncated": false}	failed	Missing Bearer Token	\N	<ts>	\N	{"Host": "127.0.0.1:[..]", "Connection": "close", "Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Content-Length": "28"}	\N	0.0	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	<ts>	\N	request_rejected	\N	\N	\N	\N	\N
+ <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}	queued	\N	\N	<ts>	\N	{"Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Accept": "*/*", "Host": "127.0.0.1:43639", "Content-Length": "58"}	\N	\N	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
+ <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"rejected_body_sha256": "cb755fc252d5f15a58e660e781a8099fa5e0f3d84fba9d0f0356f6020a2cdf99", "rejected_body_bytes": 28, "preview": "{\"heartbeat\": {\"status\": 0}}", "preview_truncated": false}	failed	Missing Bearer Token	\N	<ts>	\N	{"Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Accept": "*/*", "Host": "127.0.0.1:43639", "Content-Length": "28"}	\N	0.0	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	<ts>	\N	request_rejected	\N	\N	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	req-0000	{"heartbeat": {"status": 0}, "monitor": {"name": "web-0"}, "msg": "\u00dcn\u00efc\u00f8d\u00e9 \u2713"}	processed	\N	1000	<ts>	create	{"Content-Type": "application/json"}	\N	\N	203.0.113.7	0	\N	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	req-0001	{"heartbeat": {"status": 1}, "monitor": {"name": "web-1"}, "msg": "\u00dcn\u00efc\u00f8d\u00e9 \u2713"}	failed	\N	\N	<ts>	\N	{"Content-Type": "application/json"}	\N	\N	203.0.113.7	0	\N	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	req-0002	{"heartbeat": {"status": 0}, "monitor": {"name": "web-2"}, "msg": "\u00dcn\u00efc\u00f8d\u00e9 \u2713"}	dlq	\N	\N	<ts>	\N	{"Content-Type": "application/json"}	\N	\N	203.0.113.7	0	\N	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
  ⋮
  hookwise:user-sessions:[..] set expiring ["<sid>"]
  hookwise:user-sessions:[..] set expiring ["<sid>"]
  ## queued jobs
- {"args": ["cfg-alpha-0000000000000000000000000000000000000000000000000001", {"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}, "[..]"], "kwargs": {"headers": {"Connection": "close", "Content-Length": "58", "Content-Type": "application/json", "Host": "127.0.0.1:[..]", "User-Agent": "hookwise-harness/1"}, "log_id": "[..]", "source_ip": "127.0.0.1"}, "task": "hookwise.process_webhook"}
+ {"args": ["cfg-alpha-0000000000000000000000000000000000000000000000000001", {"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}, "[..]"], "kwargs": {"headers": {"Accept": "*/*", "Content-Length": "58", "Content-Type": "application/json", "Host": "127.0.0.1:43639", "User-Agent": "hookwise-harness/1"}, "log_id": "[..]", "source_ip": "127.0.0.1"}, "task": "hookwise.process_webhook"}
```

### 048-revoke-own-unknown-session

Arguments: `POST /settings/account/sessions/nope/revoke`

at effects, line 17, column 237, char 1010: expected "….1\",\"headers\":{\"⟨H⟩ost\":\"127.0.0.1:", got "….1\",\"headers\":{\"⟨C⟩ontent-Type\":\"ap…"

effects:

```diff
  ⋮
  ## table customer_webhook
  ## table customer_webhook_delivery
  ## table delivery_outbox
- <uuid>	<uuid>	hookwise.process_webhook	{"config_id":"cfg-alpha-0000000000000000000000000000000000000000000000000001","data":{"heartbeat":{"status":0},"monitor":{"name":"web-1"}},"request_id":"<uuid>","source_ip":"127.0.0.1","headers":{"Host":"127.0.0.1:[..]","Connection":"close","Content-Type":"application/json","User-Agent":"hookwise-harness/1","Content-Length":"58"},"log_id":"<uuid>"}	dispatched	1	\N	<ts>	<ts>
+ <uuid>	<uuid>	hookwise.process_webhook	{"config_id":"cfg-alpha-0000000000000000000000000000000000000000000000000001","data":{"heartbeat":{"status":0},"monitor":{"name":"web-1"}},"request_id":"<uuid>","source_ip":"127.0.0.1","headers":{"Content-Type":"application/json","User-Agent":"hookwise-harness/1","Accept":"*/*","Host":"127.0.0.1:43639","Content-Length":"58"},"log_id":"<uuid>"}	dispatched	1	\N	<ts>	<ts>
  ## table endpoint_tag
  ## table endpoint_tag_association
  ## table event_annotation
  ⋮
  cfg-alpha-0000000000000000000000000000000000000000000000000001	Alpha uptime	fernet(alpha-bearer-token-0001)	ACME	Service Board	New	\N	\N	\N	Priority 3	heartbeat.status	0	1	\N	\N	\N	\N	\N	\N	<ts>	\N	True	False	\N	\N	False	1	\N	False	True	False	OK	\N	\N	\N	\N	False	24	\N	\N	\N	60	True	5	1	300	False	\N	\N	60	\N	False	\N	\N	\N	True	True
  cfg-bravo-0000000000000000000000000000000000000000000000000002	Bravo backups	fernet(bravo-bearer-token-0002)	\N	\N	\N	\N	\N	\N	\N	heartbeat.status	0	1	\N	\N	[{"path": "$.monitor.name", "regex": "^db-(?=prod)", "overrides": {"priority": "Priority 1"}, "stop_processing": true}]	\N	10.0.0.0/8	\N	<ts>	\N	True	False	\N	\N	False	2	\N	False	True	False	OK	\N	\N	\N	\N	False	24	\N	\N	\N	60	True	5	1	300	False	\N	\N	60	\N	False	\N	\N	\N	True	True
  ## table webhook_log
- <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}	queued	\N	\N	<ts>	\N	{"Host": "127.0.0.1:[..]", "Connection": "close", "Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Content-Length": "58"}	\N	\N	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
- <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"rejected_body_sha256": "cb755fc252d5f15a58e660e781a8099fa5e0f3d84fba9d0f0356f6020a2cdf99", "rejected_body_bytes": 28, "preview": "{\"heartbeat\": {\"status\": 0}}", "preview_truncated": false}	failed	Missing Bearer Token	\N	<ts>	\N	{"Host": "127.0.0.1:[..]", "Connection": "close", "Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Content-Length": "28"}	\N	0.0	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	<ts>	\N	request_rejected	\N	\N	\N	\N	\N
+ <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}	queued	\N	\N	<ts>	\N	{"Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Accept": "*/*", "Host": "127.0.0.1:43639", "Content-Length": "58"}	\N	\N	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
+ <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"rejected_body_sha256": "cb755fc252d5f15a58e660e781a8099fa5e0f3d84fba9d0f0356f6020a2cdf99", "rejected_body_bytes": 28, "preview": "{\"heartbeat\": {\"status\": 0}}", "preview_truncated": false}	failed	Missing Bearer Token	\N	<ts>	\N	{"Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Accept": "*/*", "Host": "127.0.0.1:43639", "Content-Length": "28"}	\N	0.0	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	<ts>	\N	request_rejected	\N	\N	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	req-0000	{"heartbeat": {"status": 0}, "monitor": {"name": "web-0"}, "msg": "\u00dcn\u00efc\u00f8d\u00e9 \u2713"}	processed	\N	1000	<ts>	create	{"Content-Type": "application/json"}	\N	\N	203.0.113.7	0	\N	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	req-0001	{"heartbeat": {"status": 1}, "monitor": {"name": "web-1"}, "msg": "\u00dcn\u00efc\u00f8d\u00e9 \u2713"}	failed	\N	\N	<ts>	\N	{"Content-Type": "application/json"}	\N	\N	203.0.113.7	0	\N	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	req-0002	{"heartbeat": {"status": 0}, "monitor": {"name": "web-2"}, "msg": "\u00dcn\u00efc\u00f8d\u00e9 \u2713"}	dlq	\N	\N	<ts>	\N	{"Content-Type": "application/json"}	\N	\N	203.0.113.7	0	\N	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
  ⋮
  hookwise:user-sessions:[..] set expiring ["<sid>"]
  hookwise:user-sessions:[..] set expiring ["<sid>"]
  ## queued jobs
- {"args": ["cfg-alpha-0000000000000000000000000000000000000000000000000001", {"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}, "[..]"], "kwargs": {"headers": {"Connection": "close", "Content-Length": "58", "Content-Type": "application/json", "Host": "127.0.0.1:[..]", "User-Agent": "hookwise-harness/1"}, "log_id": "[..]", "source_ip": "127.0.0.1"}, "task": "hookwise.process_webhook"}
+ {"args": ["cfg-alpha-0000000000000000000000000000000000000000000000000001", {"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}, "[..]"], "kwargs": {"headers": {"Accept": "*/*", "Content-Length": "58", "Content-Type": "application/json", "Host": "127.0.0.1:43639", "User-Agent": "hookwise-harness/1"}, "log_id": "[..]", "source_ip": "127.0.0.1"}, "task": "hookwise.process_webhook"}
```

### 049-account-settings-anon

Arguments: `GET /settings/account`

at effects, line 17, column 237, char 1010: expected "….1\",\"headers\":{\"⟨H⟩ost\":\"127.0.0.1:", got "….1\",\"headers\":{\"⟨C⟩ontent-Type\":\"ap…"

effects:

```diff
  ⋮
  ## table customer_webhook
  ## table customer_webhook_delivery
  ## table delivery_outbox
- <uuid>	<uuid>	hookwise.process_webhook	{"config_id":"cfg-alpha-0000000000000000000000000000000000000000000000000001","data":{"heartbeat":{"status":0},"monitor":{"name":"web-1"}},"request_id":"<uuid>","source_ip":"127.0.0.1","headers":{"Host":"127.0.0.1:[..]","Connection":"close","Content-Type":"application/json","User-Agent":"hookwise-harness/1","Content-Length":"58"},"log_id":"<uuid>"}	dispatched	1	\N	<ts>	<ts>
+ <uuid>	<uuid>	hookwise.process_webhook	{"config_id":"cfg-alpha-0000000000000000000000000000000000000000000000000001","data":{"heartbeat":{"status":0},"monitor":{"name":"web-1"}},"request_id":"<uuid>","source_ip":"127.0.0.1","headers":{"Content-Type":"application/json","User-Agent":"hookwise-harness/1","Accept":"*/*","Host":"127.0.0.1:43639","Content-Length":"58"},"log_id":"<uuid>"}	dispatched	1	\N	<ts>	<ts>
  ## table endpoint_tag
  ## table endpoint_tag_association
  ## table event_annotation
  ⋮
  cfg-alpha-0000000000000000000000000000000000000000000000000001	Alpha uptime	fernet(alpha-bearer-token-0001)	ACME	Service Board	New	\N	\N	\N	Priority 3	heartbeat.status	0	1	\N	\N	\N	\N	\N	\N	<ts>	\N	True	False	\N	\N	False	1	\N	False	True	False	OK	\N	\N	\N	\N	False	24	\N	\N	\N	60	True	5	1	300	False	\N	\N	60	\N	False	\N	\N	\N	True	True
  cfg-bravo-0000000000000000000000000000000000000000000000000002	Bravo backups	fernet(bravo-bearer-token-0002)	\N	\N	\N	\N	\N	\N	\N	heartbeat.status	0	1	\N	\N	[{"path": "$.monitor.name", "regex": "^db-(?=prod)", "overrides": {"priority": "Priority 1"}, "stop_processing": true}]	\N	10.0.0.0/8	\N	<ts>	\N	True	False	\N	\N	False	2	\N	False	True	False	OK	\N	\N	\N	\N	False	24	\N	\N	\N	60	True	5	1	300	False	\N	\N	60	\N	False	\N	\N	\N	True	True
  ## table webhook_log
- <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}	queued	\N	\N	<ts>	\N	{"Host": "127.0.0.1:[..]", "Connection": "close", "Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Content-Length": "58"}	\N	\N	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
- <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"rejected_body_sha256": "cb755fc252d5f15a58e660e781a8099fa5e0f3d84fba9d0f0356f6020a2cdf99", "rejected_body_bytes": 28, "preview": "{\"heartbeat\": {\"status\": 0}}", "preview_truncated": false}	failed	Missing Bearer Token	\N	<ts>	\N	{"Host": "127.0.0.1:[..]", "Connection": "close", "Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Content-Length": "28"}	\N	0.0	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	<ts>	\N	request_rejected	\N	\N	\N	\N	\N
+ <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}	queued	\N	\N	<ts>	\N	{"Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Accept": "*/*", "Host": "127.0.0.1:43639", "Content-Length": "58"}	\N	\N	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
+ <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"rejected_body_sha256": "cb755fc252d5f15a58e660e781a8099fa5e0f3d84fba9d0f0356f6020a2cdf99", "rejected_body_bytes": 28, "preview": "{\"heartbeat\": {\"status\": 0}}", "preview_truncated": false}	failed	Missing Bearer Token	\N	<ts>	\N	{"Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Accept": "*/*", "Host": "127.0.0.1:43639", "Content-Length": "28"}	\N	0.0	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	<ts>	\N	request_rejected	\N	\N	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	req-0000	{"heartbeat": {"status": 0}, "monitor": {"name": "web-0"}, "msg": "\u00dcn\u00efc\u00f8d\u00e9 \u2713"}	processed	\N	1000	<ts>	create	{"Content-Type": "application/json"}	\N	\N	203.0.113.7	0	\N	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	req-0001	{"heartbeat": {"status": 1}, "monitor": {"name": "web-1"}, "msg": "\u00dcn\u00efc\u00f8d\u00e9 \u2713"}	failed	\N	\N	<ts>	\N	{"Content-Type": "application/json"}	\N	\N	203.0.113.7	0	\N	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	req-0002	{"heartbeat": {"status": 0}, "monitor": {"name": "web-2"}, "msg": "\u00dcn\u00efc\u00f8d\u00e9 \u2713"}	dlq	\N	\N	<ts>	\N	{"Content-Type": "application/json"}	\N	\N	203.0.113.7	0	\N	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
  ⋮
  hookwise:user-sessions:[..] set expiring ["<sid>"]
  hookwise:user-sessions:[..] set expiring ["<sid>"]
  ## queued jobs
- {"args": ["cfg-alpha-0000000000000000000000000000000000000000000000000001", {"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}, "[..]"], "kwargs": {"headers": {"Connection": "close", "Content-Length": "58", "Content-Type": "application/json", "Host": "127.0.0.1:[..]", "User-Agent": "hookwise-harness/1"}, "log_id": "[..]", "source_ip": "127.0.0.1"}, "task": "hookwise.process_webhook"}
+ {"args": ["cfg-alpha-0000000000000000000000000000000000000000000000000001", {"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}, "[..]"], "kwargs": {"headers": {"Accept": "*/*", "Content-Length": "58", "Content-Type": "application/json", "Host": "127.0.0.1:43639", "User-Agent": "hookwise-harness/1"}, "log_id": "[..]", "source_ip": "127.0.0.1"}, "task": "hookwise.process_webhook"}
```

### 050-logout-get-not-allowed

Arguments: `GET /logout`

at effects, line 17, column 237, char 1010: expected "….1\",\"headers\":{\"⟨H⟩ost\":\"127.0.0.1:", got "….1\",\"headers\":{\"⟨C⟩ontent-Type\":\"ap…"

effects:

```diff
  ⋮
  ## table customer_webhook
  ## table customer_webhook_delivery
  ## table delivery_outbox
- <uuid>	<uuid>	hookwise.process_webhook	{"config_id":"cfg-alpha-0000000000000000000000000000000000000000000000000001","data":{"heartbeat":{"status":0},"monitor":{"name":"web-1"}},"request_id":"<uuid>","source_ip":"127.0.0.1","headers":{"Host":"127.0.0.1:[..]","Connection":"close","Content-Type":"application/json","User-Agent":"hookwise-harness/1","Content-Length":"58"},"log_id":"<uuid>"}	dispatched	1	\N	<ts>	<ts>
+ <uuid>	<uuid>	hookwise.process_webhook	{"config_id":"cfg-alpha-0000000000000000000000000000000000000000000000000001","data":{"heartbeat":{"status":0},"monitor":{"name":"web-1"}},"request_id":"<uuid>","source_ip":"127.0.0.1","headers":{"Content-Type":"application/json","User-Agent":"hookwise-harness/1","Accept":"*/*","Host":"127.0.0.1:43639","Content-Length":"58"},"log_id":"<uuid>"}	dispatched	1	\N	<ts>	<ts>
  ## table endpoint_tag
  ## table endpoint_tag_association
  ## table event_annotation
  ⋮
  cfg-alpha-0000000000000000000000000000000000000000000000000001	Alpha uptime	fernet(alpha-bearer-token-0001)	ACME	Service Board	New	\N	\N	\N	Priority 3	heartbeat.status	0	1	\N	\N	\N	\N	\N	\N	<ts>	\N	True	False	\N	\N	False	1	\N	False	True	False	OK	\N	\N	\N	\N	False	24	\N	\N	\N	60	True	5	1	300	False	\N	\N	60	\N	False	\N	\N	\N	True	True
  cfg-bravo-0000000000000000000000000000000000000000000000000002	Bravo backups	fernet(bravo-bearer-token-0002)	\N	\N	\N	\N	\N	\N	\N	heartbeat.status	0	1	\N	\N	[{"path": "$.monitor.name", "regex": "^db-(?=prod)", "overrides": {"priority": "Priority 1"}, "stop_processing": true}]	\N	10.0.0.0/8	\N	<ts>	\N	True	False	\N	\N	False	2	\N	False	True	False	OK	\N	\N	\N	\N	False	24	\N	\N	\N	60	True	5	1	300	False	\N	\N	60	\N	False	\N	\N	\N	True	True
  ## table webhook_log
- <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}	queued	\N	\N	<ts>	\N	{"Host": "127.0.0.1:[..]", "Connection": "close", "Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Content-Length": "58"}	\N	\N	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
- <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"rejected_body_sha256": "cb755fc252d5f15a58e660e781a8099fa5e0f3d84fba9d0f0356f6020a2cdf99", "rejected_body_bytes": 28, "preview": "{\"heartbeat\": {\"status\": 0}}", "preview_truncated": false}	failed	Missing Bearer Token	\N	<ts>	\N	{"Host": "127.0.0.1:[..]", "Connection": "close", "Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Content-Length": "28"}	\N	0.0	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	<ts>	\N	request_rejected	\N	\N	\N	\N	\N
+ <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}	queued	\N	\N	<ts>	\N	{"Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Accept": "*/*", "Host": "127.0.0.1:43639", "Content-Length": "58"}	\N	\N	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
+ <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"rejected_body_sha256": "cb755fc252d5f15a58e660e781a8099fa5e0f3d84fba9d0f0356f6020a2cdf99", "rejected_body_bytes": 28, "preview": "{\"heartbeat\": {\"status\": 0}}", "preview_truncated": false}	failed	Missing Bearer Token	\N	<ts>	\N	{"Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Accept": "*/*", "Host": "127.0.0.1:43639", "Content-Length": "28"}	\N	0.0	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	<ts>	\N	request_rejected	\N	\N	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	req-0000	{"heartbeat": {"status": 0}, "monitor": {"name": "web-0"}, "msg": "\u00dcn\u00efc\u00f8d\u00e9 \u2713"}	processed	\N	1000	<ts>	create	{"Content-Type": "application/json"}	\N	\N	203.0.113.7	0	\N	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	req-0001	{"heartbeat": {"status": 1}, "monitor": {"name": "web-1"}, "msg": "\u00dcn\u00efc\u00f8d\u00e9 \u2713"}	failed	\N	\N	<ts>	\N	{"Content-Type": "application/json"}	\N	\N	203.0.113.7	0	\N	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	req-0002	{"heartbeat": {"status": 0}, "monitor": {"name": "web-2"}, "msg": "\u00dcn\u00efc\u00f8d\u00e9 \u2713"}	dlq	\N	\N	<ts>	\N	{"Content-Type": "application/json"}	\N	\N	203.0.113.7	0	\N	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
  ⋮
  hookwise:user-sessions:[..] set expiring ["<sid>"]
  hookwise:user-sessions:[..] set expiring ["<sid>"]
  ## queued jobs
- {"args": ["cfg-alpha-0000000000000000000000000000000000000000000000000001", {"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}, "[..]"], "kwargs": {"headers": {"Connection": "close", "Content-Length": "58", "Content-Type": "application/json", "Host": "127.0.0.1:[..]", "User-Agent": "hookwise-harness/1"}, "log_id": "[..]", "source_ip": "127.0.0.1"}, "task": "hookwise.process_webhook"}
+ {"args": ["cfg-alpha-0000000000000000000000000000000000000000000000000001", {"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}, "[..]"], "kwargs": {"headers": {"Accept": "*/*", "Content-Length": "58", "Content-Type": "application/json", "Host": "127.0.0.1:43639", "User-Agent": "hookwise-harness/1"}, "log_id": "[..]", "source_ip": "127.0.0.1"}, "task": "hookwise.process_webhook"}
```

### 051-account-settings-json-anon

Arguments: `GET /settings/account`

at effects, line 17, column 237, char 1010: expected "….1\",\"headers\":{\"⟨H⟩ost\":\"127.0.0.1:", got "….1\",\"headers\":{\"⟨C⟩ontent-Type\":\"ap…"

effects:

```diff
  ⋮
  ## table customer_webhook
  ## table customer_webhook_delivery
  ## table delivery_outbox
- <uuid>	<uuid>	hookwise.process_webhook	{"config_id":"cfg-alpha-0000000000000000000000000000000000000000000000000001","data":{"heartbeat":{"status":0},"monitor":{"name":"web-1"}},"request_id":"<uuid>","source_ip":"127.0.0.1","headers":{"Host":"127.0.0.1:[..]","Connection":"close","Content-Type":"application/json","User-Agent":"hookwise-harness/1","Content-Length":"58"},"log_id":"<uuid>"}	dispatched	1	\N	<ts>	<ts>
+ <uuid>	<uuid>	hookwise.process_webhook	{"config_id":"cfg-alpha-0000000000000000000000000000000000000000000000000001","data":{"heartbeat":{"status":0},"monitor":{"name":"web-1"}},"request_id":"<uuid>","source_ip":"127.0.0.1","headers":{"Content-Type":"application/json","User-Agent":"hookwise-harness/1","Accept":"*/*","Host":"127.0.0.1:43639","Content-Length":"58"},"log_id":"<uuid>"}	dispatched	1	\N	<ts>	<ts>
  ## table endpoint_tag
  ## table endpoint_tag_association
  ## table event_annotation
  ⋮
  cfg-alpha-0000000000000000000000000000000000000000000000000001	Alpha uptime	fernet(alpha-bearer-token-0001)	ACME	Service Board	New	\N	\N	\N	Priority 3	heartbeat.status	0	1	\N	\N	\N	\N	\N	\N	<ts>	\N	True	False	\N	\N	False	1	\N	False	True	False	OK	\N	\N	\N	\N	False	24	\N	\N	\N	60	True	5	1	300	False	\N	\N	60	\N	False	\N	\N	\N	True	True
  cfg-bravo-0000000000000000000000000000000000000000000000000002	Bravo backups	fernet(bravo-bearer-token-0002)	\N	\N	\N	\N	\N	\N	\N	heartbeat.status	0	1	\N	\N	[{"path": "$.monitor.name", "regex": "^db-(?=prod)", "overrides": {"priority": "Priority 1"}, "stop_processing": true}]	\N	10.0.0.0/8	\N	<ts>	\N	True	False	\N	\N	False	2	\N	False	True	False	OK	\N	\N	\N	\N	False	24	\N	\N	\N	60	True	5	1	300	False	\N	\N	60	\N	False	\N	\N	\N	True	True
  ## table webhook_log
- <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}	queued	\N	\N	<ts>	\N	{"Host": "127.0.0.1:[..]", "Connection": "close", "Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Content-Length": "58"}	\N	\N	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
- <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"rejected_body_sha256": "cb755fc252d5f15a58e660e781a8099fa5e0f3d84fba9d0f0356f6020a2cdf99", "rejected_body_bytes": 28, "preview": "{\"heartbeat\": {\"status\": 0}}", "preview_truncated": false}	failed	Missing Bearer Token	\N	<ts>	\N	{"Host": "127.0.0.1:[..]", "Connection": "close", "Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Content-Length": "28"}	\N	0.0	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	<ts>	\N	request_rejected	\N	\N	\N	\N	\N
+ <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}	queued	\N	\N	<ts>	\N	{"Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Accept": "*/*", "Host": "127.0.0.1:43639", "Content-Length": "58"}	\N	\N	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
+ <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"rejected_body_sha256": "cb755fc252d5f15a58e660e781a8099fa5e0f3d84fba9d0f0356f6020a2cdf99", "rejected_body_bytes": 28, "preview": "{\"heartbeat\": {\"status\": 0}}", "preview_truncated": false}	failed	Missing Bearer Token	\N	<ts>	\N	{"Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Accept": "*/*", "Host": "127.0.0.1:43639", "Content-Length": "28"}	\N	0.0	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	<ts>	\N	request_rejected	\N	\N	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	req-0000	{"heartbeat": {"status": 0}, "monitor": {"name": "web-0"}, "msg": "\u00dcn\u00efc\u00f8d\u00e9 \u2713"}	processed	\N	1000	<ts>	create	{"Content-Type": "application/json"}	\N	\N	203.0.113.7	0	\N	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	req-0001	{"heartbeat": {"status": 1}, "monitor": {"name": "web-1"}, "msg": "\u00dcn\u00efc\u00f8d\u00e9 \u2713"}	failed	\N	\N	<ts>	\N	{"Content-Type": "application/json"}	\N	\N	203.0.113.7	0	\N	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	req-0002	{"heartbeat": {"status": 0}, "monitor": {"name": "web-2"}, "msg": "\u00dcn\u00efc\u00f8d\u00e9 \u2713"}	dlq	\N	\N	<ts>	\N	{"Content-Type": "application/json"}	\N	\N	203.0.113.7	0	\N	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
  ⋮
  hookwise:user-sessions:[..] set expiring ["<sid>"]
  hookwise:user-sessions:[..] set expiring ["<sid>"]
  ## queued jobs
- {"args": ["cfg-alpha-0000000000000000000000000000000000000000000000000001", {"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}, "[..]"], "kwargs": {"headers": {"Connection": "close", "Content-Length": "58", "Content-Type": "application/json", "Host": "127.0.0.1:[..]", "User-Agent": "hookwise-harness/1"}, "log_id": "[..]", "source_ip": "127.0.0.1"}, "task": "hookwise.process_webhook"}
+ {"args": ["cfg-alpha-0000000000000000000000000000000000000000000000000001", {"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}, "[..]"], "kwargs": {"headers": {"Accept": "*/*", "Content-Length": "58", "Content-Type": "application/json", "Host": "127.0.0.1:43639", "User-Agent": "hookwise-harness/1"}, "log_id": "[..]", "source_ip": "127.0.0.1"}, "task": "hookwise.process_webhook"}
```

### 052-login-success

Arguments: `POST /login`

at effects, line 18, column 237, char 1064: expected "….1\",\"headers\":{\"⟨H⟩ost\":\"127.0.0.1:", got "….1\",\"headers\":{\"⟨C⟩ontent-Type\":\"ap…"

effects:

```diff
  ⋮
  ## table customer_webhook
  ## table customer_webhook_delivery
  ## table delivery_outbox
- <uuid>	<uuid>	hookwise.process_webhook	{"config_id":"cfg-alpha-0000000000000000000000000000000000000000000000000001","data":{"heartbeat":{"status":0},"monitor":{"name":"web-1"}},"request_id":"<uuid>","source_ip":"127.0.0.1","headers":{"Host":"127.0.0.1:[..]","Connection":"close","Content-Type":"application/json","User-Agent":"hookwise-harness/1","Content-Length":"58"},"log_id":"<uuid>"}	dispatched	1	\N	<ts>	<ts>
+ <uuid>	<uuid>	hookwise.process_webhook	{"config_id":"cfg-alpha-0000000000000000000000000000000000000000000000000001","data":{"heartbeat":{"status":0},"monitor":{"name":"web-1"}},"request_id":"<uuid>","source_ip":"127.0.0.1","headers":{"Content-Type":"application/json","User-Agent":"hookwise-harness/1","Accept":"*/*","Host":"127.0.0.1:43639","Content-Length":"58"},"log_id":"<uuid>"}	dispatched	1	\N	<ts>	<ts>
  ## table endpoint_tag
  ## table endpoint_tag_association
  ## table event_annotation
  ⋮
  cfg-alpha-0000000000000000000000000000000000000000000000000001	Alpha uptime	fernet(alpha-bearer-token-0001)	ACME	Service Board	New	\N	\N	\N	Priority 3	heartbeat.status	0	1	\N	\N	\N	\N	\N	\N	<ts>	\N	True	False	\N	\N	False	1	\N	False	True	False	OK	\N	\N	\N	\N	False	24	\N	\N	\N	60	True	5	1	300	False	\N	\N	60	\N	False	\N	\N	\N	True	True
  cfg-bravo-0000000000000000000000000000000000000000000000000002	Bravo backups	fernet(bravo-bearer-token-0002)	\N	\N	\N	\N	\N	\N	\N	heartbeat.status	0	1	\N	\N	[{"path": "$.monitor.name", "regex": "^db-(?=prod)", "overrides": {"priority": "Priority 1"}, "stop_processing": true}]	\N	10.0.0.0/8	\N	<ts>	\N	True	False	\N	\N	False	2	\N	False	True	False	OK	\N	\N	\N	\N	False	24	\N	\N	\N	60	True	5	1	300	False	\N	\N	60	\N	False	\N	\N	\N	True	True
  ## table webhook_log
- <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}	queued	\N	\N	<ts>	\N	{"Host": "127.0.0.1:[..]", "Connection": "close", "Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Content-Length": "58"}	\N	\N	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
- <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"rejected_body_sha256": "cb755fc252d5f15a58e660e781a8099fa5e0f3d84fba9d0f0356f6020a2cdf99", "rejected_body_bytes": 28, "preview": "{\"heartbeat\": {\"status\": 0}}", "preview_truncated": false}	failed	Missing Bearer Token	\N	<ts>	\N	{"Host": "127.0.0.1:[..]", "Connection": "close", "Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Content-Length": "28"}	\N	0.0	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	<ts>	\N	request_rejected	\N	\N	\N	\N	\N
+ <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}	queued	\N	\N	<ts>	\N	{"Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Accept": "*/*", "Host": "127.0.0.1:43639", "Content-Length": "58"}	\N	\N	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
+ <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"rejected_body_sha256": "cb755fc252d5f15a58e660e781a8099fa5e0f3d84fba9d0f0356f6020a2cdf99", "rejected_body_bytes": 28, "preview": "{\"heartbeat\": {\"status\": 0}}", "preview_truncated": false}	failed	Missing Bearer Token	\N	<ts>	\N	{"Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Accept": "*/*", "Host": "127.0.0.1:43639", "Content-Length": "28"}	\N	0.0	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	<ts>	\N	request_rejected	\N	\N	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	req-0000	{"heartbeat": {"status": 0}, "monitor": {"name": "web-0"}, "msg": "\u00dcn\u00efc\u00f8d\u00e9 \u2713"}	processed	\N	1000	<ts>	create	{"Content-Type": "application/json"}	\N	\N	203.0.113.7	0	\N	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	req-0001	{"heartbeat": {"status": 1}, "monitor": {"name": "web-1"}, "msg": "\u00dcn\u00efc\u00f8d\u00e9 \u2713"}	failed	\N	\N	<ts>	\N	{"Content-Type": "application/json"}	\N	\N	203.0.113.7	0	\N	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	req-0002	{"heartbeat": {"status": 0}, "monitor": {"name": "web-2"}, "msg": "\u00dcn\u00efc\u00f8d\u00e9 \u2713"}	dlq	\N	\N	<ts>	\N	{"Content-Type": "application/json"}	\N	\N	203.0.113.7	0	\N	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
  ⋮
  hookwise:user-sessions:[..] set expiring ["<sid>"]
  hookwise:user-sessions:[..] set expiring ["<sid>"]
  ## queued jobs
- {"args": ["cfg-alpha-0000000000000000000000000000000000000000000000000001", {"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}, "[..]"], "kwargs": {"headers": {"Connection": "close", "Content-Length": "58", "Content-Type": "application/json", "Host": "127.0.0.1:[..]", "User-Agent": "hookwise-harness/1"}, "log_id": "[..]", "source_ip": "127.0.0.1"}, "task": "hookwise.process_webhook"}
+ {"args": ["cfg-alpha-0000000000000000000000000000000000000000000000000001", {"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}, "[..]"], "kwargs": {"headers": {"Accept": "*/*", "Content-Length": "58", "Content-Type": "application/json", "Host": "127.0.0.1:43639", "User-Agent": "hookwise-harness/1"}, "log_id": "[..]", "source_ip": "127.0.0.1"}, "task": "hookwise.process_webhook"}
```

### 800-dry-run-anon

Arguments: `POST /endpoint/dry-run/cfg-alpha-0000000000000000000000000000000000000000000000000001`

at effects, line 18, column 237, char 1064: expected "….1\",\"headers\":{\"⟨H⟩ost\":\"127.0.0.1:", got "….1\",\"headers\":{\"⟨C⟩ontent-Type\":\"ap…"

effects:

```diff
  ⋮
  ## table customer_webhook
  ## table customer_webhook_delivery
  ## table delivery_outbox
- <uuid>	<uuid>	hookwise.process_webhook	{"config_id":"cfg-alpha-0000000000000000000000000000000000000000000000000001","data":{"heartbeat":{"status":0},"monitor":{"name":"web-1"}},"request_id":"<uuid>","source_ip":"127.0.0.1","headers":{"Host":"127.0.0.1:[..]","Connection":"close","Content-Type":"application/json","User-Agent":"hookwise-harness/1","Content-Length":"58"},"log_id":"<uuid>"}	dispatched	1	\N	<ts>	<ts>
+ <uuid>	<uuid>	hookwise.process_webhook	{"config_id":"cfg-alpha-0000000000000000000000000000000000000000000000000001","data":{"heartbeat":{"status":0},"monitor":{"name":"web-1"}},"request_id":"<uuid>","source_ip":"127.0.0.1","headers":{"Content-Type":"application/json","User-Agent":"hookwise-harness/1","Accept":"*/*","Host":"127.0.0.1:43639","Content-Length":"58"},"log_id":"<uuid>"}	dispatched	1	\N	<ts>	<ts>
  ## table endpoint_tag
  ## table endpoint_tag_association
  ## table event_annotation
  ⋮
  cfg-alpha-0000000000000000000000000000000000000000000000000001	Alpha uptime	fernet(alpha-bearer-token-0001)	ACME	Service Board	New	\N	\N	\N	Priority 3	heartbeat.status	0	1	\N	\N	\N	\N	\N	\N	<ts>	\N	True	False	\N	\N	False	1	\N	False	True	False	OK	\N	\N	\N	\N	False	24	\N	\N	\N	60	True	5	1	300	False	\N	\N	60	\N	False	\N	\N	\N	True	True
  cfg-bravo-0000000000000000000000000000000000000000000000000002	Bravo backups	fernet(bravo-bearer-token-0002)	\N	\N	\N	\N	\N	\N	\N	heartbeat.status	0	1	\N	\N	[{"path": "$.monitor.name", "regex": "^db-(?=prod)", "overrides": {"priority": "Priority 1"}, "stop_processing": true}]	\N	10.0.0.0/8	\N	<ts>	\N	True	False	\N	\N	False	2	\N	False	True	False	OK	\N	\N	\N	\N	False	24	\N	\N	\N	60	True	5	1	300	False	\N	\N	60	\N	False	\N	\N	\N	True	True
  ## table webhook_log
- <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}	queued	\N	\N	<ts>	\N	{"Host": "127.0.0.1:[..]", "Connection": "close", "Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Content-Length": "58"}	\N	\N	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
- <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"rejected_body_sha256": "cb755fc252d5f15a58e660e781a8099fa5e0f3d84fba9d0f0356f6020a2cdf99", "rejected_body_bytes": 28, "preview": "{\"heartbeat\": {\"status\": 0}}", "preview_truncated": false}	failed	Missing Bearer Token	\N	<ts>	\N	{"Host": "127.0.0.1:[..]", "Connection": "close", "Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Content-Length": "28"}	\N	0.0	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	<ts>	\N	request_rejected	\N	\N	\N	\N	\N
+ <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}	queued	\N	\N	<ts>	\N	{"Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Accept": "*/*", "Host": "127.0.0.1:43639", "Content-Length": "58"}	\N	\N	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
+ <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"rejected_body_sha256": "cb755fc252d5f15a58e660e781a8099fa5e0f3d84fba9d0f0356f6020a2cdf99", "rejected_body_bytes": 28, "preview": "{\"heartbeat\": {\"status\": 0}}", "preview_truncated": false}	failed	Missing Bearer Token	\N	<ts>	\N	{"Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Accept": "*/*", "Host": "127.0.0.1:43639", "Content-Length": "28"}	\N	0.0	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	<ts>	\N	request_rejected	\N	\N	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	req-0000	{"heartbeat": {"status": 0}, "monitor": {"name": "web-0"}, "msg": "\u00dcn\u00efc\u00f8d\u00e9 \u2713"}	processed	\N	1000	<ts>	create	{"Content-Type": "application/json"}	\N	\N	203.0.113.7	0	\N	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	req-0001	{"heartbeat": {"status": 1}, "monitor": {"name": "web-1"}, "msg": "\u00dcn\u00efc\u00f8d\u00e9 \u2713"}	failed	\N	\N	<ts>	\N	{"Content-Type": "application/json"}	\N	\N	203.0.113.7	0	\N	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	req-0002	{"heartbeat": {"status": 0}, "monitor": {"name": "web-2"}, "msg": "\u00dcn\u00efc\u00f8d\u00e9 \u2713"}	dlq	\N	\N	<ts>	\N	{"Content-Type": "application/json"}	\N	\N	203.0.113.7	0	\N	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
  ⋮
  hookwise:user-sessions:[..] set expiring ["<sid>"]
  hookwise:user-sessions:[..] set expiring ["<sid>"]
  ## queued jobs
- {"args": ["cfg-alpha-0000000000000000000000000000000000000000000000000001", {"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}, "[..]"], "kwargs": {"headers": {"Connection": "close", "Content-Length": "58", "Content-Type": "application/json", "Host": "127.0.0.1:[..]", "User-Agent": "hookwise-harness/1"}, "log_id": "[..]", "source_ip": "127.0.0.1"}, "task": "hookwise.process_webhook"}
+ {"args": ["cfg-alpha-0000000000000000000000000000000000000000000000000001", {"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}, "[..]"], "kwargs": {"headers": {"Accept": "*/*", "Content-Length": "58", "Content-Type": "application/json", "Host": "127.0.0.1:43639", "User-Agent": "hookwise-harness/1"}, "log_id": "[..]", "source_ip": "127.0.0.1"}, "task": "hookwise.process_webhook"}
```

### 801-dry-run-down

Arguments: `POST /endpoint/dry-run/cfg-alpha-0000000000000000000000000000000000000000000000000001`

at effects, line 18, column 237, char 1064: expected "….1\",\"headers\":{\"⟨H⟩ost\":\"127.0.0.1:", got "….1\",\"headers\":{\"⟨C⟩ontent-Type\":\"ap…"

effects:

```diff
  ⋮
  ## table customer_webhook
  ## table customer_webhook_delivery
  ## table delivery_outbox
- <uuid>	<uuid>	hookwise.process_webhook	{"config_id":"cfg-alpha-0000000000000000000000000000000000000000000000000001","data":{"heartbeat":{"status":0},"monitor":{"name":"web-1"}},"request_id":"<uuid>","source_ip":"127.0.0.1","headers":{"Host":"127.0.0.1:[..]","Connection":"close","Content-Type":"application/json","User-Agent":"hookwise-harness/1","Content-Length":"58"},"log_id":"<uuid>"}	dispatched	1	\N	<ts>	<ts>
+ <uuid>	<uuid>	hookwise.process_webhook	{"config_id":"cfg-alpha-0000000000000000000000000000000000000000000000000001","data":{"heartbeat":{"status":0},"monitor":{"name":"web-1"}},"request_id":"<uuid>","source_ip":"127.0.0.1","headers":{"Content-Type":"application/json","User-Agent":"hookwise-harness/1","Accept":"*/*","Host":"127.0.0.1:43639","Content-Length":"58"},"log_id":"<uuid>"}	dispatched	1	\N	<ts>	<ts>
  ## table endpoint_tag
  ## table endpoint_tag_association
  ## table event_annotation
  ⋮
  cfg-alpha-0000000000000000000000000000000000000000000000000001	Alpha uptime	fernet(alpha-bearer-token-0001)	ACME	Service Board	New	\N	\N	\N	Priority 3	heartbeat.status	0	1	\N	\N	\N	\N	\N	\N	<ts>	\N	True	False	\N	\N	False	1	\N	False	True	False	OK	\N	\N	\N	\N	False	24	\N	\N	\N	60	True	5	1	300	False	\N	\N	60	\N	False	\N	\N	\N	True	True
  cfg-bravo-0000000000000000000000000000000000000000000000000002	Bravo backups	fernet(bravo-bearer-token-0002)	\N	\N	\N	\N	\N	\N	\N	heartbeat.status	0	1	\N	\N	[{"path": "$.monitor.name", "regex": "^db-(?=prod)", "overrides": {"priority": "Priority 1"}, "stop_processing": true}]	\N	10.0.0.0/8	\N	<ts>	\N	True	False	\N	\N	False	2	\N	False	True	False	OK	\N	\N	\N	\N	False	24	\N	\N	\N	60	True	5	1	300	False	\N	\N	60	\N	False	\N	\N	\N	True	True
  ## table webhook_log
- <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}	queued	\N	\N	<ts>	\N	{"Host": "127.0.0.1:[..]", "Connection": "close", "Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Content-Length": "58"}	\N	\N	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
- <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"rejected_body_sha256": "cb755fc252d5f15a58e660e781a8099fa5e0f3d84fba9d0f0356f6020a2cdf99", "rejected_body_bytes": 28, "preview": "{\"heartbeat\": {\"status\": 0}}", "preview_truncated": false}	failed	Missing Bearer Token	\N	<ts>	\N	{"Host": "127.0.0.1:[..]", "Connection": "close", "Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Content-Length": "28"}	\N	0.0	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	<ts>	\N	request_rejected	\N	\N	\N	\N	\N
+ <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}	queued	\N	\N	<ts>	\N	{"Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Accept": "*/*", "Host": "127.0.0.1:43639", "Content-Length": "58"}	\N	\N	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
+ <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"rejected_body_sha256": "cb755fc252d5f15a58e660e781a8099fa5e0f3d84fba9d0f0356f6020a2cdf99", "rejected_body_bytes": 28, "preview": "{\"heartbeat\": {\"status\": 0}}", "preview_truncated": false}	failed	Missing Bearer Token	\N	<ts>	\N	{"Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Accept": "*/*", "Host": "127.0.0.1:43639", "Content-Length": "28"}	\N	0.0	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	<ts>	\N	request_rejected	\N	\N	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	req-0000	{"heartbeat": {"status": 0}, "monitor": {"name": "web-0"}, "msg": "\u00dcn\u00efc\u00f8d\u00e9 \u2713"}	processed	\N	1000	<ts>	create	{"Content-Type": "application/json"}	\N	\N	203.0.113.7	0	\N	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	req-0001	{"heartbeat": {"status": 1}, "monitor": {"name": "web-1"}, "msg": "\u00dcn\u00efc\u00f8d\u00e9 \u2713"}	failed	\N	\N	<ts>	\N	{"Content-Type": "application/json"}	\N	\N	203.0.113.7	0	\N	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	req-0002	{"heartbeat": {"status": 0}, "monitor": {"name": "web-2"}, "msg": "\u00dcn\u00efc\u00f8d\u00e9 \u2713"}	dlq	\N	\N	<ts>	\N	{"Content-Type": "application/json"}	\N	\N	203.0.113.7	0	\N	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
  ⋮
  hookwise:user-sessions:[..] set expiring ["<sid>"]
  hookwise:user-sessions:[..] set expiring ["<sid>"]
  ## queued jobs
- {"args": ["cfg-alpha-0000000000000000000000000000000000000000000000000001", {"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}, "[..]"], "kwargs": {"headers": {"Connection": "close", "Content-Length": "58", "Content-Type": "application/json", "Host": "127.0.0.1:[..]", "User-Agent": "hookwise-harness/1"}, "log_id": "[..]", "source_ip": "127.0.0.1"}, "task": "hookwise.process_webhook"}
+ {"args": ["cfg-alpha-0000000000000000000000000000000000000000000000000001", {"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}, "[..]"], "kwargs": {"headers": {"Accept": "*/*", "Content-Length": "58", "Content-Type": "application/json", "Host": "127.0.0.1:43639", "User-Agent": "hookwise-harness/1"}, "log_id": "[..]", "source_ip": "127.0.0.1"}, "task": "hookwise.process_webhook"}
```

### 802-dry-run-rule

Arguments: `POST /endpoint/dry-run/cfg-bravo-0000000000000000000000000000000000000000000000000002`

at effects, line 18, column 237, char 1064: expected "….1\",\"headers\":{\"⟨H⟩ost\":\"127.0.0.1:", got "….1\",\"headers\":{\"⟨C⟩ontent-Type\":\"ap…"

effects:

```diff
  ⋮
  ## table customer_webhook
  ## table customer_webhook_delivery
  ## table delivery_outbox
- <uuid>	<uuid>	hookwise.process_webhook	{"config_id":"cfg-alpha-0000000000000000000000000000000000000000000000000001","data":{"heartbeat":{"status":0},"monitor":{"name":"web-1"}},"request_id":"<uuid>","source_ip":"127.0.0.1","headers":{"Host":"127.0.0.1:[..]","Connection":"close","Content-Type":"application/json","User-Agent":"hookwise-harness/1","Content-Length":"58"},"log_id":"<uuid>"}	dispatched	1	\N	<ts>	<ts>
+ <uuid>	<uuid>	hookwise.process_webhook	{"config_id":"cfg-alpha-0000000000000000000000000000000000000000000000000001","data":{"heartbeat":{"status":0},"monitor":{"name":"web-1"}},"request_id":"<uuid>","source_ip":"127.0.0.1","headers":{"Content-Type":"application/json","User-Agent":"hookwise-harness/1","Accept":"*/*","Host":"127.0.0.1:43639","Content-Length":"58"},"log_id":"<uuid>"}	dispatched	1	\N	<ts>	<ts>
  ## table endpoint_tag
  ## table endpoint_tag_association
  ## table event_annotation
  ⋮
  cfg-alpha-0000000000000000000000000000000000000000000000000001	Alpha uptime	fernet(alpha-bearer-token-0001)	ACME	Service Board	New	\N	\N	\N	Priority 3	heartbeat.status	0	1	\N	\N	\N	\N	\N	\N	<ts>	\N	True	False	\N	\N	False	1	\N	False	True	False	OK	\N	\N	\N	\N	False	24	\N	\N	\N	60	True	5	1	300	False	\N	\N	60	\N	False	\N	\N	\N	True	True
  cfg-bravo-0000000000000000000000000000000000000000000000000002	Bravo backups	fernet(bravo-bearer-token-0002)	\N	\N	\N	\N	\N	\N	\N	heartbeat.status	0	1	\N	\N	[{"path": "$.monitor.name", "regex": "^db-(?=prod)", "overrides": {"priority": "Priority 1"}, "stop_processing": true}]	\N	10.0.0.0/8	\N	<ts>	\N	True	False	\N	\N	False	2	\N	False	True	False	OK	\N	\N	\N	\N	False	24	\N	\N	\N	60	True	5	1	300	False	\N	\N	60	\N	False	\N	\N	\N	True	True
  ## table webhook_log
- <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}	queued	\N	\N	<ts>	\N	{"Host": "127.0.0.1:[..]", "Connection": "close", "Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Content-Length": "58"}	\N	\N	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
- <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"rejected_body_sha256": "cb755fc252d5f15a58e660e781a8099fa5e0f3d84fba9d0f0356f6020a2cdf99", "rejected_body_bytes": 28, "preview": "{\"heartbeat\": {\"status\": 0}}", "preview_truncated": false}	failed	Missing Bearer Token	\N	<ts>	\N	{"Host": "127.0.0.1:[..]", "Connection": "close", "Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Content-Length": "28"}	\N	0.0	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	<ts>	\N	request_rejected	\N	\N	\N	\N	\N
+ <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}	queued	\N	\N	<ts>	\N	{"Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Accept": "*/*", "Host": "127.0.0.1:43639", "Content-Length": "58"}	\N	\N	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
+ <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"rejected_body_sha256": "cb755fc252d5f15a58e660e781a8099fa5e0f3d84fba9d0f0356f6020a2cdf99", "rejected_body_bytes": 28, "preview": "{\"heartbeat\": {\"status\": 0}}", "preview_truncated": false}	failed	Missing Bearer Token	\N	<ts>	\N	{"Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Accept": "*/*", "Host": "127.0.0.1:43639", "Content-Length": "28"}	\N	0.0	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	<ts>	\N	request_rejected	\N	\N	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	req-0000	{"heartbeat": {"status": 0}, "monitor": {"name": "web-0"}, "msg": "\u00dcn\u00efc\u00f8d\u00e9 \u2713"}	processed	\N	1000	<ts>	create	{"Content-Type": "application/json"}	\N	\N	203.0.113.7	0	\N	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	req-0001	{"heartbeat": {"status": 1}, "monitor": {"name": "web-1"}, "msg": "\u00dcn\u00efc\u00f8d\u00e9 \u2713"}	failed	\N	\N	<ts>	\N	{"Content-Type": "application/json"}	\N	\N	203.0.113.7	0	\N	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	req-0002	{"heartbeat": {"status": 0}, "monitor": {"name": "web-2"}, "msg": "\u00dcn\u00efc\u00f8d\u00e9 \u2713"}	dlq	\N	\N	<ts>	\N	{"Content-Type": "application/json"}	\N	\N	203.0.113.7	0	\N	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
  ⋮
  hookwise:user-sessions:[..] set expiring ["<sid>"]
  hookwise:user-sessions:[..] set expiring ["<sid>"]
  ## queued jobs
- {"args": ["cfg-alpha-0000000000000000000000000000000000000000000000000001", {"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}, "[..]"], "kwargs": {"headers": {"Connection": "close", "Content-Length": "58", "Content-Type": "application/json", "Host": "127.0.0.1:[..]", "User-Agent": "hookwise-harness/1"}, "log_id": "[..]", "source_ip": "127.0.0.1"}, "task": "hookwise.process_webhook"}
+ {"args": ["cfg-alpha-0000000000000000000000000000000000000000000000000001", {"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}, "[..]"], "kwargs": {"headers": {"Accept": "*/*", "Content-Length": "58", "Content-Type": "application/json", "Host": "127.0.0.1:43639", "User-Agent": "hookwise-harness/1"}, "log_id": "[..]", "source_ip": "127.0.0.1"}, "task": "hookwise.process_webhook"}
```

### 803-dry-run-list-body

Arguments: `POST /endpoint/dry-run/cfg-alpha-0000000000000000000000000000000000000000000000000001`

at effects, line 18, column 237, char 1064: expected "….1\",\"headers\":{\"⟨H⟩ost\":\"127.0.0.1:", got "….1\",\"headers\":{\"⟨C⟩ontent-Type\":\"ap…"

effects:

```diff
  ⋮
  ## table customer_webhook
  ## table customer_webhook_delivery
  ## table delivery_outbox
- <uuid>	<uuid>	hookwise.process_webhook	{"config_id":"cfg-alpha-0000000000000000000000000000000000000000000000000001","data":{"heartbeat":{"status":0},"monitor":{"name":"web-1"}},"request_id":"<uuid>","source_ip":"127.0.0.1","headers":{"Host":"127.0.0.1:[..]","Connection":"close","Content-Type":"application/json","User-Agent":"hookwise-harness/1","Content-Length":"58"},"log_id":"<uuid>"}	dispatched	1	\N	<ts>	<ts>
+ <uuid>	<uuid>	hookwise.process_webhook	{"config_id":"cfg-alpha-0000000000000000000000000000000000000000000000000001","data":{"heartbeat":{"status":0},"monitor":{"name":"web-1"}},"request_id":"<uuid>","source_ip":"127.0.0.1","headers":{"Content-Type":"application/json","User-Agent":"hookwise-harness/1","Accept":"*/*","Host":"127.0.0.1:43639","Content-Length":"58"},"log_id":"<uuid>"}	dispatched	1	\N	<ts>	<ts>
  ## table endpoint_tag
  ## table endpoint_tag_association
  ## table event_annotation
  ⋮
  cfg-alpha-0000000000000000000000000000000000000000000000000001	Alpha uptime	fernet(alpha-bearer-token-0001)	ACME	Service Board	New	\N	\N	\N	Priority 3	heartbeat.status	0	1	\N	\N	\N	\N	\N	\N	<ts>	\N	True	False	\N	\N	False	1	\N	False	True	False	OK	\N	\N	\N	\N	False	24	\N	\N	\N	60	True	5	1	300	False	\N	\N	60	\N	False	\N	\N	\N	True	True
  cfg-bravo-0000000000000000000000000000000000000000000000000002	Bravo backups	fernet(bravo-bearer-token-0002)	\N	\N	\N	\N	\N	\N	\N	heartbeat.status	0	1	\N	\N	[{"path": "$.monitor.name", "regex": "^db-(?=prod)", "overrides": {"priority": "Priority 1"}, "stop_processing": true}]	\N	10.0.0.0/8	\N	<ts>	\N	True	False	\N	\N	False	2	\N	False	True	False	OK	\N	\N	\N	\N	False	24	\N	\N	\N	60	True	5	1	300	False	\N	\N	60	\N	False	\N	\N	\N	True	True
  ## table webhook_log
- <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}	queued	\N	\N	<ts>	\N	{"Host": "127.0.0.1:[..]", "Connection": "close", "Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Content-Length": "58"}	\N	\N	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
- <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"rejected_body_sha256": "cb755fc252d5f15a58e660e781a8099fa5e0f3d84fba9d0f0356f6020a2cdf99", "rejected_body_bytes": 28, "preview": "{\"heartbeat\": {\"status\": 0}}", "preview_truncated": false}	failed	Missing Bearer Token	\N	<ts>	\N	{"Host": "127.0.0.1:[..]", "Connection": "close", "Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Content-Length": "28"}	\N	0.0	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	<ts>	\N	request_rejected	\N	\N	\N	\N	\N
+ <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}	queued	\N	\N	<ts>	\N	{"Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Accept": "*/*", "Host": "127.0.0.1:43639", "Content-Length": "58"}	\N	\N	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
+ <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"rejected_body_sha256": "cb755fc252d5f15a58e660e781a8099fa5e0f3d84fba9d0f0356f6020a2cdf99", "rejected_body_bytes": 28, "preview": "{\"heartbeat\": {\"status\": 0}}", "preview_truncated": false}	failed	Missing Bearer Token	\N	<ts>	\N	{"Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Accept": "*/*", "Host": "127.0.0.1:43639", "Content-Length": "28"}	\N	0.0	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	<ts>	\N	request_rejected	\N	\N	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	req-0000	{"heartbeat": {"status": 0}, "monitor": {"name": "web-0"}, "msg": "\u00dcn\u00efc\u00f8d\u00e9 \u2713"}	processed	\N	1000	<ts>	create	{"Content-Type": "application/json"}	\N	\N	203.0.113.7	0	\N	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	req-0001	{"heartbeat": {"status": 1}, "monitor": {"name": "web-1"}, "msg": "\u00dcn\u00efc\u00f8d\u00e9 \u2713"}	failed	\N	\N	<ts>	\N	{"Content-Type": "application/json"}	\N	\N	203.0.113.7	0	\N	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	req-0002	{"heartbeat": {"status": 0}, "monitor": {"name": "web-2"}, "msg": "\u00dcn\u00efc\u00f8d\u00e9 \u2713"}	dlq	\N	\N	<ts>	\N	{"Content-Type": "application/json"}	\N	\N	203.0.113.7	0	\N	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
  ⋮
  hookwise:user-sessions:[..] set expiring ["<sid>"]
  hookwise:user-sessions:[..] set expiring ["<sid>"]
  ## queued jobs
- {"args": ["cfg-alpha-0000000000000000000000000000000000000000000000000001", {"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}, "[..]"], "kwargs": {"headers": {"Connection": "close", "Content-Length": "58", "Content-Type": "application/json", "Host": "127.0.0.1:[..]", "User-Agent": "hookwise-harness/1"}, "log_id": "[..]", "source_ip": "127.0.0.1"}, "task": "hookwise.process_webhook"}
+ {"args": ["cfg-alpha-0000000000000000000000000000000000000000000000000001", {"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}, "[..]"], "kwargs": {"headers": {"Accept": "*/*", "Content-Length": "58", "Content-Type": "application/json", "Host": "127.0.0.1:43639", "User-Agent": "hookwise-harness/1"}, "log_id": "[..]", "source_ip": "127.0.0.1"}, "task": "hookwise.process_webhook"}
```

### 804-dry-run-unknown

Arguments: `POST /endpoint/dry-run/nope`

at effects, line 18, column 237, char 1064: expected "….1\",\"headers\":{\"⟨H⟩ost\":\"127.0.0.1:", got "….1\",\"headers\":{\"⟨C⟩ontent-Type\":\"ap…"

effects:

```diff
  ⋮
  ## table customer_webhook
  ## table customer_webhook_delivery
  ## table delivery_outbox
- <uuid>	<uuid>	hookwise.process_webhook	{"config_id":"cfg-alpha-0000000000000000000000000000000000000000000000000001","data":{"heartbeat":{"status":0},"monitor":{"name":"web-1"}},"request_id":"<uuid>","source_ip":"127.0.0.1","headers":{"Host":"127.0.0.1:[..]","Connection":"close","Content-Type":"application/json","User-Agent":"hookwise-harness/1","Content-Length":"58"},"log_id":"<uuid>"}	dispatched	1	\N	<ts>	<ts>
+ <uuid>	<uuid>	hookwise.process_webhook	{"config_id":"cfg-alpha-0000000000000000000000000000000000000000000000000001","data":{"heartbeat":{"status":0},"monitor":{"name":"web-1"}},"request_id":"<uuid>","source_ip":"127.0.0.1","headers":{"Content-Type":"application/json","User-Agent":"hookwise-harness/1","Accept":"*/*","Host":"127.0.0.1:43639","Content-Length":"58"},"log_id":"<uuid>"}	dispatched	1	\N	<ts>	<ts>
  ## table endpoint_tag
  ## table endpoint_tag_association
  ## table event_annotation
  ⋮
  cfg-alpha-0000000000000000000000000000000000000000000000000001	Alpha uptime	fernet(alpha-bearer-token-0001)	ACME	Service Board	New	\N	\N	\N	Priority 3	heartbeat.status	0	1	\N	\N	\N	\N	\N	\N	<ts>	\N	True	False	\N	\N	False	1	\N	False	True	False	OK	\N	\N	\N	\N	False	24	\N	\N	\N	60	True	5	1	300	False	\N	\N	60	\N	False	\N	\N	\N	True	True
  cfg-bravo-0000000000000000000000000000000000000000000000000002	Bravo backups	fernet(bravo-bearer-token-0002)	\N	\N	\N	\N	\N	\N	\N	heartbeat.status	0	1	\N	\N	[{"path": "$.monitor.name", "regex": "^db-(?=prod)", "overrides": {"priority": "Priority 1"}, "stop_processing": true}]	\N	10.0.0.0/8	\N	<ts>	\N	True	False	\N	\N	False	2	\N	False	True	False	OK	\N	\N	\N	\N	False	24	\N	\N	\N	60	True	5	1	300	False	\N	\N	60	\N	False	\N	\N	\N	True	True
  ## table webhook_log
- <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}	queued	\N	\N	<ts>	\N	{"Host": "127.0.0.1:[..]", "Connection": "close", "Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Content-Length": "58"}	\N	\N	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
- <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"rejected_body_sha256": "cb755fc252d5f15a58e660e781a8099fa5e0f3d84fba9d0f0356f6020a2cdf99", "rejected_body_bytes": 28, "preview": "{\"heartbeat\": {\"status\": 0}}", "preview_truncated": false}	failed	Missing Bearer Token	\N	<ts>	\N	{"Host": "127.0.0.1:[..]", "Connection": "close", "Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Content-Length": "28"}	\N	0.0	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	<ts>	\N	request_rejected	\N	\N	\N	\N	\N
+ <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}	queued	\N	\N	<ts>	\N	{"Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Accept": "*/*", "Host": "127.0.0.1:43639", "Content-Length": "58"}	\N	\N	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
+ <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"rejected_body_sha256": "cb755fc252d5f15a58e660e781a8099fa5e0f3d84fba9d0f0356f6020a2cdf99", "rejected_body_bytes": 28, "preview": "{\"heartbeat\": {\"status\": 0}}", "preview_truncated": false}	failed	Missing Bearer Token	\N	<ts>	\N	{"Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Accept": "*/*", "Host": "127.0.0.1:43639", "Content-Length": "28"}	\N	0.0	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	<ts>	\N	request_rejected	\N	\N	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	req-0000	{"heartbeat": {"status": 0}, "monitor": {"name": "web-0"}, "msg": "\u00dcn\u00efc\u00f8d\u00e9 \u2713"}	processed	\N	1000	<ts>	create	{"Content-Type": "application/json"}	\N	\N	203.0.113.7	0	\N	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	req-0001	{"heartbeat": {"status": 1}, "monitor": {"name": "web-1"}, "msg": "\u00dcn\u00efc\u00f8d\u00e9 \u2713"}	failed	\N	\N	<ts>	\N	{"Content-Type": "application/json"}	\N	\N	203.0.113.7	0	\N	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	req-0002	{"heartbeat": {"status": 0}, "monitor": {"name": "web-2"}, "msg": "\u00dcn\u00efc\u00f8d\u00e9 \u2713"}	dlq	\N	\N	<ts>	\N	{"Content-Type": "application/json"}	\N	\N	203.0.113.7	0	\N	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
  ⋮
  hookwise:user-sessions:[..] set expiring ["<sid>"]
  hookwise:user-sessions:[..] set expiring ["<sid>"]
  ## queued jobs
- {"args": ["cfg-alpha-0000000000000000000000000000000000000000000000000001", {"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}, "[..]"], "kwargs": {"headers": {"Connection": "close", "Content-Length": "58", "Content-Type": "application/json", "Host": "127.0.0.1:[..]", "User-Agent": "hookwise-harness/1"}, "log_id": "[..]", "source_ip": "127.0.0.1"}, "task": "hookwise.process_webhook"}
+ {"args": ["cfg-alpha-0000000000000000000000000000000000000000000000000001", {"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}, "[..]"], "kwargs": {"headers": {"Accept": "*/*", "Content-Length": "58", "Content-Type": "application/json", "Host": "127.0.0.1:43639", "User-Agent": "hookwise-harness/1"}, "log_id": "[..]", "source_ip": "127.0.0.1"}, "task": "hookwise.process_webhook"}
```

### 805-dry-run-viewer

Arguments: `POST /endpoint/dry-run/cfg-alpha-0000000000000000000000000000000000000000000000000001`

at effects, line 19, column 237, char 1210: expected "….1\",\"headers\":{\"⟨H⟩ost\":\"127.0.0.1:", got "….1\",\"headers\":{\"⟨C⟩ontent-Type\":\"ap…"

effects:

```diff
  ⋮
  ## table customer_webhook
  ## table customer_webhook_delivery
  ## table delivery_outbox
- <uuid>	<uuid>	hookwise.process_webhook	{"config_id":"cfg-alpha-0000000000000000000000000000000000000000000000000001","data":{"heartbeat":{"status":0},"monitor":{"name":"web-1"}},"request_id":"<uuid>","source_ip":"127.0.0.1","headers":{"Host":"127.0.0.1:[..]","Connection":"close","Content-Type":"application/json","User-Agent":"hookwise-harness/1","Content-Length":"58"},"log_id":"<uuid>"}	dispatched	1	\N	<ts>	<ts>
+ <uuid>	<uuid>	hookwise.process_webhook	{"config_id":"cfg-alpha-0000000000000000000000000000000000000000000000000001","data":{"heartbeat":{"status":0},"monitor":{"name":"web-1"}},"request_id":"<uuid>","source_ip":"127.0.0.1","headers":{"Content-Type":"application/json","User-Agent":"hookwise-harness/1","Accept":"*/*","Host":"127.0.0.1:43639","Content-Length":"58"},"log_id":"<uuid>"}	dispatched	1	\N	<ts>	<ts>
  ## table endpoint_tag
  ## table endpoint_tag_association
  ## table event_annotation
  ⋮
  cfg-alpha-0000000000000000000000000000000000000000000000000001	Alpha uptime	fernet(alpha-bearer-token-0001)	ACME	Service Board	New	\N	\N	\N	Priority 3	heartbeat.status	0	1	\N	\N	\N	\N	\N	\N	<ts>	\N	True	False	\N	\N	False	1	\N	False	True	False	OK	\N	\N	\N	\N	False	24	\N	\N	\N	60	True	5	1	300	False	\N	\N	60	\N	False	\N	\N	\N	True	True
  cfg-bravo-0000000000000000000000000000000000000000000000000002	Bravo backups	fernet(bravo-bearer-token-0002)	\N	\N	\N	\N	\N	\N	\N	heartbeat.status	0	1	\N	\N	[{"path": "$.monitor.name", "regex": "^db-(?=prod)", "overrides": {"priority": "Priority 1"}, "stop_processing": true}]	\N	10.0.0.0/8	\N	<ts>	\N	True	False	\N	\N	False	2	\N	False	True	False	OK	\N	\N	\N	\N	False	24	\N	\N	\N	60	True	5	1	300	False	\N	\N	60	\N	False	\N	\N	\N	True	True
  ## table webhook_log
- <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}	queued	\N	\N	<ts>	\N	{"Host": "127.0.0.1:[..]", "Connection": "close", "Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Content-Length": "58"}	\N	\N	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
- <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"rejected_body_sha256": "cb755fc252d5f15a58e660e781a8099fa5e0f3d84fba9d0f0356f6020a2cdf99", "rejected_body_bytes": 28, "preview": "{\"heartbeat\": {\"status\": 0}}", "preview_truncated": false}	failed	Missing Bearer Token	\N	<ts>	\N	{"Host": "127.0.0.1:[..]", "Connection": "close", "Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Content-Length": "28"}	\N	0.0	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	<ts>	\N	request_rejected	\N	\N	\N	\N	\N
+ <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}	queued	\N	\N	<ts>	\N	{"Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Accept": "*/*", "Host": "127.0.0.1:43639", "Content-Length": "58"}	\N	\N	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
+ <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"rejected_body_sha256": "cb755fc252d5f15a58e660e781a8099fa5e0f3d84fba9d0f0356f6020a2cdf99", "rejected_body_bytes": 28, "preview": "{\"heartbeat\": {\"status\": 0}}", "preview_truncated": false}	failed	Missing Bearer Token	\N	<ts>	\N	{"Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Accept": "*/*", "Host": "127.0.0.1:43639", "Content-Length": "28"}	\N	0.0	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	<ts>	\N	request_rejected	\N	\N	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	req-0000	{"heartbeat": {"status": 0}, "monitor": {"name": "web-0"}, "msg": "\u00dcn\u00efc\u00f8d\u00e9 \u2713"}	processed	\N	1000	<ts>	create	{"Content-Type": "application/json"}	\N	\N	203.0.113.7	0	\N	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	req-0001	{"heartbeat": {"status": 1}, "monitor": {"name": "web-1"}, "msg": "\u00dcn\u00efc\u00f8d\u00e9 \u2713"}	failed	\N	\N	<ts>	\N	{"Content-Type": "application/json"}	\N	\N	203.0.113.7	0	\N	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	req-0002	{"heartbeat": {"status": 0}, "monitor": {"name": "web-2"}, "msg": "\u00dcn\u00efc\u00f8d\u00e9 \u2713"}	dlq	\N	\N	<ts>	\N	{"Content-Type": "application/json"}	\N	\N	203.0.113.7	0	\N	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
  ⋮
  hookwise:user-sessions:[..] set expiring ["<sid>"]
  hookwise:user-sessions:[..] set expiring ["<sid>"]
  ## queued jobs
- {"args": ["cfg-alpha-0000000000000000000000000000000000000000000000000001", {"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}, "[..]"], "kwargs": {"headers": {"Connection": "close", "Content-Length": "58", "Content-Type": "application/json", "Host": "127.0.0.1:[..]", "User-Agent": "hookwise-harness/1"}, "log_id": "[..]", "source_ip": "127.0.0.1"}, "task": "hookwise.process_webhook"}
+ {"args": ["cfg-alpha-0000000000000000000000000000000000000000000000000001", {"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}, "[..]"], "kwargs": {"headers": {"Accept": "*/*", "Content-Length": "58", "Content-Type": "application/json", "Host": "127.0.0.1:43639", "User-Agent": "hookwise-harness/1"}, "log_id": "[..]", "source_ip": "127.0.0.1"}, "task": "hookwise.process_webhook"}
```

### 806-dry-run-generic

Arguments: `POST /endpoint/dry-run/cfg-alpha-0000000000000000000000000000000000000000000000000001`

at effects, line 19, column 237, char 1210: expected "….1\",\"headers\":{\"⟨H⟩ost\":\"127.0.0.1:", got "….1\",\"headers\":{\"⟨C⟩ontent-Type\":\"ap…"

effects:

```diff
  ⋮
  ## table customer_webhook
  ## table customer_webhook_delivery
  ## table delivery_outbox
- <uuid>	<uuid>	hookwise.process_webhook	{"config_id":"cfg-alpha-0000000000000000000000000000000000000000000000000001","data":{"heartbeat":{"status":0},"monitor":{"name":"web-1"}},"request_id":"<uuid>","source_ip":"127.0.0.1","headers":{"Host":"127.0.0.1:[..]","Connection":"close","Content-Type":"application/json","User-Agent":"hookwise-harness/1","Content-Length":"58"},"log_id":"<uuid>"}	dispatched	1	\N	<ts>	<ts>
+ <uuid>	<uuid>	hookwise.process_webhook	{"config_id":"cfg-alpha-0000000000000000000000000000000000000000000000000001","data":{"heartbeat":{"status":0},"monitor":{"name":"web-1"}},"request_id":"<uuid>","source_ip":"127.0.0.1","headers":{"Content-Type":"application/json","User-Agent":"hookwise-harness/1","Accept":"*/*","Host":"127.0.0.1:43639","Content-Length":"58"},"log_id":"<uuid>"}	dispatched	1	\N	<ts>	<ts>
  ## table endpoint_tag
  ## table endpoint_tag_association
  ## table event_annotation
  ⋮
  cfg-alpha-0000000000000000000000000000000000000000000000000001	Alpha uptime	fernet(alpha-bearer-token-0001)	ACME	Service Board	New	\N	\N	\N	Priority 3	heartbeat.status	0	1	\N	\N	\N	\N	\N	\N	<ts>	\N	True	False	\N	\N	False	1	\N	False	True	False	OK	\N	\N	\N	\N	False	24	\N	\N	\N	60	True	5	1	300	False	\N	\N	60	\N	False	\N	\N	\N	True	True
  cfg-bravo-0000000000000000000000000000000000000000000000000002	Bravo backups	fernet(bravo-bearer-token-0002)	\N	\N	\N	\N	\N	\N	\N	heartbeat.status	0	1	\N	\N	[{"path": "$.monitor.name", "regex": "^db-(?=prod)", "overrides": {"priority": "Priority 1"}, "stop_processing": true}]	\N	10.0.0.0/8	\N	<ts>	\N	True	False	\N	\N	False	2	\N	False	True	False	OK	\N	\N	\N	\N	False	24	\N	\N	\N	60	True	5	1	300	False	\N	\N	60	\N	False	\N	\N	\N	True	True
  ## table webhook_log
- <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}	queued	\N	\N	<ts>	\N	{"Host": "127.0.0.1:[..]", "Connection": "close", "Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Content-Length": "58"}	\N	\N	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
- <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"rejected_body_sha256": "cb755fc252d5f15a58e660e781a8099fa5e0f3d84fba9d0f0356f6020a2cdf99", "rejected_body_bytes": 28, "preview": "{\"heartbeat\": {\"status\": 0}}", "preview_truncated": false}	failed	Missing Bearer Token	\N	<ts>	\N	{"Host": "127.0.0.1:[..]", "Connection": "close", "Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Content-Length": "28"}	\N	0.0	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	<ts>	\N	request_rejected	\N	\N	\N	\N	\N
+ <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}	queued	\N	\N	<ts>	\N	{"Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Accept": "*/*", "Host": "127.0.0.1:43639", "Content-Length": "58"}	\N	\N	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
+ <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"rejected_body_sha256": "cb755fc252d5f15a58e660e781a8099fa5e0f3d84fba9d0f0356f6020a2cdf99", "rejected_body_bytes": 28, "preview": "{\"heartbeat\": {\"status\": 0}}", "preview_truncated": false}	failed	Missing Bearer Token	\N	<ts>	\N	{"Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Accept": "*/*", "Host": "127.0.0.1:43639", "Content-Length": "28"}	\N	0.0	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	<ts>	\N	request_rejected	\N	\N	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	req-0000	{"heartbeat": {"status": 0}, "monitor": {"name": "web-0"}, "msg": "\u00dcn\u00efc\u00f8d\u00e9 \u2713"}	processed	\N	1000	<ts>	create	{"Content-Type": "application/json"}	\N	\N	203.0.113.7	0	\N	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	req-0001	{"heartbeat": {"status": 1}, "monitor": {"name": "web-1"}, "msg": "\u00dcn\u00efc\u00f8d\u00e9 \u2713"}	failed	\N	\N	<ts>	\N	{"Content-Type": "application/json"}	\N	\N	203.0.113.7	0	\N	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	req-0002	{"heartbeat": {"status": 0}, "monitor": {"name": "web-2"}, "msg": "\u00dcn\u00efc\u00f8d\u00e9 \u2713"}	dlq	\N	\N	<ts>	\N	{"Content-Type": "application/json"}	\N	\N	203.0.113.7	0	\N	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
  ⋮
  hookwise:user-sessions:[..] set expiring ["<sid>"]
  hookwise:user-sessions:[..] set expiring ["<sid>"]
  ## queued jobs
- {"args": ["cfg-alpha-0000000000000000000000000000000000000000000000000001", {"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}, "[..]"], "kwargs": {"headers": {"Connection": "close", "Content-Length": "58", "Content-Type": "application/json", "Host": "127.0.0.1:[..]", "User-Agent": "hookwise-harness/1"}, "log_id": "[..]", "source_ip": "127.0.0.1"}, "task": "hookwise.process_webhook"}
+ {"args": ["cfg-alpha-0000000000000000000000000000000000000000000000000001", {"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}, "[..]"], "kwargs": {"headers": {"Accept": "*/*", "Content-Length": "58", "Content-Type": "application/json", "Host": "127.0.0.1:43639", "User-Agent": "hookwise-harness/1"}, "log_id": "[..]", "source_ip": "127.0.0.1"}, "task": "hookwise.process_webhook"}
```

### 810-debug-ok

Arguments: `POST /api/debug/process`

at effects, line 19, column 237, char 1210: expected "….1\",\"headers\":{\"⟨H⟩ost\":\"127.0.0.1:", got "….1\",\"headers\":{\"⟨C⟩ontent-Type\":\"ap…"

effects:

```diff
  ⋮
  ## table customer_webhook
  ## table customer_webhook_delivery
  ## table delivery_outbox
- <uuid>	<uuid>	hookwise.process_webhook	{"config_id":"cfg-alpha-0000000000000000000000000000000000000000000000000001","data":{"heartbeat":{"status":0},"monitor":{"name":"web-1"}},"request_id":"<uuid>","source_ip":"127.0.0.1","headers":{"Host":"127.0.0.1:[..]","Connection":"close","Content-Type":"application/json","User-Agent":"hookwise-harness/1","Content-Length":"58"},"log_id":"<uuid>"}	dispatched	1	\N	<ts>	<ts>
+ <uuid>	<uuid>	hookwise.process_webhook	{"config_id":"cfg-alpha-0000000000000000000000000000000000000000000000000001","data":{"heartbeat":{"status":0},"monitor":{"name":"web-1"}},"request_id":"<uuid>","source_ip":"127.0.0.1","headers":{"Content-Type":"application/json","User-Agent":"hookwise-harness/1","Accept":"*/*","Host":"127.0.0.1:43639","Content-Length":"58"},"log_id":"<uuid>"}	dispatched	1	\N	<ts>	<ts>
  ## table endpoint_tag
  ## table endpoint_tag_association
  ## table event_annotation
  ⋮
  cfg-alpha-0000000000000000000000000000000000000000000000000001	Alpha uptime	fernet(alpha-bearer-token-0001)	ACME	Service Board	New	\N	\N	\N	Priority 3	heartbeat.status	0	1	\N	\N	\N	\N	\N	\N	<ts>	\N	True	False	\N	\N	False	1	\N	False	True	False	OK	\N	\N	\N	\N	False	24	\N	\N	\N	60	True	5	1	300	False	\N	\N	60	\N	False	\N	\N	\N	True	True
  cfg-bravo-0000000000000000000000000000000000000000000000000002	Bravo backups	fernet(bravo-bearer-token-0002)	\N	\N	\N	\N	\N	\N	\N	heartbeat.status	0	1	\N	\N	[{"path": "$.monitor.name", "regex": "^db-(?=prod)", "overrides": {"priority": "Priority 1"}, "stop_processing": true}]	\N	10.0.0.0/8	\N	<ts>	\N	True	False	\N	\N	False	2	\N	False	True	False	OK	\N	\N	\N	\N	False	24	\N	\N	\N	60	True	5	1	300	False	\N	\N	60	\N	False	\N	\N	\N	True	True
  ## table webhook_log
- <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}	queued	\N	\N	<ts>	\N	{"Host": "127.0.0.1:[..]", "Connection": "close", "Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Content-Length": "58"}	\N	\N	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
- <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"rejected_body_sha256": "cb755fc252d5f15a58e660e781a8099fa5e0f3d84fba9d0f0356f6020a2cdf99", "rejected_body_bytes": 28, "preview": "{\"heartbeat\": {\"status\": 0}}", "preview_truncated": false}	failed	Missing Bearer Token	\N	<ts>	\N	{"Host": "127.0.0.1:[..]", "Connection": "close", "Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Content-Length": "28"}	\N	0.0	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	<ts>	\N	request_rejected	\N	\N	\N	\N	\N
+ <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}	queued	\N	\N	<ts>	\N	{"Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Accept": "*/*", "Host": "127.0.0.1:43639", "Content-Length": "58"}	\N	\N	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
+ <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"rejected_body_sha256": "cb755fc252d5f15a58e660e781a8099fa5e0f3d84fba9d0f0356f6020a2cdf99", "rejected_body_bytes": 28, "preview": "{\"heartbeat\": {\"status\": 0}}", "preview_truncated": false}	failed	Missing Bearer Token	\N	<ts>	\N	{"Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Accept": "*/*", "Host": "127.0.0.1:43639", "Content-Length": "28"}	\N	0.0	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	<ts>	\N	request_rejected	\N	\N	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	req-0000	{"heartbeat": {"status": 0}, "monitor": {"name": "web-0"}, "msg": "\u00dcn\u00efc\u00f8d\u00e9 \u2713"}	processed	\N	1000	<ts>	create	{"Content-Type": "application/json"}	\N	\N	203.0.113.7	0	\N	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	req-0001	{"heartbeat": {"status": 1}, "monitor": {"name": "web-1"}, "msg": "\u00dcn\u00efc\u00f8d\u00e9 \u2713"}	failed	\N	\N	<ts>	\N	{"Content-Type": "application/json"}	\N	\N	203.0.113.7	0	\N	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	req-0002	{"heartbeat": {"status": 0}, "monitor": {"name": "web-2"}, "msg": "\u00dcn\u00efc\u00f8d\u00e9 \u2713"}	dlq	\N	\N	<ts>	\N	{"Content-Type": "application/json"}	\N	\N	203.0.113.7	0	\N	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
  ⋮
  hookwise:user-sessions:[..] set expiring ["<sid>"]
  hookwise:user-sessions:[..] set expiring ["<sid>"]
  ## queued jobs
- {"args": ["cfg-alpha-0000000000000000000000000000000000000000000000000001", {"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}, "[..]"], "kwargs": {"headers": {"Connection": "close", "Content-Length": "58", "Content-Type": "application/json", "Host": "127.0.0.1:[..]", "User-Agent": "hookwise-harness/1"}, "log_id": "[..]", "source_ip": "127.0.0.1"}, "task": "hookwise.process_webhook"}
+ {"args": ["cfg-alpha-0000000000000000000000000000000000000000000000000001", {"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}, "[..]"], "kwargs": {"headers": {"Accept": "*/*", "Content-Length": "58", "Content-Type": "application/json", "Host": "127.0.0.1:43639", "User-Agent": "hookwise-harness/1"}, "log_id": "[..]", "source_ip": "127.0.0.1"}, "task": "hookwise.process_webhook"}
```

### 811-debug-no-payload

Arguments: `POST /api/debug/process`

at effects, line 19, column 237, char 1210: expected "….1\",\"headers\":{\"⟨H⟩ost\":\"127.0.0.1:", got "….1\",\"headers\":{\"⟨C⟩ontent-Type\":\"ap…"

effects:

```diff
  ⋮
  ## table customer_webhook
  ## table customer_webhook_delivery
  ## table delivery_outbox
- <uuid>	<uuid>	hookwise.process_webhook	{"config_id":"cfg-alpha-0000000000000000000000000000000000000000000000000001","data":{"heartbeat":{"status":0},"monitor":{"name":"web-1"}},"request_id":"<uuid>","source_ip":"127.0.0.1","headers":{"Host":"127.0.0.1:[..]","Connection":"close","Content-Type":"application/json","User-Agent":"hookwise-harness/1","Content-Length":"58"},"log_id":"<uuid>"}	dispatched	1	\N	<ts>	<ts>
+ <uuid>	<uuid>	hookwise.process_webhook	{"config_id":"cfg-alpha-0000000000000000000000000000000000000000000000000001","data":{"heartbeat":{"status":0},"monitor":{"name":"web-1"}},"request_id":"<uuid>","source_ip":"127.0.0.1","headers":{"Content-Type":"application/json","User-Agent":"hookwise-harness/1","Accept":"*/*","Host":"127.0.0.1:43639","Content-Length":"58"},"log_id":"<uuid>"}	dispatched	1	\N	<ts>	<ts>
  ## table endpoint_tag
  ## table endpoint_tag_association
  ## table event_annotation
  ⋮
  cfg-alpha-0000000000000000000000000000000000000000000000000001	Alpha uptime	fernet(alpha-bearer-token-0001)	ACME	Service Board	New	\N	\N	\N	Priority 3	heartbeat.status	0	1	\N	\N	\N	\N	\N	\N	<ts>	\N	True	False	\N	\N	False	1	\N	False	True	False	OK	\N	\N	\N	\N	False	24	\N	\N	\N	60	True	5	1	300	False	\N	\N	60	\N	False	\N	\N	\N	True	True
  cfg-bravo-0000000000000000000000000000000000000000000000000002	Bravo backups	fernet(bravo-bearer-token-0002)	\N	\N	\N	\N	\N	\N	\N	heartbeat.status	0	1	\N	\N	[{"path": "$.monitor.name", "regex": "^db-(?=prod)", "overrides": {"priority": "Priority 1"}, "stop_processing": true}]	\N	10.0.0.0/8	\N	<ts>	\N	True	False	\N	\N	False	2	\N	False	True	False	OK	\N	\N	\N	\N	False	24	\N	\N	\N	60	True	5	1	300	False	\N	\N	60	\N	False	\N	\N	\N	True	True
  ## table webhook_log
- <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}	queued	\N	\N	<ts>	\N	{"Host": "127.0.0.1:[..]", "Connection": "close", "Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Content-Length": "58"}	\N	\N	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
- <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"rejected_body_sha256": "cb755fc252d5f15a58e660e781a8099fa5e0f3d84fba9d0f0356f6020a2cdf99", "rejected_body_bytes": 28, "preview": "{\"heartbeat\": {\"status\": 0}}", "preview_truncated": false}	failed	Missing Bearer Token	\N	<ts>	\N	{"Host": "127.0.0.1:[..]", "Connection": "close", "Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Content-Length": "28"}	\N	0.0	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	<ts>	\N	request_rejected	\N	\N	\N	\N	\N
+ <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}	queued	\N	\N	<ts>	\N	{"Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Accept": "*/*", "Host": "127.0.0.1:43639", "Content-Length": "58"}	\N	\N	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
+ <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"rejected_body_sha256": "cb755fc252d5f15a58e660e781a8099fa5e0f3d84fba9d0f0356f6020a2cdf99", "rejected_body_bytes": 28, "preview": "{\"heartbeat\": {\"status\": 0}}", "preview_truncated": false}	failed	Missing Bearer Token	\N	<ts>	\N	{"Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Accept": "*/*", "Host": "127.0.0.1:43639", "Content-Length": "28"}	\N	0.0	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	<ts>	\N	request_rejected	\N	\N	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	req-0000	{"heartbeat": {"status": 0}, "monitor": {"name": "web-0"}, "msg": "\u00dcn\u00efc\u00f8d\u00e9 \u2713"}	processed	\N	1000	<ts>	create	{"Content-Type": "application/json"}	\N	\N	203.0.113.7	0	\N	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	req-0001	{"heartbeat": {"status": 1}, "monitor": {"name": "web-1"}, "msg": "\u00dcn\u00efc\u00f8d\u00e9 \u2713"}	failed	\N	\N	<ts>	\N	{"Content-Type": "application/json"}	\N	\N	203.0.113.7	0	\N	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	req-0002	{"heartbeat": {"status": 0}, "monitor": {"name": "web-2"}, "msg": "\u00dcn\u00efc\u00f8d\u00e9 \u2713"}	dlq	\N	\N	<ts>	\N	{"Content-Type": "application/json"}	\N	\N	203.0.113.7	0	\N	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
  ⋮
  hookwise:user-sessions:[..] set expiring ["<sid>"]
  hookwise:user-sessions:[..] set expiring ["<sid>"]
  ## queued jobs
- {"args": ["cfg-alpha-0000000000000000000000000000000000000000000000000001", {"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}, "[..]"], "kwargs": {"headers": {"Connection": "close", "Content-Length": "58", "Content-Type": "application/json", "Host": "127.0.0.1:[..]", "User-Agent": "hookwise-harness/1"}, "log_id": "[..]", "source_ip": "127.0.0.1"}, "task": "hookwise.process_webhook"}
+ {"args": ["cfg-alpha-0000000000000000000000000000000000000000000000000001", {"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}, "[..]"], "kwargs": {"headers": {"Accept": "*/*", "Content-Length": "58", "Content-Type": "application/json", "Host": "127.0.0.1:43639", "User-Agent": "hookwise-harness/1"}, "log_id": "[..]", "source_ip": "127.0.0.1"}, "task": "hookwise.process_webhook"}
```

### 812-debug-bad-json

Arguments: `POST /api/debug/process`

at effects, line 19, column 237, char 1210: expected "….1\",\"headers\":{\"⟨H⟩ost\":\"127.0.0.1:", got "….1\",\"headers\":{\"⟨C⟩ontent-Type\":\"ap…"

effects:

```diff
  ⋮
  ## table customer_webhook
  ## table customer_webhook_delivery
  ## table delivery_outbox
- <uuid>	<uuid>	hookwise.process_webhook	{"config_id":"cfg-alpha-0000000000000000000000000000000000000000000000000001","data":{"heartbeat":{"status":0},"monitor":{"name":"web-1"}},"request_id":"<uuid>","source_ip":"127.0.0.1","headers":{"Host":"127.0.0.1:[..]","Connection":"close","Content-Type":"application/json","User-Agent":"hookwise-harness/1","Content-Length":"58"},"log_id":"<uuid>"}	dispatched	1	\N	<ts>	<ts>
+ <uuid>	<uuid>	hookwise.process_webhook	{"config_id":"cfg-alpha-0000000000000000000000000000000000000000000000000001","data":{"heartbeat":{"status":0},"monitor":{"name":"web-1"}},"request_id":"<uuid>","source_ip":"127.0.0.1","headers":{"Content-Type":"application/json","User-Agent":"hookwise-harness/1","Accept":"*/*","Host":"127.0.0.1:43639","Content-Length":"58"},"log_id":"<uuid>"}	dispatched	1	\N	<ts>	<ts>
  ## table endpoint_tag
  ## table endpoint_tag_association
  ## table event_annotation
  ⋮
  cfg-alpha-0000000000000000000000000000000000000000000000000001	Alpha uptime	fernet(alpha-bearer-token-0001)	ACME	Service Board	New	\N	\N	\N	Priority 3	heartbeat.status	0	1	\N	\N	\N	\N	\N	\N	<ts>	\N	True	False	\N	\N	False	1	\N	False	True	False	OK	\N	\N	\N	\N	False	24	\N	\N	\N	60	True	5	1	300	False	\N	\N	60	\N	False	\N	\N	\N	True	True
  cfg-bravo-0000000000000000000000000000000000000000000000000002	Bravo backups	fernet(bravo-bearer-token-0002)	\N	\N	\N	\N	\N	\N	\N	heartbeat.status	0	1	\N	\N	[{"path": "$.monitor.name", "regex": "^db-(?=prod)", "overrides": {"priority": "Priority 1"}, "stop_processing": true}]	\N	10.0.0.0/8	\N	<ts>	\N	True	False	\N	\N	False	2	\N	False	True	False	OK	\N	\N	\N	\N	False	24	\N	\N	\N	60	True	5	1	300	False	\N	\N	60	\N	False	\N	\N	\N	True	True
  ## table webhook_log
- <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}	queued	\N	\N	<ts>	\N	{"Host": "127.0.0.1:[..]", "Connection": "close", "Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Content-Length": "58"}	\N	\N	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
- <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"rejected_body_sha256": "cb755fc252d5f15a58e660e781a8099fa5e0f3d84fba9d0f0356f6020a2cdf99", "rejected_body_bytes": 28, "preview": "{\"heartbeat\": {\"status\": 0}}", "preview_truncated": false}	failed	Missing Bearer Token	\N	<ts>	\N	{"Host": "127.0.0.1:[..]", "Connection": "close", "Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Content-Length": "28"}	\N	0.0	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	<ts>	\N	request_rejected	\N	\N	\N	\N	\N
+ <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}	queued	\N	\N	<ts>	\N	{"Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Accept": "*/*", "Host": "127.0.0.1:43639", "Content-Length": "58"}	\N	\N	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
+ <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"rejected_body_sha256": "cb755fc252d5f15a58e660e781a8099fa5e0f3d84fba9d0f0356f6020a2cdf99", "rejected_body_bytes": 28, "preview": "{\"heartbeat\": {\"status\": 0}}", "preview_truncated": false}	failed	Missing Bearer Token	\N	<ts>	\N	{"Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Accept": "*/*", "Host": "127.0.0.1:43639", "Content-Length": "28"}	\N	0.0	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	<ts>	\N	request_rejected	\N	\N	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	req-0000	{"heartbeat": {"status": 0}, "monitor": {"name": "web-0"}, "msg": "\u00dcn\u00efc\u00f8d\u00e9 \u2713"}	processed	\N	1000	<ts>	create	{"Content-Type": "application/json"}	\N	\N	203.0.113.7	0	\N	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	req-0001	{"heartbeat": {"status": 1}, "monitor": {"name": "web-1"}, "msg": "\u00dcn\u00efc\u00f8d\u00e9 \u2713"}	failed	\N	\N	<ts>	\N	{"Content-Type": "application/json"}	\N	\N	203.0.113.7	0	\N	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	req-0002	{"heartbeat": {"status": 0}, "monitor": {"name": "web-2"}, "msg": "\u00dcn\u00efc\u00f8d\u00e9 \u2713"}	dlq	\N	\N	<ts>	\N	{"Content-Type": "application/json"}	\N	\N	203.0.113.7	0	\N	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
  ⋮
  hookwise:user-sessions:[..] set expiring ["<sid>"]
  hookwise:user-sessions:[..] set expiring ["<sid>"]
  ## queued jobs
- {"args": ["cfg-alpha-0000000000000000000000000000000000000000000000000001", {"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}, "[..]"], "kwargs": {"headers": {"Connection": "close", "Content-Length": "58", "Content-Type": "application/json", "Host": "127.0.0.1:[..]", "User-Agent": "hookwise-harness/1"}, "log_id": "[..]", "source_ip": "127.0.0.1"}, "task": "hookwise.process_webhook"}
+ {"args": ["cfg-alpha-0000000000000000000000000000000000000000000000000001", {"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}, "[..]"], "kwargs": {"headers": {"Accept": "*/*", "Content-Length": "58", "Content-Type": "application/json", "Host": "127.0.0.1:43639", "User-Agent": "hookwise-harness/1"}, "log_id": "[..]", "source_ip": "127.0.0.1"}, "task": "hookwise.process_webhook"}
```

### 813-debug-wrong-type

Arguments: `POST /api/debug/process`

at effects, line 19, column 237, char 1210: expected "….1\",\"headers\":{\"⟨H⟩ost\":\"127.0.0.1:", got "….1\",\"headers\":{\"⟨C⟩ontent-Type\":\"ap…"

effects:

```diff
  ⋮
  ## table customer_webhook
  ## table customer_webhook_delivery
  ## table delivery_outbox
- <uuid>	<uuid>	hookwise.process_webhook	{"config_id":"cfg-alpha-0000000000000000000000000000000000000000000000000001","data":{"heartbeat":{"status":0},"monitor":{"name":"web-1"}},"request_id":"<uuid>","source_ip":"127.0.0.1","headers":{"Host":"127.0.0.1:[..]","Connection":"close","Content-Type":"application/json","User-Agent":"hookwise-harness/1","Content-Length":"58"},"log_id":"<uuid>"}	dispatched	1	\N	<ts>	<ts>
+ <uuid>	<uuid>	hookwise.process_webhook	{"config_id":"cfg-alpha-0000000000000000000000000000000000000000000000000001","data":{"heartbeat":{"status":0},"monitor":{"name":"web-1"}},"request_id":"<uuid>","source_ip":"127.0.0.1","headers":{"Content-Type":"application/json","User-Agent":"hookwise-harness/1","Accept":"*/*","Host":"127.0.0.1:43639","Content-Length":"58"},"log_id":"<uuid>"}	dispatched	1	\N	<ts>	<ts>
  ## table endpoint_tag
  ## table endpoint_tag_association
  ## table event_annotation
  ⋮
  cfg-alpha-0000000000000000000000000000000000000000000000000001	Alpha uptime	fernet(alpha-bearer-token-0001)	ACME	Service Board	New	\N	\N	\N	Priority 3	heartbeat.status	0	1	\N	\N	\N	\N	\N	\N	<ts>	\N	True	False	\N	\N	False	1	\N	False	True	False	OK	\N	\N	\N	\N	False	24	\N	\N	\N	60	True	5	1	300	False	\N	\N	60	\N	False	\N	\N	\N	True	True
  cfg-bravo-0000000000000000000000000000000000000000000000000002	Bravo backups	fernet(bravo-bearer-token-0002)	\N	\N	\N	\N	\N	\N	\N	heartbeat.status	0	1	\N	\N	[{"path": "$.monitor.name", "regex": "^db-(?=prod)", "overrides": {"priority": "Priority 1"}, "stop_processing": true}]	\N	10.0.0.0/8	\N	<ts>	\N	True	False	\N	\N	False	2	\N	False	True	False	OK	\N	\N	\N	\N	False	24	\N	\N	\N	60	True	5	1	300	False	\N	\N	60	\N	False	\N	\N	\N	True	True
  ## table webhook_log
- <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}	queued	\N	\N	<ts>	\N	{"Host": "127.0.0.1:[..]", "Connection": "close", "Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Content-Length": "58"}	\N	\N	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
- <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"rejected_body_sha256": "cb755fc252d5f15a58e660e781a8099fa5e0f3d84fba9d0f0356f6020a2cdf99", "rejected_body_bytes": 28, "preview": "{\"heartbeat\": {\"status\": 0}}", "preview_truncated": false}	failed	Missing Bearer Token	\N	<ts>	\N	{"Host": "127.0.0.1:[..]", "Connection": "close", "Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Content-Length": "28"}	\N	0.0	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	<ts>	\N	request_rejected	\N	\N	\N	\N	\N
+ <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}	queued	\N	\N	<ts>	\N	{"Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Accept": "*/*", "Host": "127.0.0.1:43639", "Content-Length": "58"}	\N	\N	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
+ <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"rejected_body_sha256": "cb755fc252d5f15a58e660e781a8099fa5e0f3d84fba9d0f0356f6020a2cdf99", "rejected_body_bytes": 28, "preview": "{\"heartbeat\": {\"status\": 0}}", "preview_truncated": false}	failed	Missing Bearer Token	\N	<ts>	\N	{"Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Accept": "*/*", "Host": "127.0.0.1:43639", "Content-Length": "28"}	\N	0.0	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	<ts>	\N	request_rejected	\N	\N	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	req-0000	{"heartbeat": {"status": 0}, "monitor": {"name": "web-0"}, "msg": "\u00dcn\u00efc\u00f8d\u00e9 \u2713"}	processed	\N	1000	<ts>	create	{"Content-Type": "application/json"}	\N	\N	203.0.113.7	0	\N	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	req-0001	{"heartbeat": {"status": 1}, "monitor": {"name": "web-1"}, "msg": "\u00dcn\u00efc\u00f8d\u00e9 \u2713"}	failed	\N	\N	<ts>	\N	{"Content-Type": "application/json"}	\N	\N	203.0.113.7	0	\N	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	req-0002	{"heartbeat": {"status": 0}, "monitor": {"name": "web-2"}, "msg": "\u00dcn\u00efc\u00f8d\u00e9 \u2713"}	dlq	\N	\N	<ts>	\N	{"Content-Type": "application/json"}	\N	\N	203.0.113.7	0	\N	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
  ⋮
  hookwise:user-sessions:[..] set expiring ["<sid>"]
  hookwise:user-sessions:[..] set expiring ["<sid>"]
  ## queued jobs
- {"args": ["cfg-alpha-0000000000000000000000000000000000000000000000000001", {"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}, "[..]"], "kwargs": {"headers": {"Connection": "close", "Content-Length": "58", "Content-Type": "application/json", "Host": "127.0.0.1:[..]", "User-Agent": "hookwise-harness/1"}, "log_id": "[..]", "source_ip": "127.0.0.1"}, "task": "hookwise.process_webhook"}
+ {"args": ["cfg-alpha-0000000000000000000000000000000000000000000000000001", {"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}, "[..]"], "kwargs": {"headers": {"Accept": "*/*", "Content-Length": "58", "Content-Type": "application/json", "Host": "127.0.0.1:43639", "User-Agent": "hookwise-harness/1"}, "log_id": "[..]", "source_ip": "127.0.0.1"}, "task": "hookwise.process_webhook"}
```

### 814-debug-list-body

Arguments: `POST /api/debug/process`

at effects, line 19, column 237, char 1210: expected "….1\",\"headers\":{\"⟨H⟩ost\":\"127.0.0.1:", got "….1\",\"headers\":{\"⟨C⟩ontent-Type\":\"ap…"

effects:

```diff
  ⋮
  ## table customer_webhook
  ## table customer_webhook_delivery
  ## table delivery_outbox
- <uuid>	<uuid>	hookwise.process_webhook	{"config_id":"cfg-alpha-0000000000000000000000000000000000000000000000000001","data":{"heartbeat":{"status":0},"monitor":{"name":"web-1"}},"request_id":"<uuid>","source_ip":"127.0.0.1","headers":{"Host":"127.0.0.1:[..]","Connection":"close","Content-Type":"application/json","User-Agent":"hookwise-harness/1","Content-Length":"58"},"log_id":"<uuid>"}	dispatched	1	\N	<ts>	<ts>
+ <uuid>	<uuid>	hookwise.process_webhook	{"config_id":"cfg-alpha-0000000000000000000000000000000000000000000000000001","data":{"heartbeat":{"status":0},"monitor":{"name":"web-1"}},"request_id":"<uuid>","source_ip":"127.0.0.1","headers":{"Content-Type":"application/json","User-Agent":"hookwise-harness/1","Accept":"*/*","Host":"127.0.0.1:43639","Content-Length":"58"},"log_id":"<uuid>"}	dispatched	1	\N	<ts>	<ts>
  ## table endpoint_tag
  ## table endpoint_tag_association
  ## table event_annotation
  ⋮
  cfg-alpha-0000000000000000000000000000000000000000000000000001	Alpha uptime	fernet(alpha-bearer-token-0001)	ACME	Service Board	New	\N	\N	\N	Priority 3	heartbeat.status	0	1	\N	\N	\N	\N	\N	\N	<ts>	\N	True	False	\N	\N	False	1	\N	False	True	False	OK	\N	\N	\N	\N	False	24	\N	\N	\N	60	True	5	1	300	False	\N	\N	60	\N	False	\N	\N	\N	True	True
  cfg-bravo-0000000000000000000000000000000000000000000000000002	Bravo backups	fernet(bravo-bearer-token-0002)	\N	\N	\N	\N	\N	\N	\N	heartbeat.status	0	1	\N	\N	[{"path": "$.monitor.name", "regex": "^db-(?=prod)", "overrides": {"priority": "Priority 1"}, "stop_processing": true}]	\N	10.0.0.0/8	\N	<ts>	\N	True	False	\N	\N	False	2	\N	False	True	False	OK	\N	\N	\N	\N	False	24	\N	\N	\N	60	True	5	1	300	False	\N	\N	60	\N	False	\N	\N	\N	True	True
  ## table webhook_log
- <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}	queued	\N	\N	<ts>	\N	{"Host": "127.0.0.1:[..]", "Connection": "close", "Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Content-Length": "58"}	\N	\N	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
- <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"rejected_body_sha256": "cb755fc252d5f15a58e660e781a8099fa5e0f3d84fba9d0f0356f6020a2cdf99", "rejected_body_bytes": 28, "preview": "{\"heartbeat\": {\"status\": 0}}", "preview_truncated": false}	failed	Missing Bearer Token	\N	<ts>	\N	{"Host": "127.0.0.1:[..]", "Connection": "close", "Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Content-Length": "28"}	\N	0.0	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	<ts>	\N	request_rejected	\N	\N	\N	\N	\N
+ <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}	queued	\N	\N	<ts>	\N	{"Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Accept": "*/*", "Host": "127.0.0.1:43639", "Content-Length": "58"}	\N	\N	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
+ <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"rejected_body_sha256": "cb755fc252d5f15a58e660e781a8099fa5e0f3d84fba9d0f0356f6020a2cdf99", "rejected_body_bytes": 28, "preview": "{\"heartbeat\": {\"status\": 0}}", "preview_truncated": false}	failed	Missing Bearer Token	\N	<ts>	\N	{"Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Accept": "*/*", "Host": "127.0.0.1:43639", "Content-Length": "28"}	\N	0.0	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	<ts>	\N	request_rejected	\N	\N	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	req-0000	{"heartbeat": {"status": 0}, "monitor": {"name": "web-0"}, "msg": "\u00dcn\u00efc\u00f8d\u00e9 \u2713"}	processed	\N	1000	<ts>	create	{"Content-Type": "application/json"}	\N	\N	203.0.113.7	0	\N	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	req-0001	{"heartbeat": {"status": 1}, "monitor": {"name": "web-1"}, "msg": "\u00dcn\u00efc\u00f8d\u00e9 \u2713"}	failed	\N	\N	<ts>	\N	{"Content-Type": "application/json"}	\N	\N	203.0.113.7	0	\N	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	req-0002	{"heartbeat": {"status": 0}, "monitor": {"name": "web-2"}, "msg": "\u00dcn\u00efc\u00f8d\u00e9 \u2713"}	dlq	\N	\N	<ts>	\N	{"Content-Type": "application/json"}	\N	\N	203.0.113.7	0	\N	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
  ⋮
  hookwise:user-sessions:[..] set expiring ["<sid>"]
  hookwise:user-sessions:[..] set expiring ["<sid>"]
  ## queued jobs
- {"args": ["cfg-alpha-0000000000000000000000000000000000000000000000000001", {"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}, "[..]"], "kwargs": {"headers": {"Connection": "close", "Content-Length": "58", "Content-Type": "application/json", "Host": "127.0.0.1:[..]", "User-Agent": "hookwise-harness/1"}, "log_id": "[..]", "source_ip": "127.0.0.1"}, "task": "hookwise.process_webhook"}
+ {"args": ["cfg-alpha-0000000000000000000000000000000000000000000000000001", {"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}, "[..]"], "kwargs": {"headers": {"Accept": "*/*", "Content-Length": "58", "Content-Type": "application/json", "Host": "127.0.0.1:43639", "User-Agent": "hookwise-harness/1"}, "log_id": "[..]", "source_ip": "127.0.0.1"}, "task": "hookwise.process_webhook"}
```

### 815-debug-bad-config

Arguments: `POST /api/debug/process`

at effects, line 19, column 237, char 1210: expected "….1\",\"headers\":{\"⟨H⟩ost\":\"127.0.0.1:", got "….1\",\"headers\":{\"⟨C⟩ontent-Type\":\"ap…"

effects:

```diff
  ⋮
  ## table customer_webhook
  ## table customer_webhook_delivery
  ## table delivery_outbox
- <uuid>	<uuid>	hookwise.process_webhook	{"config_id":"cfg-alpha-0000000000000000000000000000000000000000000000000001","data":{"heartbeat":{"status":0},"monitor":{"name":"web-1"}},"request_id":"<uuid>","source_ip":"127.0.0.1","headers":{"Host":"127.0.0.1:[..]","Connection":"close","Content-Type":"application/json","User-Agent":"hookwise-harness/1","Content-Length":"58"},"log_id":"<uuid>"}	dispatched	1	\N	<ts>	<ts>
+ <uuid>	<uuid>	hookwise.process_webhook	{"config_id":"cfg-alpha-0000000000000000000000000000000000000000000000000001","data":{"heartbeat":{"status":0},"monitor":{"name":"web-1"}},"request_id":"<uuid>","source_ip":"127.0.0.1","headers":{"Content-Type":"application/json","User-Agent":"hookwise-harness/1","Accept":"*/*","Host":"127.0.0.1:43639","Content-Length":"58"},"log_id":"<uuid>"}	dispatched	1	\N	<ts>	<ts>
  ## table endpoint_tag
  ## table endpoint_tag_association
  ## table event_annotation
  ⋮
  cfg-alpha-0000000000000000000000000000000000000000000000000001	Alpha uptime	fernet(alpha-bearer-token-0001)	ACME	Service Board	New	\N	\N	\N	Priority 3	heartbeat.status	0	1	\N	\N	\N	\N	\N	\N	<ts>	\N	True	False	\N	\N	False	1	\N	False	True	False	OK	\N	\N	\N	\N	False	24	\N	\N	\N	60	True	5	1	300	False	\N	\N	60	\N	False	\N	\N	\N	True	True
  cfg-bravo-0000000000000000000000000000000000000000000000000002	Bravo backups	fernet(bravo-bearer-token-0002)	\N	\N	\N	\N	\N	\N	\N	heartbeat.status	0	1	\N	\N	[{"path": "$.monitor.name", "regex": "^db-(?=prod)", "overrides": {"priority": "Priority 1"}, "stop_processing": true}]	\N	10.0.0.0/8	\N	<ts>	\N	True	False	\N	\N	False	2	\N	False	True	False	OK	\N	\N	\N	\N	False	24	\N	\N	\N	60	True	5	1	300	False	\N	\N	60	\N	False	\N	\N	\N	True	True
  ## table webhook_log
- <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}	queued	\N	\N	<ts>	\N	{"Host": "127.0.0.1:[..]", "Connection": "close", "Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Content-Length": "58"}	\N	\N	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
- <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"rejected_body_sha256": "cb755fc252d5f15a58e660e781a8099fa5e0f3d84fba9d0f0356f6020a2cdf99", "rejected_body_bytes": 28, "preview": "{\"heartbeat\": {\"status\": 0}}", "preview_truncated": false}	failed	Missing Bearer Token	\N	<ts>	\N	{"Host": "127.0.0.1:[..]", "Connection": "close", "Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Content-Length": "28"}	\N	0.0	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	<ts>	\N	request_rejected	\N	\N	\N	\N	\N
+ <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}	queued	\N	\N	<ts>	\N	{"Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Accept": "*/*", "Host": "127.0.0.1:43639", "Content-Length": "58"}	\N	\N	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
+ <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"rejected_body_sha256": "cb755fc252d5f15a58e660e781a8099fa5e0f3d84fba9d0f0356f6020a2cdf99", "rejected_body_bytes": 28, "preview": "{\"heartbeat\": {\"status\": 0}}", "preview_truncated": false}	failed	Missing Bearer Token	\N	<ts>	\N	{"Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Accept": "*/*", "Host": "127.0.0.1:43639", "Content-Length": "28"}	\N	0.0	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	<ts>	\N	request_rejected	\N	\N	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	req-0000	{"heartbeat": {"status": 0}, "monitor": {"name": "web-0"}, "msg": "\u00dcn\u00efc\u00f8d\u00e9 \u2713"}	processed	\N	1000	<ts>	create	{"Content-Type": "application/json"}	\N	\N	203.0.113.7	0	\N	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	req-0001	{"heartbeat": {"status": 1}, "monitor": {"name": "web-1"}, "msg": "\u00dcn\u00efc\u00f8d\u00e9 \u2713"}	failed	\N	\N	<ts>	\N	{"Content-Type": "application/json"}	\N	\N	203.0.113.7	0	\N	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	req-0002	{"heartbeat": {"status": 0}, "monitor": {"name": "web-2"}, "msg": "\u00dcn\u00efc\u00f8d\u00e9 \u2713"}	dlq	\N	\N	<ts>	\N	{"Content-Type": "application/json"}	\N	\N	203.0.113.7	0	\N	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
  ⋮
  hookwise:user-sessions:[..] set expiring ["<sid>"]
  hookwise:user-sessions:[..] set expiring ["<sid>"]
  ## queued jobs
- {"args": ["cfg-alpha-0000000000000000000000000000000000000000000000000001", {"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}, "[..]"], "kwargs": {"headers": {"Connection": "close", "Content-Length": "58", "Content-Type": "application/json", "Host": "127.0.0.1:[..]", "User-Agent": "hookwise-harness/1"}, "log_id": "[..]", "source_ip": "127.0.0.1"}, "task": "hookwise.process_webhook"}
+ {"args": ["cfg-alpha-0000000000000000000000000000000000000000000000000001", {"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}, "[..]"], "kwargs": {"headers": {"Accept": "*/*", "Content-Length": "58", "Content-Type": "application/json", "Host": "127.0.0.1:43639", "User-Agent": "hookwise-harness/1"}, "log_id": "[..]", "source_ip": "127.0.0.1"}, "task": "hookwise.process_webhook"}
```

### 816-debug-anon

Arguments: `POST /api/debug/process`

at effects, line 19, column 237, char 1210: expected "….1\",\"headers\":{\"⟨H⟩ost\":\"127.0.0.1:", got "….1\",\"headers\":{\"⟨C⟩ontent-Type\":\"ap…"

effects:

```diff
  ⋮
  ## table customer_webhook
  ## table customer_webhook_delivery
  ## table delivery_outbox
- <uuid>	<uuid>	hookwise.process_webhook	{"config_id":"cfg-alpha-0000000000000000000000000000000000000000000000000001","data":{"heartbeat":{"status":0},"monitor":{"name":"web-1"}},"request_id":"<uuid>","source_ip":"127.0.0.1","headers":{"Host":"127.0.0.1:[..]","Connection":"close","Content-Type":"application/json","User-Agent":"hookwise-harness/1","Content-Length":"58"},"log_id":"<uuid>"}	dispatched	1	\N	<ts>	<ts>
+ <uuid>	<uuid>	hookwise.process_webhook	{"config_id":"cfg-alpha-0000000000000000000000000000000000000000000000000001","data":{"heartbeat":{"status":0},"monitor":{"name":"web-1"}},"request_id":"<uuid>","source_ip":"127.0.0.1","headers":{"Content-Type":"application/json","User-Agent":"hookwise-harness/1","Accept":"*/*","Host":"127.0.0.1:43639","Content-Length":"58"},"log_id":"<uuid>"}	dispatched	1	\N	<ts>	<ts>
  ## table endpoint_tag
  ## table endpoint_tag_association
  ## table event_annotation
  ⋮
  cfg-alpha-0000000000000000000000000000000000000000000000000001	Alpha uptime	fernet(alpha-bearer-token-0001)	ACME	Service Board	New	\N	\N	\N	Priority 3	heartbeat.status	0	1	\N	\N	\N	\N	\N	\N	<ts>	\N	True	False	\N	\N	False	1	\N	False	True	False	OK	\N	\N	\N	\N	False	24	\N	\N	\N	60	True	5	1	300	False	\N	\N	60	\N	False	\N	\N	\N	True	True
  cfg-bravo-0000000000000000000000000000000000000000000000000002	Bravo backups	fernet(bravo-bearer-token-0002)	\N	\N	\N	\N	\N	\N	\N	heartbeat.status	0	1	\N	\N	[{"path": "$.monitor.name", "regex": "^db-(?=prod)", "overrides": {"priority": "Priority 1"}, "stop_processing": true}]	\N	10.0.0.0/8	\N	<ts>	\N	True	False	\N	\N	False	2	\N	False	True	False	OK	\N	\N	\N	\N	False	24	\N	\N	\N	60	True	5	1	300	False	\N	\N	60	\N	False	\N	\N	\N	True	True
  ## table webhook_log
- <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}	queued	\N	\N	<ts>	\N	{"Host": "127.0.0.1:[..]", "Connection": "close", "Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Content-Length": "58"}	\N	\N	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
- <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"rejected_body_sha256": "cb755fc252d5f15a58e660e781a8099fa5e0f3d84fba9d0f0356f6020a2cdf99", "rejected_body_bytes": 28, "preview": "{\"heartbeat\": {\"status\": 0}}", "preview_truncated": false}	failed	Missing Bearer Token	\N	<ts>	\N	{"Host": "127.0.0.1:[..]", "Connection": "close", "Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Content-Length": "28"}	\N	0.0	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	<ts>	\N	request_rejected	\N	\N	\N	\N	\N
+ <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}	queued	\N	\N	<ts>	\N	{"Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Accept": "*/*", "Host": "127.0.0.1:43639", "Content-Length": "58"}	\N	\N	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
+ <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"rejected_body_sha256": "cb755fc252d5f15a58e660e781a8099fa5e0f3d84fba9d0f0356f6020a2cdf99", "rejected_body_bytes": 28, "preview": "{\"heartbeat\": {\"status\": 0}}", "preview_truncated": false}	failed	Missing Bearer Token	\N	<ts>	\N	{"Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Accept": "*/*", "Host": "127.0.0.1:43639", "Content-Length": "28"}	\N	0.0	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	<ts>	\N	request_rejected	\N	\N	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	req-0000	{"heartbeat": {"status": 0}, "monitor": {"name": "web-0"}, "msg": "\u00dcn\u00efc\u00f8d\u00e9 \u2713"}	processed	\N	1000	<ts>	create	{"Content-Type": "application/json"}	\N	\N	203.0.113.7	0	\N	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	req-0001	{"heartbeat": {"status": 1}, "monitor": {"name": "web-1"}, "msg": "\u00dcn\u00efc\u00f8d\u00e9 \u2713"}	failed	\N	\N	<ts>	\N	{"Content-Type": "application/json"}	\N	\N	203.0.113.7	0	\N	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	req-0002	{"heartbeat": {"status": 0}, "monitor": {"name": "web-2"}, "msg": "\u00dcn\u00efc\u00f8d\u00e9 \u2713"}	dlq	\N	\N	<ts>	\N	{"Content-Type": "application/json"}	\N	\N	203.0.113.7	0	\N	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
  ⋮
  hookwise:user-sessions:[..] set expiring ["<sid>"]
  hookwise:user-sessions:[..] set expiring ["<sid>"]
  ## queued jobs
- {"args": ["cfg-alpha-0000000000000000000000000000000000000000000000000001", {"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}, "[..]"], "kwargs": {"headers": {"Connection": "close", "Content-Length": "58", "Content-Type": "application/json", "Host": "127.0.0.1:[..]", "User-Agent": "hookwise-harness/1"}, "log_id": "[..]", "source_ip": "127.0.0.1"}, "task": "hookwise.process_webhook"}
+ {"args": ["cfg-alpha-0000000000000000000000000000000000000000000000000001", {"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}, "[..]"], "kwargs": {"headers": {"Accept": "*/*", "Content-Length": "58", "Content-Type": "application/json", "Host": "127.0.0.1:43639", "User-Agent": "hookwise-harness/1"}, "log_id": "[..]", "source_ip": "127.0.0.1"}, "task": "hookwise.process_webhook"}
```

### 820-dry-run-llm

Arguments: `POST /endpoint/dry-run-llm/cfg-alpha-0000000000000000000000000000000000000000000000000001`

at effects, line 19, column 237, char 1210: expected "….1\",\"headers\":{\"⟨H⟩ost\":\"127.0.0.1:", got "….1\",\"headers\":{\"⟨C⟩ontent-Type\":\"ap…"

effects:

```diff
  ⋮
  ## table customer_webhook
  ## table customer_webhook_delivery
  ## table delivery_outbox
- <uuid>	<uuid>	hookwise.process_webhook	{"config_id":"cfg-alpha-0000000000000000000000000000000000000000000000000001","data":{"heartbeat":{"status":0},"monitor":{"name":"web-1"}},"request_id":"<uuid>","source_ip":"127.0.0.1","headers":{"Host":"127.0.0.1:[..]","Connection":"close","Content-Type":"application/json","User-Agent":"hookwise-harness/1","Content-Length":"58"},"log_id":"<uuid>"}	dispatched	1	\N	<ts>	<ts>
+ <uuid>	<uuid>	hookwise.process_webhook	{"config_id":"cfg-alpha-0000000000000000000000000000000000000000000000000001","data":{"heartbeat":{"status":0},"monitor":{"name":"web-1"}},"request_id":"<uuid>","source_ip":"127.0.0.1","headers":{"Content-Type":"application/json","User-Agent":"hookwise-harness/1","Accept":"*/*","Host":"127.0.0.1:43639","Content-Length":"58"},"log_id":"<uuid>"}	dispatched	1	\N	<ts>	<ts>
  ## table endpoint_tag
  ## table endpoint_tag_association
  ## table event_annotation
  ⋮
  cfg-alpha-0000000000000000000000000000000000000000000000000001	Alpha uptime	fernet(alpha-bearer-token-0001)	ACME	Service Board	New	\N	\N	\N	Priority 3	heartbeat.status	0	1	\N	\N	\N	\N	\N	\N	<ts>	\N	True	False	\N	\N	False	1	\N	False	True	False	OK	\N	\N	\N	\N	False	24	\N	\N	\N	60	True	5	1	300	False	\N	\N	60	\N	False	\N	\N	\N	True	True
  cfg-bravo-0000000000000000000000000000000000000000000000000002	Bravo backups	fernet(bravo-bearer-token-0002)	\N	\N	\N	\N	\N	\N	\N	heartbeat.status	0	1	\N	\N	[{"path": "$.monitor.name", "regex": "^db-(?=prod)", "overrides": {"priority": "Priority 1"}, "stop_processing": true}]	\N	10.0.0.0/8	\N	<ts>	\N	True	False	\N	\N	False	2	\N	False	True	False	OK	\N	\N	\N	\N	False	24	\N	\N	\N	60	True	5	1	300	False	\N	\N	60	\N	False	\N	\N	\N	True	True
  ## table webhook_log
- <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}	queued	\N	\N	<ts>	\N	{"Host": "127.0.0.1:[..]", "Connection": "close", "Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Content-Length": "58"}	\N	\N	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
- <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"rejected_body_sha256": "cb755fc252d5f15a58e660e781a8099fa5e0f3d84fba9d0f0356f6020a2cdf99", "rejected_body_bytes": 28, "preview": "{\"heartbeat\": {\"status\": 0}}", "preview_truncated": false}	failed	Missing Bearer Token	\N	<ts>	\N	{"Host": "127.0.0.1:[..]", "Connection": "close", "Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Content-Length": "28"}	\N	0.0	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	<ts>	\N	request_rejected	\N	\N	\N	\N	\N
+ <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}	queued	\N	\N	<ts>	\N	{"Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Accept": "*/*", "Host": "127.0.0.1:43639", "Content-Length": "58"}	\N	\N	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
+ <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"rejected_body_sha256": "cb755fc252d5f15a58e660e781a8099fa5e0f3d84fba9d0f0356f6020a2cdf99", "rejected_body_bytes": 28, "preview": "{\"heartbeat\": {\"status\": 0}}", "preview_truncated": false}	failed	Missing Bearer Token	\N	<ts>	\N	{"Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Accept": "*/*", "Host": "127.0.0.1:43639", "Content-Length": "28"}	\N	0.0	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	<ts>	\N	request_rejected	\N	\N	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	req-0000	{"heartbeat": {"status": 0}, "monitor": {"name": "web-0"}, "msg": "\u00dcn\u00efc\u00f8d\u00e9 \u2713"}	processed	\N	1000	<ts>	create	{"Content-Type": "application/json"}	\N	\N	203.0.113.7	0	\N	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	req-0001	{"heartbeat": {"status": 1}, "monitor": {"name": "web-1"}, "msg": "\u00dcn\u00efc\u00f8d\u00e9 \u2713"}	failed	\N	\N	<ts>	\N	{"Content-Type": "application/json"}	\N	\N	203.0.113.7	0	\N	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	req-0002	{"heartbeat": {"status": 0}, "monitor": {"name": "web-2"}, "msg": "\u00dcn\u00efc\u00f8d\u00e9 \u2713"}	dlq	\N	\N	<ts>	\N	{"Content-Type": "application/json"}	\N	\N	203.0.113.7	0	\N	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
  ⋮
  hookwise:user-sessions:[..] set expiring ["<sid>"]
  hookwise:user-sessions:[..] set expiring ["<sid>"]
  ## queued jobs
- {"args": ["cfg-alpha-0000000000000000000000000000000000000000000000000001", {"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}, "[..]"], "kwargs": {"headers": {"Connection": "close", "Content-Length": "58", "Content-Type": "application/json", "Host": "127.0.0.1:[..]", "User-Agent": "hookwise-harness/1"}, "log_id": "[..]", "source_ip": "127.0.0.1"}, "task": "hookwise.process_webhook"}
  {"args": ["cfg-alpha-0000000000000000000000000000000000000000000000000001", {"heartbeat": {"status": 0}, "monitor": {"name": "web-1 #CW-ACME2"}, "msg": "down"}, null], "kwargs": {}, "task": "hookwise.run_llm_rca"}
+ {"args": ["cfg-alpha-0000000000000000000000000000000000000000000000000001", {"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}, "[..]"], "kwargs": {"headers": {"Accept": "*/*", "Content-Length": "58", "Content-Type": "application/json", "Host": "127.0.0.1:43639", "User-Agent": "hookwise-harness/1"}, "log_id": "[..]", "source_ip": "127.0.0.1"}, "task": "hookwise.process_webhook"}
```

### 821-dry-run-llm-unknown

Arguments: `POST /endpoint/dry-run-llm/nope`

at effects, line 19, column 237, char 1210: expected "….1\",\"headers\":{\"⟨H⟩ost\":\"127.0.0.1:", got "….1\",\"headers\":{\"⟨C⟩ontent-Type\":\"ap…"

effects:

```diff
  ⋮
  ## table customer_webhook
  ## table customer_webhook_delivery
  ## table delivery_outbox
- <uuid>	<uuid>	hookwise.process_webhook	{"config_id":"cfg-alpha-0000000000000000000000000000000000000000000000000001","data":{"heartbeat":{"status":0},"monitor":{"name":"web-1"}},"request_id":"<uuid>","source_ip":"127.0.0.1","headers":{"Host":"127.0.0.1:[..]","Connection":"close","Content-Type":"application/json","User-Agent":"hookwise-harness/1","Content-Length":"58"},"log_id":"<uuid>"}	dispatched	1	\N	<ts>	<ts>
+ <uuid>	<uuid>	hookwise.process_webhook	{"config_id":"cfg-alpha-0000000000000000000000000000000000000000000000000001","data":{"heartbeat":{"status":0},"monitor":{"name":"web-1"}},"request_id":"<uuid>","source_ip":"127.0.0.1","headers":{"Content-Type":"application/json","User-Agent":"hookwise-harness/1","Accept":"*/*","Host":"127.0.0.1:43639","Content-Length":"58"},"log_id":"<uuid>"}	dispatched	1	\N	<ts>	<ts>
  ## table endpoint_tag
  ## table endpoint_tag_association
  ## table event_annotation
  ⋮
  cfg-alpha-0000000000000000000000000000000000000000000000000001	Alpha uptime	fernet(alpha-bearer-token-0001)	ACME	Service Board	New	\N	\N	\N	Priority 3	heartbeat.status	0	1	\N	\N	\N	\N	\N	\N	<ts>	\N	True	False	\N	\N	False	1	\N	False	True	False	OK	\N	\N	\N	\N	False	24	\N	\N	\N	60	True	5	1	300	False	\N	\N	60	\N	False	\N	\N	\N	True	True
  cfg-bravo-0000000000000000000000000000000000000000000000000002	Bravo backups	fernet(bravo-bearer-token-0002)	\N	\N	\N	\N	\N	\N	\N	heartbeat.status	0	1	\N	\N	[{"path": "$.monitor.name", "regex": "^db-(?=prod)", "overrides": {"priority": "Priority 1"}, "stop_processing": true}]	\N	10.0.0.0/8	\N	<ts>	\N	True	False	\N	\N	False	2	\N	False	True	False	OK	\N	\N	\N	\N	False	24	\N	\N	\N	60	True	5	1	300	False	\N	\N	60	\N	False	\N	\N	\N	True	True
  ## table webhook_log
- <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}	queued	\N	\N	<ts>	\N	{"Host": "127.0.0.1:[..]", "Connection": "close", "Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Content-Length": "58"}	\N	\N	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
- <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"rejected_body_sha256": "cb755fc252d5f15a58e660e781a8099fa5e0f3d84fba9d0f0356f6020a2cdf99", "rejected_body_bytes": 28, "preview": "{\"heartbeat\": {\"status\": 0}}", "preview_truncated": false}	failed	Missing Bearer Token	\N	<ts>	\N	{"Host": "127.0.0.1:[..]", "Connection": "close", "Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Content-Length": "28"}	\N	0.0	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	<ts>	\N	request_rejected	\N	\N	\N	\N	\N
+ <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}	queued	\N	\N	<ts>	\N	{"Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Accept": "*/*", "Host": "127.0.0.1:43639", "Content-Length": "58"}	\N	\N	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
+ <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"rejected_body_sha256": "cb755fc252d5f15a58e660e781a8099fa5e0f3d84fba9d0f0356f6020a2cdf99", "rejected_body_bytes": 28, "preview": "{\"heartbeat\": {\"status\": 0}}", "preview_truncated": false}	failed	Missing Bearer Token	\N	<ts>	\N	{"Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Accept": "*/*", "Host": "127.0.0.1:43639", "Content-Length": "28"}	\N	0.0	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	<ts>	\N	request_rejected	\N	\N	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	req-0000	{"heartbeat": {"status": 0}, "monitor": {"name": "web-0"}, "msg": "\u00dcn\u00efc\u00f8d\u00e9 \u2713"}	processed	\N	1000	<ts>	create	{"Content-Type": "application/json"}	\N	\N	203.0.113.7	0	\N	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	req-0001	{"heartbeat": {"status": 1}, "monitor": {"name": "web-1"}, "msg": "\u00dcn\u00efc\u00f8d\u00e9 \u2713"}	failed	\N	\N	<ts>	\N	{"Content-Type": "application/json"}	\N	\N	203.0.113.7	0	\N	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	req-0002	{"heartbeat": {"status": 0}, "monitor": {"name": "web-2"}, "msg": "\u00dcn\u00efc\u00f8d\u00e9 \u2713"}	dlq	\N	\N	<ts>	\N	{"Content-Type": "application/json"}	\N	\N	203.0.113.7	0	\N	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
  ⋮
  hookwise:user-sessions:[..] set expiring ["<sid>"]
  hookwise:user-sessions:[..] set expiring ["<sid>"]
  ## queued jobs
- {"args": ["cfg-alpha-0000000000000000000000000000000000000000000000000001", {"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}, "[..]"], "kwargs": {"headers": {"Connection": "close", "Content-Length": "58", "Content-Type": "application/json", "Host": "127.0.0.1:[..]", "User-Agent": "hookwise-harness/1"}, "log_id": "[..]", "source_ip": "127.0.0.1"}, "task": "hookwise.process_webhook"}
  {"args": ["cfg-alpha-0000000000000000000000000000000000000000000000000001", {"heartbeat": {"status": 0}, "monitor": {"name": "web-1 #CW-ACME2"}, "msg": "down"}, null], "kwargs": {}, "task": "hookwise.run_llm_rca"}
+ {"args": ["cfg-alpha-0000000000000000000000000000000000000000000000000001", {"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}, "[..]"], "kwargs": {"headers": {"Accept": "*/*", "Content-Length": "58", "Content-Type": "application/json", "Host": "127.0.0.1:43639", "User-Agent": "hookwise-harness/1"}, "log_id": "[..]", "source_ip": "127.0.0.1"}, "task": "hookwise.process_webhook"}
```

### 822-dry-run-llm-status

Arguments: `GET /endpoint/dry-run-llm/status/0b7e1a52-3f7c-4a0e-9a59-1f0d2c3b4a5d`

at effects, line 19, column 237, char 1210: expected "….1\",\"headers\":{\"⟨H⟩ost\":\"127.0.0.1:", got "….1\",\"headers\":{\"⟨C⟩ontent-Type\":\"ap…"

effects:

```diff
  ⋮
  ## table customer_webhook
  ## table customer_webhook_delivery
  ## table delivery_outbox
- <uuid>	<uuid>	hookwise.process_webhook	{"config_id":"cfg-alpha-0000000000000000000000000000000000000000000000000001","data":{"heartbeat":{"status":0},"monitor":{"name":"web-1"}},"request_id":"<uuid>","source_ip":"127.0.0.1","headers":{"Host":"127.0.0.1:[..]","Connection":"close","Content-Type":"application/json","User-Agent":"hookwise-harness/1","Content-Length":"58"},"log_id":"<uuid>"}	dispatched	1	\N	<ts>	<ts>
+ <uuid>	<uuid>	hookwise.process_webhook	{"config_id":"cfg-alpha-0000000000000000000000000000000000000000000000000001","data":{"heartbeat":{"status":0},"monitor":{"name":"web-1"}},"request_id":"<uuid>","source_ip":"127.0.0.1","headers":{"Content-Type":"application/json","User-Agent":"hookwise-harness/1","Accept":"*/*","Host":"127.0.0.1:43639","Content-Length":"58"},"log_id":"<uuid>"}	dispatched	1	\N	<ts>	<ts>
  ## table endpoint_tag
  ## table endpoint_tag_association
  ## table event_annotation
  ⋮
  cfg-alpha-0000000000000000000000000000000000000000000000000001	Alpha uptime	fernet(alpha-bearer-token-0001)	ACME	Service Board	New	\N	\N	\N	Priority 3	heartbeat.status	0	1	\N	\N	\N	\N	\N	\N	<ts>	\N	True	False	\N	\N	False	1	\N	False	True	False	OK	\N	\N	\N	\N	False	24	\N	\N	\N	60	True	5	1	300	False	\N	\N	60	\N	False	\N	\N	\N	True	True
  cfg-bravo-0000000000000000000000000000000000000000000000000002	Bravo backups	fernet(bravo-bearer-token-0002)	\N	\N	\N	\N	\N	\N	\N	heartbeat.status	0	1	\N	\N	[{"path": "$.monitor.name", "regex": "^db-(?=prod)", "overrides": {"priority": "Priority 1"}, "stop_processing": true}]	\N	10.0.0.0/8	\N	<ts>	\N	True	False	\N	\N	False	2	\N	False	True	False	OK	\N	\N	\N	\N	False	24	\N	\N	\N	60	True	5	1	300	False	\N	\N	60	\N	False	\N	\N	\N	True	True
  ## table webhook_log
- <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}	queued	\N	\N	<ts>	\N	{"Host": "127.0.0.1:[..]", "Connection": "close", "Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Content-Length": "58"}	\N	\N	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
- <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"rejected_body_sha256": "cb755fc252d5f15a58e660e781a8099fa5e0f3d84fba9d0f0356f6020a2cdf99", "rejected_body_bytes": 28, "preview": "{\"heartbeat\": {\"status\": 0}}", "preview_truncated": false}	failed	Missing Bearer Token	\N	<ts>	\N	{"Host": "127.0.0.1:[..]", "Connection": "close", "Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Content-Length": "28"}	\N	0.0	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	<ts>	\N	request_rejected	\N	\N	\N	\N	\N
+ <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}	queued	\N	\N	<ts>	\N	{"Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Accept": "*/*", "Host": "127.0.0.1:43639", "Content-Length": "58"}	\N	\N	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
+ <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"rejected_body_sha256": "cb755fc252d5f15a58e660e781a8099fa5e0f3d84fba9d0f0356f6020a2cdf99", "rejected_body_bytes": 28, "preview": "{\"heartbeat\": {\"status\": 0}}", "preview_truncated": false}	failed	Missing Bearer Token	\N	<ts>	\N	{"Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Accept": "*/*", "Host": "127.0.0.1:43639", "Content-Length": "28"}	\N	0.0	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	<ts>	\N	request_rejected	\N	\N	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	req-0000	{"heartbeat": {"status": 0}, "monitor": {"name": "web-0"}, "msg": "\u00dcn\u00efc\u00f8d\u00e9 \u2713"}	processed	\N	1000	<ts>	create	{"Content-Type": "application/json"}	\N	\N	203.0.113.7	0	\N	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	req-0001	{"heartbeat": {"status": 1}, "monitor": {"name": "web-1"}, "msg": "\u00dcn\u00efc\u00f8d\u00e9 \u2713"}	failed	\N	\N	<ts>	\N	{"Content-Type": "application/json"}	\N	\N	203.0.113.7	0	\N	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	req-0002	{"heartbeat": {"status": 0}, "monitor": {"name": "web-2"}, "msg": "\u00dcn\u00efc\u00f8d\u00e9 \u2713"}	dlq	\N	\N	<ts>	\N	{"Content-Type": "application/json"}	\N	\N	203.0.113.7	0	\N	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
  ⋮
  hookwise:user-sessions:[..] set expiring ["<sid>"]
  hookwise:user-sessions:[..] set expiring ["<sid>"]
  ## queued jobs
- {"args": ["cfg-alpha-0000000000000000000000000000000000000000000000000001", {"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}, "[..]"], "kwargs": {"headers": {"Connection": "close", "Content-Length": "58", "Content-Type": "application/json", "Host": "127.0.0.1:[..]", "User-Agent": "hookwise-harness/1"}, "log_id": "[..]", "source_ip": "127.0.0.1"}, "task": "hookwise.process_webhook"}
  {"args": ["cfg-alpha-0000000000000000000000000000000000000000000000000001", {"heartbeat": {"status": 0}, "monitor": {"name": "web-1 #CW-ACME2"}, "msg": "down"}, null], "kwargs": {}, "task": "hookwise.run_llm_rca"}
+ {"args": ["cfg-alpha-0000000000000000000000000000000000000000000000000001", {"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}, "[..]"], "kwargs": {"headers": {"Accept": "*/*", "Content-Length": "58", "Content-Type": "application/json", "Host": "127.0.0.1:43639", "User-Agent": "hookwise-harness/1"}, "log_id": "[..]", "source_ip": "127.0.0.1"}, "task": "hookwise.process_webhook"}
```

### 823-dry-run-llm-no-body

Arguments: `POST /endpoint/dry-run-llm/cfg-bravo-0000000000000000000000000000000000000000000000000002`

at effects, line 19, column 237, char 1210: expected "….1\",\"headers\":{\"⟨H⟩ost\":\"127.0.0.1:", got "….1\",\"headers\":{\"⟨C⟩ontent-Type\":\"ap…"

effects:

```diff
  ⋮
  ## table customer_webhook
  ## table customer_webhook_delivery
  ## table delivery_outbox
- <uuid>	<uuid>	hookwise.process_webhook	{"config_id":"cfg-alpha-0000000000000000000000000000000000000000000000000001","data":{"heartbeat":{"status":0},"monitor":{"name":"web-1"}},"request_id":"<uuid>","source_ip":"127.0.0.1","headers":{"Host":"127.0.0.1:[..]","Connection":"close","Content-Type":"application/json","User-Agent":"hookwise-harness/1","Content-Length":"58"},"log_id":"<uuid>"}	dispatched	1	\N	<ts>	<ts>
+ <uuid>	<uuid>	hookwise.process_webhook	{"config_id":"cfg-alpha-0000000000000000000000000000000000000000000000000001","data":{"heartbeat":{"status":0},"monitor":{"name":"web-1"}},"request_id":"<uuid>","source_ip":"127.0.0.1","headers":{"Content-Type":"application/json","User-Agent":"hookwise-harness/1","Accept":"*/*","Host":"127.0.0.1:43639","Content-Length":"58"},"log_id":"<uuid>"}	dispatched	1	\N	<ts>	<ts>
  ## table endpoint_tag
  ## table endpoint_tag_association
  ## table event_annotation
  ⋮
  cfg-alpha-0000000000000000000000000000000000000000000000000001	Alpha uptime	fernet(alpha-bearer-token-0001)	ACME	Service Board	New	\N	\N	\N	Priority 3	heartbeat.status	0	1	\N	\N	\N	\N	\N	\N	<ts>	\N	True	False	\N	\N	False	1	\N	False	True	False	OK	\N	\N	\N	\N	False	24	\N	\N	\N	60	True	5	1	300	False	\N	\N	60	\N	False	\N	\N	\N	True	True
  cfg-bravo-0000000000000000000000000000000000000000000000000002	Bravo backups	fernet(bravo-bearer-token-0002)	\N	\N	\N	\N	\N	\N	\N	heartbeat.status	0	1	\N	\N	[{"path": "$.monitor.name", "regex": "^db-(?=prod)", "overrides": {"priority": "Priority 1"}, "stop_processing": true}]	\N	10.0.0.0/8	\N	<ts>	\N	True	False	\N	\N	False	2	\N	False	True	False	OK	\N	\N	\N	\N	False	24	\N	\N	\N	60	True	5	1	300	False	\N	\N	60	\N	False	\N	\N	\N	True	True
  ## table webhook_log
- <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}	queued	\N	\N	<ts>	\N	{"Host": "127.0.0.1:[..]", "Connection": "close", "Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Content-Length": "58"}	\N	\N	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
- <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"rejected_body_sha256": "cb755fc252d5f15a58e660e781a8099fa5e0f3d84fba9d0f0356f6020a2cdf99", "rejected_body_bytes": 28, "preview": "{\"heartbeat\": {\"status\": 0}}", "preview_truncated": false}	failed	Missing Bearer Token	\N	<ts>	\N	{"Host": "127.0.0.1:[..]", "Connection": "close", "Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Content-Length": "28"}	\N	0.0	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	<ts>	\N	request_rejected	\N	\N	\N	\N	\N
+ <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}	queued	\N	\N	<ts>	\N	{"Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Accept": "*/*", "Host": "127.0.0.1:43639", "Content-Length": "58"}	\N	\N	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
+ <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"rejected_body_sha256": "cb755fc252d5f15a58e660e781a8099fa5e0f3d84fba9d0f0356f6020a2cdf99", "rejected_body_bytes": 28, "preview": "{\"heartbeat\": {\"status\": 0}}", "preview_truncated": false}	failed	Missing Bearer Token	\N	<ts>	\N	{"Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Accept": "*/*", "Host": "127.0.0.1:43639", "Content-Length": "28"}	\N	0.0	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	<ts>	\N	request_rejected	\N	\N	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	req-0000	{"heartbeat": {"status": 0}, "monitor": {"name": "web-0"}, "msg": "\u00dcn\u00efc\u00f8d\u00e9 \u2713"}	processed	\N	1000	<ts>	create	{"Content-Type": "application/json"}	\N	\N	203.0.113.7	0	\N	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	req-0001	{"heartbeat": {"status": 1}, "monitor": {"name": "web-1"}, "msg": "\u00dcn\u00efc\u00f8d\u00e9 \u2713"}	failed	\N	\N	<ts>	\N	{"Content-Type": "application/json"}	\N	\N	203.0.113.7	0	\N	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	req-0002	{"heartbeat": {"status": 0}, "monitor": {"name": "web-2"}, "msg": "\u00dcn\u00efc\u00f8d\u00e9 \u2713"}	dlq	\N	\N	<ts>	\N	{"Content-Type": "application/json"}	\N	\N	203.0.113.7	0	\N	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
  ⋮
  hookwise:user-sessions:[..] set expiring ["<sid>"]
  hookwise:user-sessions:[..] set expiring ["<sid>"]
  ## queued jobs
- {"args": ["cfg-alpha-0000000000000000000000000000000000000000000000000001", {"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}, "[..]"], "kwargs": {"headers": {"Connection": "close", "Content-Length": "58", "Content-Type": "application/json", "Host": "127.0.0.1:[..]", "User-Agent": "hookwise-harness/1"}, "log_id": "[..]", "source_ip": "127.0.0.1"}, "task": "hookwise.process_webhook"}
  {"args": ["cfg-alpha-0000000000000000000000000000000000000000000000000001", {"heartbeat": {"status": 0}, "monitor": {"name": "web-1 #CW-ACME2"}, "msg": "down"}, null], "kwargs": {}, "task": "hookwise.run_llm_rca"}
  {"args": ["cfg-bravo-0000000000000000000000000000000000000000000000000002", {}, null], "kwargs": {}, "task": "hookwise.run_llm_rca"}
+ {"args": ["cfg-alpha-0000000000000000000000000000000000000000000000000001", {"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}, "[..]"], "kwargs": {"headers": {"Accept": "*/*", "Content-Length": "58", "Content-Type": "application/json", "Host": "127.0.0.1:43639", "User-Agent": "hookwise-harness/1"}, "log_id": "[..]", "source_ip": "127.0.0.1"}, "task": "hookwise.process_webhook"}
```

### 830-test-endpoint

Arguments: `POST /endpoint/test/cfg-alpha-0000000000000000000000000000000000000000000000000001`

at effects, line 19, column 237, char 1210: expected "….1\",\"headers\":{\"⟨H⟩ost\":\"127.0.0.1:", got "….1\",\"headers\":{\"⟨C⟩ontent-Type\":\"ap…"

effects:

```diff
  ⋮
  ## table customer_webhook
  ## table customer_webhook_delivery
  ## table delivery_outbox
- <uuid>	<uuid>	hookwise.process_webhook	{"config_id":"cfg-alpha-0000000000000000000000000000000000000000000000000001","data":{"heartbeat":{"status":0},"monitor":{"name":"web-1"}},"request_id":"<uuid>","source_ip":"127.0.0.1","headers":{"Host":"127.0.0.1:[..]","Connection":"close","Content-Type":"application/json","User-Agent":"hookwise-harness/1","Content-Length":"58"},"log_id":"<uuid>"}	dispatched	1	\N	<ts>	<ts>
+ <uuid>	<uuid>	hookwise.process_webhook	{"config_id":"cfg-alpha-0000000000000000000000000000000000000000000000000001","data":{"heartbeat":{"status":0},"monitor":{"name":"web-1"}},"request_id":"<uuid>","source_ip":"127.0.0.1","headers":{"Content-Type":"application/json","User-Agent":"hookwise-harness/1","Accept":"*/*","Host":"127.0.0.1:43639","Content-Length":"58"},"log_id":"<uuid>"}	dispatched	1	\N	<ts>	<ts>
  <uuid>	<uuid>	hookwise.process_webhook	{"config_id":"cfg-alpha-0000000000000000000000000000000000000000000000000001","data":{"monitor":{"name":"Test Monitor for Alpha uptime"},"status":"0","msg":"Common test message for webhook verification","heartbeat":{"status":"0"},"title":"Manual Test Trigger","message":"This is a simulated webhook payload."},"request_id":"test_1796074289_cdbfa8f3","source_ip":"system","headers":null,"log_id":"<uuid>"}	dispatched	1	\N	<ts>	<ts>
  ## table endpoint_tag
  ## table endpoint_tag_association
  ⋮
  cfg-alpha-0000000000000000000000000000000000000000000000000001	Alpha uptime	fernet(alpha-bearer-token-0001)	ACME	Service Board	New	\N	\N	\N	Priority 3	heartbeat.status	0	1	\N	\N	\N	\N	\N	\N	<ts>	\N	True	False	\N	\N	False	1	\N	False	True	False	OK	\N	\N	\N	\N	False	24	\N	\N	\N	60	True	5	1	300	False	\N	\N	60	\N	False	\N	\N	\N	True	True
  cfg-bravo-0000000000000000000000000000000000000000000000000002	Bravo backups	fernet(bravo-bearer-token-0002)	\N	\N	\N	\N	\N	\N	\N	heartbeat.status	0	1	\N	\N	[{"path": "$.monitor.name", "regex": "^db-(?=prod)", "overrides": {"priority": "Priority 1"}, "stop_processing": true}]	\N	10.0.0.0/8	\N	<ts>	\N	True	False	\N	\N	False	2	\N	False	True	False	OK	\N	\N	\N	\N	False	24	\N	\N	\N	60	True	5	1	300	False	\N	\N	60	\N	False	\N	\N	\N	True	True
  ## table webhook_log
- <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}	queued	\N	\N	<ts>	\N	{"Host": "127.0.0.1:[..]", "Connection": "close", "Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Content-Length": "58"}	\N	\N	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
- <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"rejected_body_sha256": "cb755fc252d5f15a58e660e781a8099fa5e0f3d84fba9d0f0356f6020a2cdf99", "rejected_body_bytes": 28, "preview": "{\"heartbeat\": {\"status\": 0}}", "preview_truncated": false}	failed	Missing Bearer Token	\N	<ts>	\N	{"Host": "127.0.0.1:[..]", "Connection": "close", "Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Content-Length": "28"}	\N	0.0	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	<ts>	\N	request_rejected	\N	\N	\N	\N	\N
+ <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}	queued	\N	\N	<ts>	\N	{"Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Accept": "*/*", "Host": "127.0.0.1:43639", "Content-Length": "58"}	\N	\N	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
+ <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"rejected_body_sha256": "cb755fc252d5f15a58e660e781a8099fa5e0f3d84fba9d0f0356f6020a2cdf99", "rejected_body_bytes": 28, "preview": "{\"heartbeat\": {\"status\": 0}}", "preview_truncated": false}	failed	Missing Bearer Token	\N	<ts>	\N	{"Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Accept": "*/*", "Host": "127.0.0.1:43639", "Content-Length": "28"}	\N	0.0	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	<ts>	\N	request_rejected	\N	\N	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	req-0000	{"heartbeat": {"status": 0}, "monitor": {"name": "web-0"}, "msg": "\u00dcn\u00efc\u00f8d\u00e9 \u2713"}	processed	\N	1000	<ts>	create	{"Content-Type": "application/json"}	\N	\N	203.0.113.7	0	\N	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	req-0001	{"heartbeat": {"status": 1}, "monitor": {"name": "web-1"}, "msg": "\u00dcn\u00efc\u00f8d\u00e9 \u2713"}	failed	\N	\N	<ts>	\N	{"Content-Type": "application/json"}	\N	\N	203.0.113.7	0	\N	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	req-0002	{"heartbeat": {"status": 0}, "monitor": {"name": "web-2"}, "msg": "\u00dcn\u00efc\u00f8d\u00e9 \u2713"}	dlq	\N	\N	<ts>	\N	{"Content-Type": "application/json"}	\N	\N	203.0.113.7	0	\N	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
  ⋮
  hookwise:user-sessions:[..] set expiring ["<sid>"]
  hookwise:user-sessions:[..] set expiring ["<sid>"]
  ## queued jobs
- {"args": ["cfg-alpha-0000000000000000000000000000000000000000000000000001", {"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}, "[..]"], "kwargs": {"headers": {"Connection": "close", "Content-Length": "58", "Content-Type": "application/json", "Host": "127.0.0.1:[..]", "User-Agent": "hookwise-harness/1"}, "log_id": "[..]", "source_ip": "127.0.0.1"}, "task": "hookwise.process_webhook"}
  {"args": ["cfg-alpha-0000000000000000000000000000000000000000000000000001", {"heartbeat": {"status": 0}, "monitor": {"name": "web-1 #CW-ACME2"}, "msg": "down"}, null], "kwargs": {}, "task": "hookwise.run_llm_rca"}
  {"args": ["cfg-bravo-0000000000000000000000000000000000000000000000000002", {}, null], "kwargs": {}, "task": "hookwise.run_llm_rca"}
  {"args": ["cfg-alpha-0000000000000000000000000000000000000000000000000001", {"heartbeat": {"status": "0"}, "message": "This is a simulated webhook payload.", "monitor": {"name": "Test Monitor for Alpha uptime"}, "msg": "Common test message for webhook verification", "status": "0", "title": "Manual Test Trigger"}, "test_1796074289_cdbfa8f3"], "kwargs": {"log_id": "[..]", "source_ip": "system"}, "task": "hookwise.process_webhook"}
+ {"args": ["cfg-alpha-0000000000000000000000000000000000000000000000000001", {"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}, "[..]"], "kwargs": {"headers": {"Accept": "*/*", "Content-Length": "58", "Content-Type": "application/json", "Host": "127.0.0.1:43639", "User-Agent": "hookwise-harness/1"}, "log_id": "[..]", "source_ip": "127.0.0.1"}, "task": "hookwise.process_webhook"}
```

### 831-test-endpoint-paused

Arguments: `POST /endpoint/test/cfg-bravo-0000000000000000000000000000000000000000000000000002`

at effects, line 19, column 237, char 1210: expected "….1\",\"headers\":{\"⟨H⟩ost\":\"127.0.0.1:", got "….1\",\"headers\":{\"⟨C⟩ontent-Type\":\"ap…"

effects:

```diff
  ⋮
  ## table customer_webhook
  ## table customer_webhook_delivery
  ## table delivery_outbox
- <uuid>	<uuid>	hookwise.process_webhook	{"config_id":"cfg-alpha-0000000000000000000000000000000000000000000000000001","data":{"heartbeat":{"status":0},"monitor":{"name":"web-1"}},"request_id":"<uuid>","source_ip":"127.0.0.1","headers":{"Host":"127.0.0.1:[..]","Connection":"close","Content-Type":"application/json","User-Agent":"hookwise-harness/1","Content-Length":"58"},"log_id":"<uuid>"}	dispatched	1	\N	<ts>	<ts>
+ <uuid>	<uuid>	hookwise.process_webhook	{"config_id":"cfg-alpha-0000000000000000000000000000000000000000000000000001","data":{"heartbeat":{"status":0},"monitor":{"name":"web-1"}},"request_id":"<uuid>","source_ip":"127.0.0.1","headers":{"Content-Type":"application/json","User-Agent":"hookwise-harness/1","Accept":"*/*","Host":"127.0.0.1:43639","Content-Length":"58"},"log_id":"<uuid>"}	dispatched	1	\N	<ts>	<ts>
  <uuid>	<uuid>	hookwise.process_webhook	{"config_id":"cfg-alpha-0000000000000000000000000000000000000000000000000001","data":{"monitor":{"name":"Test Monitor for Alpha uptime"},"status":"0","msg":"Common test message for webhook verification","heartbeat":{"status":"0"},"title":"Manual Test Trigger","message":"This is a simulated webhook payload."},"request_id":"test_1796074289_cdbfa8f3","source_ip":"system","headers":null,"log_id":"<uuid>"}	dispatched	1	\N	<ts>	<ts>
  <uuid>	<uuid>	hookwise.process_webhook	{"config_id":"cfg-bravo-0000000000000000000000000000000000000000000000000002","data":{"monitor":{"name":"Test Monitor for Bravo backups"},"status":"0","msg":"Common test message for webhook verification","heartbeat":{"status":"0"},"title":"Manual Test Trigger","message":"This is a simulated webhook payload."},"request_id":"test_1796074289_e2c1976f","source_ip":"system","headers":null,"log_id":"<uuid>"}	dispatched	1	\N	<ts>	<ts>
  ## table endpoint_tag
  ⋮
  cfg-alpha-0000000000000000000000000000000000000000000000000001	Alpha uptime	fernet(alpha-bearer-token-0001)	ACME	Service Board	New	\N	\N	\N	Priority 3	heartbeat.status	0	1	\N	\N	\N	\N	\N	\N	<ts>	\N	True	False	\N	\N	False	1	\N	False	True	False	OK	\N	\N	\N	\N	False	24	\N	\N	\N	60	True	5	1	300	False	\N	\N	60	\N	False	\N	\N	\N	True	True
  cfg-bravo-0000000000000000000000000000000000000000000000000002	Bravo backups	fernet(bravo-bearer-token-0002)	\N	\N	\N	\N	\N	\N	\N	heartbeat.status	0	1	\N	\N	[{"path": "$.monitor.name", "regex": "^db-(?=prod)", "overrides": {"priority": "Priority 1"}, "stop_processing": true}]	\N	10.0.0.0/8	\N	<ts>	\N	True	False	\N	\N	False	2	\N	False	True	False	OK	\N	\N	\N	\N	False	24	\N	\N	\N	60	True	5	1	300	False	\N	\N	60	\N	False	\N	\N	\N	True	True
  ## table webhook_log
- <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}	queued	\N	\N	<ts>	\N	{"Host": "127.0.0.1:[..]", "Connection": "close", "Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Content-Length": "58"}	\N	\N	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
- <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"rejected_body_sha256": "cb755fc252d5f15a58e660e781a8099fa5e0f3d84fba9d0f0356f6020a2cdf99", "rejected_body_bytes": 28, "preview": "{\"heartbeat\": {\"status\": 0}}", "preview_truncated": false}	failed	Missing Bearer Token	\N	<ts>	\N	{"Host": "127.0.0.1:[..]", "Connection": "close", "Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Content-Length": "28"}	\N	0.0	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	<ts>	\N	request_rejected	\N	\N	\N	\N	\N
+ <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}	queued	\N	\N	<ts>	\N	{"Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Accept": "*/*", "Host": "127.0.0.1:43639", "Content-Length": "58"}	\N	\N	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
+ <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"rejected_body_sha256": "cb755fc252d5f15a58e660e781a8099fa5e0f3d84fba9d0f0356f6020a2cdf99", "rejected_body_bytes": 28, "preview": "{\"heartbeat\": {\"status\": 0}}", "preview_truncated": false}	failed	Missing Bearer Token	\N	<ts>	\N	{"Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Accept": "*/*", "Host": "127.0.0.1:43639", "Content-Length": "28"}	\N	0.0	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	<ts>	\N	request_rejected	\N	\N	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	req-0000	{"heartbeat": {"status": 0}, "monitor": {"name": "web-0"}, "msg": "\u00dcn\u00efc\u00f8d\u00e9 \u2713"}	processed	\N	1000	<ts>	create	{"Content-Type": "application/json"}	\N	\N	203.0.113.7	0	\N	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	req-0001	{"heartbeat": {"status": 1}, "monitor": {"name": "web-1"}, "msg": "\u00dcn\u00efc\u00f8d\u00e9 \u2713"}	failed	\N	\N	<ts>	\N	{"Content-Type": "application/json"}	\N	\N	203.0.113.7	0	\N	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	req-0002	{"heartbeat": {"status": 0}, "monitor": {"name": "web-2"}, "msg": "\u00dcn\u00efc\u00f8d\u00e9 \u2713"}	dlq	\N	\N	<ts>	\N	{"Content-Type": "application/json"}	\N	\N	203.0.113.7	0	\N	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
  ⋮
  hookwise:user-sessions:[..] set expiring ["<sid>"]
  hookwise:user-sessions:[..] set expiring ["<sid>"]
  ## queued jobs
- {"args": ["cfg-alpha-0000000000000000000000000000000000000000000000000001", {"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}, "[..]"], "kwargs": {"headers": {"Connection": "close", "Content-Length": "58", "Content-Type": "application/json", "Host": "127.0.0.1:[..]", "User-Agent": "hookwise-harness/1"}, "log_id": "[..]", "source_ip": "127.0.0.1"}, "task": "hookwise.process_webhook"}
  {"args": ["cfg-alpha-0000000000000000000000000000000000000000000000000001", {"heartbeat": {"status": 0}, "monitor": {"name": "web-1 #CW-ACME2"}, "msg": "down"}, null], "kwargs": {}, "task": "hookwise.run_llm_rca"}
  {"args": ["cfg-bravo-0000000000000000000000000000000000000000000000000002", {}, null], "kwargs": {}, "task": "hookwise.run_llm_rca"}
  {"args": ["cfg-alpha-0000000000000000000000000000000000000000000000000001", {"heartbeat": {"status": "0"}, "message": "This is a simulated webhook payload.", "monitor": {"name": "Test Monitor for Alpha uptime"}, "msg": "Common test message for webhook verification", "status": "0", "title": "Manual Test Trigger"}, "test_1796074289_cdbfa8f3"], "kwargs": {"log_id": "[..]", "source_ip": "system"}, "task": "hookwise.process_webhook"}
  {"args": ["cfg-bravo-0000000000000000000000000000000000000000000000000002", {"heartbeat": {"status": "0"}, "message": "This is a simulated webhook payload.", "monitor": {"name": "Test Monitor for Bravo backups"}, "msg": "Common test message for webhook verification", "status": "0", "title": "Manual Test Trigger"}, "test_1796074289_e2c1976f"], "kwargs": {"log_id": "[..]", "source_ip": "system"}, "task": "hookwise.process_webhook"}
+ {"args": ["cfg-alpha-0000000000000000000000000000000000000000000000000001", {"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}, "[..]"], "kwargs": {"headers": {"Accept": "*/*", "Content-Length": "58", "Content-Type": "application/json", "Host": "127.0.0.1:43639", "User-Agent": "hookwise-harness/1"}, "log_id": "[..]", "source_ip": "127.0.0.1"}, "task": "hookwise.process_webhook"}
```

### 832-test-endpoint-unknown

Arguments: `POST /endpoint/test/nope`

at effects, line 19, column 237, char 1210: expected "….1\",\"headers\":{\"⟨H⟩ost\":\"127.0.0.1:", got "….1\",\"headers\":{\"⟨C⟩ontent-Type\":\"ap…"

effects:

```diff
  ⋮
  ## table customer_webhook
  ## table customer_webhook_delivery
  ## table delivery_outbox
- <uuid>	<uuid>	hookwise.process_webhook	{"config_id":"cfg-alpha-0000000000000000000000000000000000000000000000000001","data":{"heartbeat":{"status":0},"monitor":{"name":"web-1"}},"request_id":"<uuid>","source_ip":"127.0.0.1","headers":{"Host":"127.0.0.1:[..]","Connection":"close","Content-Type":"application/json","User-Agent":"hookwise-harness/1","Content-Length":"58"},"log_id":"<uuid>"}	dispatched	1	\N	<ts>	<ts>
+ <uuid>	<uuid>	hookwise.process_webhook	{"config_id":"cfg-alpha-0000000000000000000000000000000000000000000000000001","data":{"heartbeat":{"status":0},"monitor":{"name":"web-1"}},"request_id":"<uuid>","source_ip":"127.0.0.1","headers":{"Content-Type":"application/json","User-Agent":"hookwise-harness/1","Accept":"*/*","Host":"127.0.0.1:43639","Content-Length":"58"},"log_id":"<uuid>"}	dispatched	1	\N	<ts>	<ts>
  <uuid>	<uuid>	hookwise.process_webhook	{"config_id":"cfg-alpha-0000000000000000000000000000000000000000000000000001","data":{"monitor":{"name":"Test Monitor for Alpha uptime"},"status":"0","msg":"Common test message for webhook verification","heartbeat":{"status":"0"},"title":"Manual Test Trigger","message":"This is a simulated webhook payload."},"request_id":"test_1796074289_cdbfa8f3","source_ip":"system","headers":null,"log_id":"<uuid>"}	dispatched	1	\N	<ts>	<ts>
  <uuid>	<uuid>	hookwise.process_webhook	{"config_id":"cfg-bravo-0000000000000000000000000000000000000000000000000002","data":{"monitor":{"name":"Test Monitor for Bravo backups"},"status":"0","msg":"Common test message for webhook verification","heartbeat":{"status":"0"},"title":"Manual Test Trigger","message":"This is a simulated webhook payload."},"request_id":"test_1796074289_e2c1976f","source_ip":"system","headers":null,"log_id":"<uuid>"}	dispatched	1	\N	<ts>	<ts>
  ## table endpoint_tag
  ⋮
  cfg-alpha-0000000000000000000000000000000000000000000000000001	Alpha uptime	fernet(alpha-bearer-token-0001)	ACME	Service Board	New	\N	\N	\N	Priority 3	heartbeat.status	0	1	\N	\N	\N	\N	\N	\N	<ts>	\N	True	False	\N	\N	False	1	\N	False	True	False	OK	\N	\N	\N	\N	False	24	\N	\N	\N	60	True	5	1	300	False	\N	\N	60	\N	False	\N	\N	\N	True	True
  cfg-bravo-0000000000000000000000000000000000000000000000000002	Bravo backups	fernet(bravo-bearer-token-0002)	\N	\N	\N	\N	\N	\N	\N	heartbeat.status	0	1	\N	\N	[{"path": "$.monitor.name", "regex": "^db-(?=prod)", "overrides": {"priority": "Priority 1"}, "stop_processing": true}]	\N	10.0.0.0/8	\N	<ts>	\N	True	False	\N	\N	False	2	\N	False	True	False	OK	\N	\N	\N	\N	False	24	\N	\N	\N	60	True	5	1	300	False	\N	\N	60	\N	False	\N	\N	\N	True	True
  ## table webhook_log
- <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}	queued	\N	\N	<ts>	\N	{"Host": "127.0.0.1:[..]", "Connection": "close", "Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Content-Length": "58"}	\N	\N	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
- <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"rejected_body_sha256": "cb755fc252d5f15a58e660e781a8099fa5e0f3d84fba9d0f0356f6020a2cdf99", "rejected_body_bytes": 28, "preview": "{\"heartbeat\": {\"status\": 0}}", "preview_truncated": false}	failed	Missing Bearer Token	\N	<ts>	\N	{"Host": "127.0.0.1:[..]", "Connection": "close", "Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Content-Length": "28"}	\N	0.0	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	<ts>	\N	request_rejected	\N	\N	\N	\N	\N
+ <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}	queued	\N	\N	<ts>	\N	{"Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Accept": "*/*", "Host": "127.0.0.1:43639", "Content-Length": "58"}	\N	\N	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
+ <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"rejected_body_sha256": "cb755fc252d5f15a58e660e781a8099fa5e0f3d84fba9d0f0356f6020a2cdf99", "rejected_body_bytes": 28, "preview": "{\"heartbeat\": {\"status\": 0}}", "preview_truncated": false}	failed	Missing Bearer Token	\N	<ts>	\N	{"Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Accept": "*/*", "Host": "127.0.0.1:43639", "Content-Length": "28"}	\N	0.0	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	<ts>	\N	request_rejected	\N	\N	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	req-0000	{"heartbeat": {"status": 0}, "monitor": {"name": "web-0"}, "msg": "\u00dcn\u00efc\u00f8d\u00e9 \u2713"}	processed	\N	1000	<ts>	create	{"Content-Type": "application/json"}	\N	\N	203.0.113.7	0	\N	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	req-0001	{"heartbeat": {"status": 1}, "monitor": {"name": "web-1"}, "msg": "\u00dcn\u00efc\u00f8d\u00e9 \u2713"}	failed	\N	\N	<ts>	\N	{"Content-Type": "application/json"}	\N	\N	203.0.113.7	0	\N	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	req-0002	{"heartbeat": {"status": 0}, "monitor": {"name": "web-2"}, "msg": "\u00dcn\u00efc\u00f8d\u00e9 \u2713"}	dlq	\N	\N	<ts>	\N	{"Content-Type": "application/json"}	\N	\N	203.0.113.7	0	\N	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
  ⋮
  hookwise:user-sessions:[..] set expiring ["<sid>"]
  hookwise:user-sessions:[..] set expiring ["<sid>"]
  ## queued jobs
- {"args": ["cfg-alpha-0000000000000000000000000000000000000000000000000001", {"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}, "[..]"], "kwargs": {"headers": {"Connection": "close", "Content-Length": "58", "Content-Type": "application/json", "Host": "127.0.0.1:[..]", "User-Agent": "hookwise-harness/1"}, "log_id": "[..]", "source_ip": "127.0.0.1"}, "task": "hookwise.process_webhook"}
  {"args": ["cfg-alpha-0000000000000000000000000000000000000000000000000001", {"heartbeat": {"status": 0}, "monitor": {"name": "web-1 #CW-ACME2"}, "msg": "down"}, null], "kwargs": {}, "task": "hookwise.run_llm_rca"}
  {"args": ["cfg-bravo-0000000000000000000000000000000000000000000000000002", {}, null], "kwargs": {}, "task": "hookwise.run_llm_rca"}
  {"args": ["cfg-alpha-0000000000000000000000000000000000000000000000000001", {"heartbeat": {"status": "0"}, "message": "This is a simulated webhook payload.", "monitor": {"name": "Test Monitor for Alpha uptime"}, "msg": "Common test message for webhook verification", "status": "0", "title": "Manual Test Trigger"}, "test_1796074289_cdbfa8f3"], "kwargs": {"log_id": "[..]", "source_ip": "system"}, "task": "hookwise.process_webhook"}
  {"args": ["cfg-bravo-0000000000000000000000000000000000000000000000000002", {"heartbeat": {"status": "0"}, "message": "This is a simulated webhook payload.", "monitor": {"name": "Test Monitor for Bravo backups"}, "msg": "Common test message for webhook verification", "status": "0", "title": "Manual Test Trigger"}, "test_1796074289_e2c1976f"], "kwargs": {"log_id": "[..]", "source_ip": "system"}, "task": "hookwise.process_webhook"}
+ {"args": ["cfg-alpha-0000000000000000000000000000000000000000000000000001", {"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}, "[..]"], "kwargs": {"headers": {"Accept": "*/*", "Content-Length": "58", "Content-Type": "application/json", "Host": "127.0.0.1:43639", "User-Agent": "hookwise-harness/1"}, "log_id": "[..]", "source_ip": "127.0.0.1"}, "task": "hookwise.process_webhook"}
```

### 833-test-endpoint-viewer

Arguments: `POST /endpoint/test/cfg-alpha-0000000000000000000000000000000000000000000000000001`

at effects, line 20, column 237, char 1353: expected "….1\",\"headers\":{\"⟨H⟩ost\":\"127.0.0.1:", got "….1\",\"headers\":{\"⟨C⟩ontent-Type\":\"ap…"

effects:

```diff
  ⋮
  ## table customer_webhook
  ## table customer_webhook_delivery
  ## table delivery_outbox
- <uuid>	<uuid>	hookwise.process_webhook	{"config_id":"cfg-alpha-0000000000000000000000000000000000000000000000000001","data":{"heartbeat":{"status":0},"monitor":{"name":"web-1"}},"request_id":"<uuid>","source_ip":"127.0.0.1","headers":{"Host":"127.0.0.1:[..]","Connection":"close","Content-Type":"application/json","User-Agent":"hookwise-harness/1","Content-Length":"58"},"log_id":"<uuid>"}	dispatched	1	\N	<ts>	<ts>
+ <uuid>	<uuid>	hookwise.process_webhook	{"config_id":"cfg-alpha-0000000000000000000000000000000000000000000000000001","data":{"heartbeat":{"status":0},"monitor":{"name":"web-1"}},"request_id":"<uuid>","source_ip":"127.0.0.1","headers":{"Content-Type":"application/json","User-Agent":"hookwise-harness/1","Accept":"*/*","Host":"127.0.0.1:43639","Content-Length":"58"},"log_id":"<uuid>"}	dispatched	1	\N	<ts>	<ts>
  <uuid>	<uuid>	hookwise.process_webhook	{"config_id":"cfg-alpha-0000000000000000000000000000000000000000000000000001","data":{"monitor":{"name":"Test Monitor for Alpha uptime"},"status":"0","msg":"Common test message for webhook verification","heartbeat":{"status":"0"},"title":"Manual Test Trigger","message":"This is a simulated webhook payload."},"request_id":"test_1796074289_cdbfa8f3","source_ip":"system","headers":null,"log_id":"<uuid>"}	dispatched	1	\N	<ts>	<ts>
  <uuid>	<uuid>	hookwise.process_webhook	{"config_id":"cfg-bravo-0000000000000000000000000000000000000000000000000002","data":{"monitor":{"name":"Test Monitor for Bravo backups"},"status":"0","msg":"Common test message for webhook verification","heartbeat":{"status":"0"},"title":"Manual Test Trigger","message":"This is a simulated webhook payload."},"request_id":"test_1796074289_e2c1976f","source_ip":"system","headers":null,"log_id":"<uuid>"}	dispatched	1	\N	<ts>	<ts>
  ## table endpoint_tag
  ⋮
  cfg-alpha-0000000000000000000000000000000000000000000000000001	Alpha uptime	fernet(alpha-bearer-token-0001)	ACME	Service Board	New	\N	\N	\N	Priority 3	heartbeat.status	0	1	\N	\N	\N	\N	\N	\N	<ts>	\N	True	False	\N	\N	False	1	\N	False	True	False	OK	\N	\N	\N	\N	False	24	\N	\N	\N	60	True	5	1	300	False	\N	\N	60	\N	False	\N	\N	\N	True	True
  cfg-bravo-0000000000000000000000000000000000000000000000000002	Bravo backups	fernet(bravo-bearer-token-0002)	\N	\N	\N	\N	\N	\N	\N	heartbeat.status	0	1	\N	\N	[{"path": "$.monitor.name", "regex": "^db-(?=prod)", "overrides": {"priority": "Priority 1"}, "stop_processing": true}]	\N	10.0.0.0/8	\N	<ts>	\N	True	False	\N	\N	False	2	\N	False	True	False	OK	\N	\N	\N	\N	False	24	\N	\N	\N	60	True	5	1	300	False	\N	\N	60	\N	False	\N	\N	\N	True	True
  ## table webhook_log
- <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}	queued	\N	\N	<ts>	\N	{"Host": "127.0.0.1:[..]", "Connection": "close", "Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Content-Length": "58"}	\N	\N	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
- <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"rejected_body_sha256": "cb755fc252d5f15a58e660e781a8099fa5e0f3d84fba9d0f0356f6020a2cdf99", "rejected_body_bytes": 28, "preview": "{\"heartbeat\": {\"status\": 0}}", "preview_truncated": false}	failed	Missing Bearer Token	\N	<ts>	\N	{"Host": "127.0.0.1:[..]", "Connection": "close", "Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Content-Length": "28"}	\N	0.0	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	<ts>	\N	request_rejected	\N	\N	\N	\N	\N
+ <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}	queued	\N	\N	<ts>	\N	{"Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Accept": "*/*", "Host": "127.0.0.1:43639", "Content-Length": "58"}	\N	\N	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
+ <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"rejected_body_sha256": "cb755fc252d5f15a58e660e781a8099fa5e0f3d84fba9d0f0356f6020a2cdf99", "rejected_body_bytes": 28, "preview": "{\"heartbeat\": {\"status\": 0}}", "preview_truncated": false}	failed	Missing Bearer Token	\N	<ts>	\N	{"Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Accept": "*/*", "Host": "127.0.0.1:43639", "Content-Length": "28"}	\N	0.0	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	<ts>	\N	request_rejected	\N	\N	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	req-0000	{"heartbeat": {"status": 0}, "monitor": {"name": "web-0"}, "msg": "\u00dcn\u00efc\u00f8d\u00e9 \u2713"}	processed	\N	1000	<ts>	create	{"Content-Type": "application/json"}	\N	\N	203.0.113.7	0	\N	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	req-0001	{"heartbeat": {"status": 1}, "monitor": {"name": "web-1"}, "msg": "\u00dcn\u00efc\u00f8d\u00e9 \u2713"}	failed	\N	\N	<ts>	\N	{"Content-Type": "application/json"}	\N	\N	203.0.113.7	0	\N	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	req-0002	{"heartbeat": {"status": 0}, "monitor": {"name": "web-2"}, "msg": "\u00dcn\u00efc\u00f8d\u00e9 \u2713"}	dlq	\N	\N	<ts>	\N	{"Content-Type": "application/json"}	\N	\N	203.0.113.7	0	\N	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
  ⋮
  hookwise:user-sessions:[..] set expiring ["<sid>"]
  hookwise:user-sessions:[..] set expiring ["<sid>"]
  ## queued jobs
- {"args": ["cfg-alpha-0000000000000000000000000000000000000000000000000001", {"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}, "[..]"], "kwargs": {"headers": {"Connection": "close", "Content-Length": "58", "Content-Type": "application/json", "Host": "127.0.0.1:[..]", "User-Agent": "hookwise-harness/1"}, "log_id": "[..]", "source_ip": "127.0.0.1"}, "task": "hookwise.process_webhook"}
  {"args": ["cfg-alpha-0000000000000000000000000000000000000000000000000001", {"heartbeat": {"status": 0}, "monitor": {"name": "web-1 #CW-ACME2"}, "msg": "down"}, null], "kwargs": {}, "task": "hookwise.run_llm_rca"}
  {"args": ["cfg-bravo-0000000000000000000000000000000000000000000000000002", {}, null], "kwargs": {}, "task": "hookwise.run_llm_rca"}
  {"args": ["cfg-alpha-0000000000000000000000000000000000000000000000000001", {"heartbeat": {"status": "0"}, "message": "This is a simulated webhook payload.", "monitor": {"name": "Test Monitor for Alpha uptime"}, "msg": "Common test message for webhook verification", "status": "0", "title": "Manual Test Trigger"}, "test_1796074289_cdbfa8f3"], "kwargs": {"log_id": "[..]", "source_ip": "system"}, "task": "hookwise.process_webhook"}
  {"args": ["cfg-bravo-0000000000000000000000000000000000000000000000000002", {"heartbeat": {"status": "0"}, "message": "This is a simulated webhook payload.", "monitor": {"name": "Test Monitor for Bravo backups"}, "msg": "Common test message for webhook verification", "status": "0", "title": "Manual Test Trigger"}, "test_1796074289_e2c1976f"], "kwargs": {"log_id": "[..]", "source_ip": "system"}, "task": "hookwise.process_webhook"}
+ {"args": ["cfg-alpha-0000000000000000000000000000000000000000000000000001", {"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}, "[..]"], "kwargs": {"headers": {"Accept": "*/*", "Content-Length": "58", "Content-Type": "application/json", "Host": "127.0.0.1:43639", "User-Agent": "hookwise-harness/1"}, "log_id": "[..]", "source_ip": "127.0.0.1"}, "task": "hookwise.process_webhook"}
```

### 840-cw-boards

Arguments: `GET /api/cw/boards`

at effects, line 22, column 237, char 1420: expected "….1\",\"headers\":{\"⟨H⟩ost\":\"127.0.0.1:", got "….1\",\"headers\":{\"⟨C⟩ontent-Type\":\"ap…"

effects:

```diff
  ⋮
  ## table customer_webhook
  ## table customer_webhook_delivery
  ## table delivery_outbox
- <uuid>	<uuid>	hookwise.process_webhook	{"config_id":"cfg-alpha-0000000000000000000000000000000000000000000000000001","data":{"heartbeat":{"status":0},"monitor":{"name":"web-1"}},"request_id":"<uuid>","source_ip":"127.0.0.1","headers":{"Host":"127.0.0.1:[..]","Connection":"close","Content-Type":"application/json","User-Agent":"hookwise-harness/1","Content-Length":"58"},"log_id":"<uuid>"}	dispatched	1	\N	<ts>	<ts>
+ <uuid>	<uuid>	hookwise.process_webhook	{"config_id":"cfg-alpha-0000000000000000000000000000000000000000000000000001","data":{"heartbeat":{"status":0},"monitor":{"name":"web-1"}},"request_id":"<uuid>","source_ip":"127.0.0.1","headers":{"Content-Type":"application/json","User-Agent":"hookwise-harness/1","Accept":"*/*","Host":"127.0.0.1:43639","Content-Length":"58"},"log_id":"<uuid>"}	dispatched	1	\N	<ts>	<ts>
  <uuid>	<uuid>	hookwise.process_webhook	{"config_id":"cfg-alpha-0000000000000000000000000000000000000000000000000001","data":{"monitor":{"name":"Test Monitor for Alpha uptime"},"status":"0","msg":"Common test message for webhook verification","heartbeat":{"status":"0"},"title":"Manual Test Trigger","message":"This is a simulated webhook payload."},"request_id":"test_1796074289_cdbfa8f3","source_ip":"system","headers":null,"log_id":"<uuid>"}	dispatched	1	\N	<ts>	<ts>
  <uuid>	<uuid>	hookwise.process_webhook	{"config_id":"cfg-bravo-0000000000000000000000000000000000000000000000000002","data":{"monitor":{"name":"Test Monitor for Bravo backups"},"status":"0","msg":"Common test message for webhook verification","heartbeat":{"status":"0"},"title":"Manual Test Trigger","message":"This is a simulated webhook payload."},"request_id":"test_1796074289_e2c1976f","source_ip":"system","headers":null,"log_id":"<uuid>"}	dispatched	1	\N	<ts>	<ts>
  ## table endpoint_tag
  ⋮
  cfg-alpha-0000000000000000000000000000000000000000000000000001	Alpha uptime	fernet(alpha-bearer-token-0001)	ACME	Service Board	New	\N	\N	\N	Priority 3	heartbeat.status	0	1	\N	\N	\N	\N	\N	\N	<ts>	\N	True	False	\N	\N	False	1	\N	False	True	False	OK	\N	\N	\N	\N	False	24	\N	\N	\N	60	True	5	1	300	False	\N	\N	60	\N	False	\N	\N	\N	True	True
  cfg-bravo-0000000000000000000000000000000000000000000000000002	Bravo backups	fernet(bravo-bearer-token-0002)	\N	\N	\N	\N	\N	\N	\N	heartbeat.status	0	1	\N	\N	[{"path": "$.monitor.name", "regex": "^db-(?=prod)", "overrides": {"priority": "Priority 1"}, "stop_processing": true}]	\N	10.0.0.0/8	\N	<ts>	\N	True	False	\N	\N	False	2	\N	False	True	False	OK	\N	\N	\N	\N	False	24	\N	\N	\N	60	True	5	1	300	False	\N	\N	60	\N	False	\N	\N	\N	True	True
  ## table webhook_log
- <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}	queued	\N	\N	<ts>	\N	{"Host": "127.0.0.1:[..]", "Connection": "close", "Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Content-Length": "58"}	\N	\N	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
- <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"rejected_body_sha256": "cb755fc252d5f15a58e660e781a8099fa5e0f3d84fba9d0f0356f6020a2cdf99", "rejected_body_bytes": 28, "preview": "{\"heartbeat\": {\"status\": 0}}", "preview_truncated": false}	failed	Missing Bearer Token	\N	<ts>	\N	{"Host": "127.0.0.1:[..]", "Connection": "close", "Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Content-Length": "28"}	\N	0.0	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	<ts>	\N	request_rejected	\N	\N	\N	\N	\N
+ <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}	queued	\N	\N	<ts>	\N	{"Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Accept": "*/*", "Host": "127.0.0.1:43639", "Content-Length": "58"}	\N	\N	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
+ <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"rejected_body_sha256": "cb755fc252d5f15a58e660e781a8099fa5e0f3d84fba9d0f0356f6020a2cdf99", "rejected_body_bytes": 28, "preview": "{\"heartbeat\": {\"status\": 0}}", "preview_truncated": false}	failed	Missing Bearer Token	\N	<ts>	\N	{"Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Accept": "*/*", "Host": "127.0.0.1:43639", "Content-Length": "28"}	\N	0.0	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	<ts>	\N	request_rejected	\N	\N	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	req-0000	{"heartbeat": {"status": 0}, "monitor": {"name": "web-0"}, "msg": "\u00dcn\u00efc\u00f8d\u00e9 \u2713"}	processed	\N	1000	<ts>	create	{"Content-Type": "application/json"}	\N	\N	203.0.113.7	0	\N	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	req-0001	{"heartbeat": {"status": 1}, "monitor": {"name": "web-1"}, "msg": "\u00dcn\u00efc\u00f8d\u00e9 \u2713"}	failed	\N	\N	<ts>	\N	{"Content-Type": "application/json"}	\N	\N	203.0.113.7	0	\N	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	req-0002	{"heartbeat": {"status": 0}, "monitor": {"name": "web-2"}, "msg": "\u00dcn\u00efc\u00f8d\u00e9 \u2713"}	dlq	\N	\N	<ts>	\N	{"Content-Type": "application/json"}	\N	\N	203.0.113.7	0	\N	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
  ⋮
  hookwise:user-sessions:[..] set expiring ["<sid>"]
  hookwise_cw_boards string expiring "[{\"id\": 1, \"name\": \"Service Board\", \"_info\": {\"x\": \"y\"}}, {\"id\": 2, \"name\": \"Ops \\u00fc\"}]"
  ## queued jobs
- {"args": ["cfg-alpha-0000000000000000000000000000000000000000000000000001", {"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}, "[..]"], "kwargs": {"headers": {"Connection": "close", "Content-Length": "58", "Content-Type": "application/json", "Host": "127.0.0.1:[..]", "User-Agent": "hookwise-harness/1"}, "log_id": "[..]", "source_ip": "127.0.0.1"}, "task": "hookwise.process_webhook"}
  {"args": ["cfg-alpha-0000000000000000000000000000000000000000000000000001", {"heartbeat": {"status": 0}, "monitor": {"name": "web-1 #CW-ACME2"}, "msg": "down"}, null], "kwargs": {}, "task": "hookwise.run_llm_rca"}
  {"args": ["cfg-bravo-0000000000000000000000000000000000000000000000000002", {}, null], "kwargs": {}, "task": "hookwise.run_llm_rca"}
  {"args": ["cfg-alpha-0000000000000000000000000000000000000000000000000001", {"heartbeat": {"status": "0"}, "message": "This is a simulated webhook payload.", "monitor": {"name": "Test Monitor for Alpha uptime"}, "msg": "Common test message for webhook verification", "status": "0", "title": "Manual Test Trigger"}, "test_1796074289_cdbfa8f3"], "kwargs": {"log_id": "[..]", "source_ip": "system"}, "task": "hookwise.process_webhook"}
  {"args": ["cfg-bravo-0000000000000000000000000000000000000000000000000002", {"heartbeat": {"status": "0"}, "message": "This is a simulated webhook payload.", "monitor": {"name": "Test Monitor for Bravo backups"}, "msg": "Common test message for webhook verification", "status": "0", "title": "Manual Test Trigger"}, "test_1796074289_e2c1976f"], "kwargs": {"log_id": "[..]", "source_ip": "system"}, "task": "hookwise.process_webhook"}
+ {"args": ["cfg-alpha-0000000000000000000000000000000000000000000000000001", {"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}, "[..]"], "kwargs": {"headers": {"Accept": "*/*", "Content-Length": "58", "Content-Type": "application/json", "Host": "127.0.0.1:43639", "User-Agent": "hookwise-harness/1"}, "log_id": "[..]", "source_ip": "127.0.0.1"}, "task": "hookwise.process_webhook"}
```

### 841-cw-boards-cached

Arguments: `GET /api/cw/boards`

at effects, line 20, column 237, char 1353: expected "….1\",\"headers\":{\"⟨H⟩ost\":\"127.0.0.1:", got "….1\",\"headers\":{\"⟨C⟩ontent-Type\":\"ap…"

effects:

```diff
  ⋮
  ## table customer_webhook
  ## table customer_webhook_delivery
  ## table delivery_outbox
- <uuid>	<uuid>	hookwise.process_webhook	{"config_id":"cfg-alpha-0000000000000000000000000000000000000000000000000001","data":{"heartbeat":{"status":0},"monitor":{"name":"web-1"}},"request_id":"<uuid>","source_ip":"127.0.0.1","headers":{"Host":"127.0.0.1:[..]","Connection":"close","Content-Type":"application/json","User-Agent":"hookwise-harness/1","Content-Length":"58"},"log_id":"<uuid>"}	dispatched	1	\N	<ts>	<ts>
+ <uuid>	<uuid>	hookwise.process_webhook	{"config_id":"cfg-alpha-0000000000000000000000000000000000000000000000000001","data":{"heartbeat":{"status":0},"monitor":{"name":"web-1"}},"request_id":"<uuid>","source_ip":"127.0.0.1","headers":{"Content-Type":"application/json","User-Agent":"hookwise-harness/1","Accept":"*/*","Host":"127.0.0.1:43639","Content-Length":"58"},"log_id":"<uuid>"}	dispatched	1	\N	<ts>	<ts>
  <uuid>	<uuid>	hookwise.process_webhook	{"config_id":"cfg-alpha-0000000000000000000000000000000000000000000000000001","data":{"monitor":{"name":"Test Monitor for Alpha uptime"},"status":"0","msg":"Common test message for webhook verification","heartbeat":{"status":"0"},"title":"Manual Test Trigger","message":"This is a simulated webhook payload."},"request_id":"test_1796074289_cdbfa8f3","source_ip":"system","headers":null,"log_id":"<uuid>"}	dispatched	1	\N	<ts>	<ts>
  <uuid>	<uuid>	hookwise.process_webhook	{"config_id":"cfg-bravo-0000000000000000000000000000000000000000000000000002","data":{"monitor":{"name":"Test Monitor for Bravo backups"},"status":"0","msg":"Common test message for webhook verification","heartbeat":{"status":"0"},"title":"Manual Test Trigger","message":"This is a simulated webhook payload."},"request_id":"test_1796074289_e2c1976f","source_ip":"system","headers":null,"log_id":"<uuid>"}	dispatched	1	\N	<ts>	<ts>
  ## table endpoint_tag
  ⋮
  cfg-alpha-0000000000000000000000000000000000000000000000000001	Alpha uptime	fernet(alpha-bearer-token-0001)	ACME	Service Board	New	\N	\N	\N	Priority 3	heartbeat.status	0	1	\N	\N	\N	\N	\N	\N	<ts>	\N	True	False	\N	\N	False	1	\N	False	True	False	OK	\N	\N	\N	\N	False	24	\N	\N	\N	60	True	5	1	300	False	\N	\N	60	\N	False	\N	\N	\N	True	True
  cfg-bravo-0000000000000000000000000000000000000000000000000002	Bravo backups	fernet(bravo-bearer-token-0002)	\N	\N	\N	\N	\N	\N	\N	heartbeat.status	0	1	\N	\N	[{"path": "$.monitor.name", "regex": "^db-(?=prod)", "overrides": {"priority": "Priority 1"}, "stop_processing": true}]	\N	10.0.0.0/8	\N	<ts>	\N	True	False	\N	\N	False	2	\N	False	True	False	OK	\N	\N	\N	\N	False	24	\N	\N	\N	60	True	5	1	300	False	\N	\N	60	\N	False	\N	\N	\N	True	True
  ## table webhook_log
- <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}	queued	\N	\N	<ts>	\N	{"Host": "127.0.0.1:[..]", "Connection": "close", "Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Content-Length": "58"}	\N	\N	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
- <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"rejected_body_sha256": "cb755fc252d5f15a58e660e781a8099fa5e0f3d84fba9d0f0356f6020a2cdf99", "rejected_body_bytes": 28, "preview": "{\"heartbeat\": {\"status\": 0}}", "preview_truncated": false}	failed	Missing Bearer Token	\N	<ts>	\N	{"Host": "127.0.0.1:[..]", "Connection": "close", "Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Content-Length": "28"}	\N	0.0	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	<ts>	\N	request_rejected	\N	\N	\N	\N	\N
+ <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}	queued	\N	\N	<ts>	\N	{"Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Accept": "*/*", "Host": "127.0.0.1:43639", "Content-Length": "58"}	\N	\N	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
+ <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"rejected_body_sha256": "cb755fc252d5f15a58e660e781a8099fa5e0f3d84fba9d0f0356f6020a2cdf99", "rejected_body_bytes": 28, "preview": "{\"heartbeat\": {\"status\": 0}}", "preview_truncated": false}	failed	Missing Bearer Token	\N	<ts>	\N	{"Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Accept": "*/*", "Host": "127.0.0.1:43639", "Content-Length": "28"}	\N	0.0	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	<ts>	\N	request_rejected	\N	\N	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	req-0000	{"heartbeat": {"status": 0}, "monitor": {"name": "web-0"}, "msg": "\u00dcn\u00efc\u00f8d\u00e9 \u2713"}	processed	\N	1000	<ts>	create	{"Content-Type": "application/json"}	\N	\N	203.0.113.7	0	\N	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	req-0001	{"heartbeat": {"status": 1}, "monitor": {"name": "web-1"}, "msg": "\u00dcn\u00efc\u00f8d\u00e9 \u2713"}	failed	\N	\N	<ts>	\N	{"Content-Type": "application/json"}	\N	\N	203.0.113.7	0	\N	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	req-0002	{"heartbeat": {"status": 0}, "monitor": {"name": "web-2"}, "msg": "\u00dcn\u00efc\u00f8d\u00e9 \u2713"}	dlq	\N	\N	<ts>	\N	{"Content-Type": "application/json"}	\N	\N	203.0.113.7	0	\N	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
  ⋮
  hookwise:user-sessions:[..] set expiring ["<sid>"]
  hookwise_cw_boards string expiring "[{\"id\": 1, \"name\": \"Service Board\", \"_info\": {\"x\": \"y\"}}, {\"id\": 2, \"name\": \"Ops \\u00fc\"}]"
  ## queued jobs
- {"args": ["cfg-alpha-0000000000000000000000000000000000000000000000000001", {"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}, "[..]"], "kwargs": {"headers": {"Connection": "close", "Content-Length": "58", "Content-Type": "application/json", "Host": "127.0.0.1:[..]", "User-Agent": "hookwise-harness/1"}, "log_id": "[..]", "source_ip": "127.0.0.1"}, "task": "hookwise.process_webhook"}
  {"args": ["cfg-alpha-0000000000000000000000000000000000000000000000000001", {"heartbeat": {"status": 0}, "monitor": {"name": "web-1 #CW-ACME2"}, "msg": "down"}, null], "kwargs": {}, "task": "hookwise.run_llm_rca"}
  {"args": ["cfg-bravo-0000000000000000000000000000000000000000000000000002", {}, null], "kwargs": {}, "task": "hookwise.run_llm_rca"}
  {"args": ["cfg-alpha-0000000000000000000000000000000000000000000000000001", {"heartbeat": {"status": "0"}, "message": "This is a simulated webhook payload.", "monitor": {"name": "Test Monitor for Alpha uptime"}, "msg": "Common test message for webhook verification", "status": "0", "title": "Manual Test Trigger"}, "test_1796074289_cdbfa8f3"], "kwargs": {"log_id": "[..]", "source_ip": "system"}, "task": "hookwise.process_webhook"}
  {"args": ["cfg-bravo-0000000000000000000000000000000000000000000000000002", {"heartbeat": {"status": "0"}, "message": "This is a simulated webhook payload.", "monitor": {"name": "Test Monitor for Bravo backups"}, "msg": "Common test message for webhook verification", "status": "0", "title": "Manual Test Trigger"}, "test_1796074289_e2c1976f"], "kwargs": {"log_id": "[..]", "source_ip": "system"}, "task": "hookwise.process_webhook"}
+ {"args": ["cfg-alpha-0000000000000000000000000000000000000000000000000001", {"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}, "[..]"], "kwargs": {"headers": {"Accept": "*/*", "Content-Length": "58", "Content-Type": "application/json", "Host": "127.0.0.1:43639", "User-Agent": "hookwise-harness/1"}, "log_id": "[..]", "source_ip": "127.0.0.1"}, "task": "hookwise.process_webhook"}
```

### 842-cw-priorities

Arguments: `GET /api/cw/priorities`

at effects, line 22, column 237, char 1424: expected "….1\",\"headers\":{\"⟨H⟩ost\":\"127.0.0.1:", got "….1\",\"headers\":{\"⟨C⟩ontent-Type\":\"ap…"

effects:

```diff
  ⋮
  ## table customer_webhook
  ## table customer_webhook_delivery
  ## table delivery_outbox
- <uuid>	<uuid>	hookwise.process_webhook	{"config_id":"cfg-alpha-0000000000000000000000000000000000000000000000000001","data":{"heartbeat":{"status":0},"monitor":{"name":"web-1"}},"request_id":"<uuid>","source_ip":"127.0.0.1","headers":{"Host":"127.0.0.1:[..]","Connection":"close","Content-Type":"application/json","User-Agent":"hookwise-harness/1","Content-Length":"58"},"log_id":"<uuid>"}	dispatched	1	\N	<ts>	<ts>
+ <uuid>	<uuid>	hookwise.process_webhook	{"config_id":"cfg-alpha-0000000000000000000000000000000000000000000000000001","data":{"heartbeat":{"status":0},"monitor":{"name":"web-1"}},"request_id":"<uuid>","source_ip":"127.0.0.1","headers":{"Content-Type":"application/json","User-Agent":"hookwise-harness/1","Accept":"*/*","Host":"127.0.0.1:43639","Content-Length":"58"},"log_id":"<uuid>"}	dispatched	1	\N	<ts>	<ts>
  <uuid>	<uuid>	hookwise.process_webhook	{"config_id":"cfg-alpha-0000000000000000000000000000000000000000000000000001","data":{"monitor":{"name":"Test Monitor for Alpha uptime"},"status":"0","msg":"Common test message for webhook verification","heartbeat":{"status":"0"},"title":"Manual Test Trigger","message":"This is a simulated webhook payload."},"request_id":"test_1796074289_cdbfa8f3","source_ip":"system","headers":null,"log_id":"<uuid>"}	dispatched	1	\N	<ts>	<ts>
  <uuid>	<uuid>	hookwise.process_webhook	{"config_id":"cfg-bravo-0000000000000000000000000000000000000000000000000002","data":{"monitor":{"name":"Test Monitor for Bravo backups"},"status":"0","msg":"Common test message for webhook verification","heartbeat":{"status":"0"},"title":"Manual Test Trigger","message":"This is a simulated webhook payload."},"request_id":"test_1796074289_e2c1976f","source_ip":"system","headers":null,"log_id":"<uuid>"}	dispatched	1	\N	<ts>	<ts>
  ## table endpoint_tag
  ⋮
  cfg-alpha-0000000000000000000000000000000000000000000000000001	Alpha uptime	fernet(alpha-bearer-token-0001)	ACME	Service Board	New	\N	\N	\N	Priority 3	heartbeat.status	0	1	\N	\N	\N	\N	\N	\N	<ts>	\N	True	False	\N	\N	False	1	\N	False	True	False	OK	\N	\N	\N	\N	False	24	\N	\N	\N	60	True	5	1	300	False	\N	\N	60	\N	False	\N	\N	\N	True	True
  cfg-bravo-0000000000000000000000000000000000000000000000000002	Bravo backups	fernet(bravo-bearer-token-0002)	\N	\N	\N	\N	\N	\N	\N	heartbeat.status	0	1	\N	\N	[{"path": "$.monitor.name", "regex": "^db-(?=prod)", "overrides": {"priority": "Priority 1"}, "stop_processing": true}]	\N	10.0.0.0/8	\N	<ts>	\N	True	False	\N	\N	False	2	\N	False	True	False	OK	\N	\N	\N	\N	False	24	\N	\N	\N	60	True	5	1	300	False	\N	\N	60	\N	False	\N	\N	\N	True	True
  ## table webhook_log
- <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}	queued	\N	\N	<ts>	\N	{"Host": "127.0.0.1:[..]", "Connection": "close", "Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Content-Length": "58"}	\N	\N	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
- <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"rejected_body_sha256": "cb755fc252d5f15a58e660e781a8099fa5e0f3d84fba9d0f0356f6020a2cdf99", "rejected_body_bytes": 28, "preview": "{\"heartbeat\": {\"status\": 0}}", "preview_truncated": false}	failed	Missing Bearer Token	\N	<ts>	\N	{"Host": "127.0.0.1:[..]", "Connection": "close", "Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Content-Length": "28"}	\N	0.0	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	<ts>	\N	request_rejected	\N	\N	\N	\N	\N
+ <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}	queued	\N	\N	<ts>	\N	{"Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Accept": "*/*", "Host": "127.0.0.1:43639", "Content-Length": "58"}	\N	\N	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
+ <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"rejected_body_sha256": "cb755fc252d5f15a58e660e781a8099fa5e0f3d84fba9d0f0356f6020a2cdf99", "rejected_body_bytes": 28, "preview": "{\"heartbeat\": {\"status\": 0}}", "preview_truncated": false}	failed	Missing Bearer Token	\N	<ts>	\N	{"Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Accept": "*/*", "Host": "127.0.0.1:43639", "Content-Length": "28"}	\N	0.0	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	<ts>	\N	request_rejected	\N	\N	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	req-0000	{"heartbeat": {"status": 0}, "monitor": {"name": "web-0"}, "msg": "\u00dcn\u00efc\u00f8d\u00e9 \u2713"}	processed	\N	1000	<ts>	create	{"Content-Type": "application/json"}	\N	\N	203.0.113.7	0	\N	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	req-0001	{"heartbeat": {"status": 1}, "monitor": {"name": "web-1"}, "msg": "\u00dcn\u00efc\u00f8d\u00e9 \u2713"}	failed	\N	\N	<ts>	\N	{"Content-Type": "application/json"}	\N	\N	203.0.113.7	0	\N	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	req-0002	{"heartbeat": {"status": 0}, "monitor": {"name": "web-2"}, "msg": "\u00dcn\u00efc\u00f8d\u00e9 \u2713"}	dlq	\N	\N	<ts>	\N	{"Content-Type": "application/json"}	\N	\N	203.0.113.7	0	\N	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
  ⋮
  hookwise:user-sessions:[..] set expiring ["<sid>"]
  hookwise_cw_boards string expiring "[{\"id\": 1, \"name\": \"Service Board\", \"_info\": {\"x\": \"y\"}}, {\"id\": 2, \"name\": \"Ops \\u00fc\"}]"
  ## queued jobs
- {"args": ["cfg-alpha-0000000000000000000000000000000000000000000000000001", {"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}, "[..]"], "kwargs": {"headers": {"Connection": "close", "Content-Length": "58", "Content-Type": "application/json", "Host": "127.0.0.1:[..]", "User-Agent": "hookwise-harness/1"}, "log_id": "[..]", "source_ip": "127.0.0.1"}, "task": "hookwise.process_webhook"}
  {"args": ["cfg-alpha-0000000000000000000000000000000000000000000000000001", {"heartbeat": {"status": 0}, "monitor": {"name": "web-1 #CW-ACME2"}, "msg": "down"}, null], "kwargs": {}, "task": "hookwise.run_llm_rca"}
  {"args": ["cfg-bravo-0000000000000000000000000000000000000000000000000002", {}, null], "kwargs": {}, "task": "hookwise.run_llm_rca"}
  {"args": ["cfg-alpha-0000000000000000000000000000000000000000000000000001", {"heartbeat": {"status": "0"}, "message": "This is a simulated webhook payload.", "monitor": {"name": "Test Monitor for Alpha uptime"}, "msg": "Common test message for webhook verification", "status": "0", "title": "Manual Test Trigger"}, "test_1796074289_cdbfa8f3"], "kwargs": {"log_id": "[..]", "source_ip": "system"}, "task": "hookwise.process_webhook"}
  {"args": ["cfg-bravo-0000000000000000000000000000000000000000000000000002", {"heartbeat": {"status": "0"}, "message": "This is a simulated webhook payload.", "monitor": {"name": "Test Monitor for Bravo backups"}, "msg": "Common test message for webhook verification", "status": "0", "title": "Manual Test Trigger"}, "test_1796074289_e2c1976f"], "kwargs": {"log_id": "[..]", "source_ip": "system"}, "task": "hookwise.process_webhook"}
+ {"args": ["cfg-alpha-0000000000000000000000000000000000000000000000000001", {"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}, "[..]"], "kwargs": {"headers": {"Accept": "*/*", "Content-Length": "58", "Content-Type": "application/json", "Host": "127.0.0.1:43639", "User-Agent": "hookwise-harness/1"}, "log_id": "[..]", "source_ip": "127.0.0.1"}, "task": "hookwise.process_webhook"}
```

### 843-cw-statuses

Arguments: `GET /api/cw/statuses/1`

at effects, line 22, column 237, char 1431: expected "….1\",\"headers\":{\"⟨H⟩ost\":\"127.0.0.1:", got "….1\",\"headers\":{\"⟨C⟩ontent-Type\":\"ap…"

effects:

```diff
  ⋮
  ## table customer_webhook
  ## table customer_webhook_delivery
  ## table delivery_outbox
- <uuid>	<uuid>	hookwise.process_webhook	{"config_id":"cfg-alpha-0000000000000000000000000000000000000000000000000001","data":{"heartbeat":{"status":0},"monitor":{"name":"web-1"}},"request_id":"<uuid>","source_ip":"127.0.0.1","headers":{"Host":"127.0.0.1:[..]","Connection":"close","Content-Type":"application/json","User-Agent":"hookwise-harness/1","Content-Length":"58"},"log_id":"<uuid>"}	dispatched	1	\N	<ts>	<ts>
+ <uuid>	<uuid>	hookwise.process_webhook	{"config_id":"cfg-alpha-0000000000000000000000000000000000000000000000000001","data":{"heartbeat":{"status":0},"monitor":{"name":"web-1"}},"request_id":"<uuid>","source_ip":"127.0.0.1","headers":{"Content-Type":"application/json","User-Agent":"hookwise-harness/1","Accept":"*/*","Host":"127.0.0.1:43639","Content-Length":"58"},"log_id":"<uuid>"}	dispatched	1	\N	<ts>	<ts>
  <uuid>	<uuid>	hookwise.process_webhook	{"config_id":"cfg-alpha-0000000000000000000000000000000000000000000000000001","data":{"monitor":{"name":"Test Monitor for Alpha uptime"},"status":"0","msg":"Common test message for webhook verification","heartbeat":{"status":"0"},"title":"Manual Test Trigger","message":"This is a simulated webhook payload."},"request_id":"test_1796074289_cdbfa8f3","source_ip":"system","headers":null,"log_id":"<uuid>"}	dispatched	1	\N	<ts>	<ts>
  <uuid>	<uuid>	hookwise.process_webhook	{"config_id":"cfg-bravo-0000000000000000000000000000000000000000000000000002","data":{"monitor":{"name":"Test Monitor for Bravo backups"},"status":"0","msg":"Common test message for webhook verification","heartbeat":{"status":"0"},"title":"Manual Test Trigger","message":"This is a simulated webhook payload."},"request_id":"test_1796074289_e2c1976f","source_ip":"system","headers":null,"log_id":"<uuid>"}	dispatched	1	\N	<ts>	<ts>
  ## table endpoint_tag
  ⋮
  cfg-alpha-0000000000000000000000000000000000000000000000000001	Alpha uptime	fernet(alpha-bearer-token-0001)	ACME	Service Board	New	\N	\N	\N	Priority 3	heartbeat.status	0	1	\N	\N	\N	\N	\N	\N	<ts>	\N	True	False	\N	\N	False	1	\N	False	True	False	OK	\N	\N	\N	\N	False	24	\N	\N	\N	60	True	5	1	300	False	\N	\N	60	\N	False	\N	\N	\N	True	True
  cfg-bravo-0000000000000000000000000000000000000000000000000002	Bravo backups	fernet(bravo-bearer-token-0002)	\N	\N	\N	\N	\N	\N	\N	heartbeat.status	0	1	\N	\N	[{"path": "$.monitor.name", "regex": "^db-(?=prod)", "overrides": {"priority": "Priority 1"}, "stop_processing": true}]	\N	10.0.0.0/8	\N	<ts>	\N	True	False	\N	\N	False	2	\N	False	True	False	OK	\N	\N	\N	\N	False	24	\N	\N	\N	60	True	5	1	300	False	\N	\N	60	\N	False	\N	\N	\N	True	True
  ## table webhook_log
- <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}	queued	\N	\N	<ts>	\N	{"Host": "127.0.0.1:[..]", "Connection": "close", "Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Content-Length": "58"}	\N	\N	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
- <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"rejected_body_sha256": "cb755fc252d5f15a58e660e781a8099fa5e0f3d84fba9d0f0356f6020a2cdf99", "rejected_body_bytes": 28, "preview": "{\"heartbeat\": {\"status\": 0}}", "preview_truncated": false}	failed	Missing Bearer Token	\N	<ts>	\N	{"Host": "127.0.0.1:[..]", "Connection": "close", "Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Content-Length": "28"}	\N	0.0	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	<ts>	\N	request_rejected	\N	\N	\N	\N	\N
+ <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}	queued	\N	\N	<ts>	\N	{"Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Accept": "*/*", "Host": "127.0.0.1:43639", "Content-Length": "58"}	\N	\N	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
+ <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"rejected_body_sha256": "cb755fc252d5f15a58e660e781a8099fa5e0f3d84fba9d0f0356f6020a2cdf99", "rejected_body_bytes": 28, "preview": "{\"heartbeat\": {\"status\": 0}}", "preview_truncated": false}	failed	Missing Bearer Token	\N	<ts>	\N	{"Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Accept": "*/*", "Host": "127.0.0.1:43639", "Content-Length": "28"}	\N	0.0	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	<ts>	\N	request_rejected	\N	\N	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	req-0000	{"heartbeat": {"status": 0}, "monitor": {"name": "web-0"}, "msg": "\u00dcn\u00efc\u00f8d\u00e9 \u2713"}	processed	\N	1000	<ts>	create	{"Content-Type": "application/json"}	\N	\N	203.0.113.7	0	\N	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	req-0001	{"heartbeat": {"status": 1}, "monitor": {"name": "web-1"}, "msg": "\u00dcn\u00efc\u00f8d\u00e9 \u2713"}	failed	\N	\N	<ts>	\N	{"Content-Type": "application/json"}	\N	\N	203.0.113.7	0	\N	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	req-0002	{"heartbeat": {"status": 0}, "monitor": {"name": "web-2"}, "msg": "\u00dcn\u00efc\u00f8d\u00e9 \u2713"}	dlq	\N	\N	<ts>	\N	{"Content-Type": "application/json"}	\N	\N	203.0.113.7	0	\N	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
  ⋮
  hookwise_cw_boards string expiring "[{\"id\": 1, \"name\": \"Service Board\", \"_info\": {\"x\": \"y\"}}, {\"id\": 2, \"name\": \"Ops \\u00fc\"}]"
  hookwise_cw_statuses_1 string expiring "[{\"id\": 11, \"name\": \"New\"}, {\"id\": 12, \"name\": \"Closed\", \"closedStatus\": true}]"
  ## queued jobs
- {"args": ["cfg-alpha-0000000000000000000000000000000000000000000000000001", {"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}, "[..]"], "kwargs": {"headers": {"Connection": "close", "Content-Length": "58", "Content-Type": "application/json", "Host": "127.0.0.1:[..]", "User-Agent": "hookwise-harness/1"}, "log_id": "[..]", "source_ip": "127.0.0.1"}, "task": "hookwise.process_webhook"}
  {"args": ["cfg-alpha-0000000000000000000000000000000000000000000000000001", {"heartbeat": {"status": 0}, "monitor": {"name": "web-1 #CW-ACME2"}, "msg": "down"}, null], "kwargs": {}, "task": "hookwise.run_llm_rca"}
  {"args": ["cfg-bravo-0000000000000000000000000000000000000000000000000002", {}, null], "kwargs": {}, "task": "hookwise.run_llm_rca"}
  {"args": ["cfg-alpha-0000000000000000000000000000000000000000000000000001", {"heartbeat": {"status": "0"}, "message": "This is a simulated webhook payload.", "monitor": {"name": "Test Monitor for Alpha uptime"}, "msg": "Common test message for webhook verification", "status": "0", "title": "Manual Test Trigger"}, "test_1796074289_cdbfa8f3"], "kwargs": {"log_id": "[..]", "source_ip": "system"}, "task": "hookwise.process_webhook"}
  {"args": ["cfg-bravo-0000000000000000000000000000000000000000000000000002", {"heartbeat": {"status": "0"}, "message": "This is a simulated webhook payload.", "monitor": {"name": "Test Monitor for Bravo backups"}, "msg": "Common test message for webhook verification", "status": "0", "title": "Manual Test Trigger"}, "test_1796074289_e2c1976f"], "kwargs": {"log_id": "[..]", "source_ip": "system"}, "task": "hookwise.process_webhook"}
+ {"args": ["cfg-alpha-0000000000000000000000000000000000000000000000000001", {"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}, "[..]"], "kwargs": {"headers": {"Accept": "*/*", "Content-Length": "58", "Content-Type": "application/json", "Host": "127.0.0.1:43639", "User-Agent": "hookwise-harness/1"}, "log_id": "[..]", "source_ip": "127.0.0.1"}, "task": "hookwise.process_webhook"}
```

### 844-cw-statuses-bad-id

Arguments: `GET /api/cw/statuses/abc`

at effects, line 20, column 237, char 1353: expected "….1\",\"headers\":{\"⟨H⟩ost\":\"127.0.0.1:", got "….1\",\"headers\":{\"⟨C⟩ontent-Type\":\"ap…"

effects:

```diff
  ⋮
  ## table customer_webhook
  ## table customer_webhook_delivery
  ## table delivery_outbox
- <uuid>	<uuid>	hookwise.process_webhook	{"config_id":"cfg-alpha-0000000000000000000000000000000000000000000000000001","data":{"heartbeat":{"status":0},"monitor":{"name":"web-1"}},"request_id":"<uuid>","source_ip":"127.0.0.1","headers":{"Host":"127.0.0.1:[..]","Connection":"close","Content-Type":"application/json","User-Agent":"hookwise-harness/1","Content-Length":"58"},"log_id":"<uuid>"}	dispatched	1	\N	<ts>	<ts>
+ <uuid>	<uuid>	hookwise.process_webhook	{"config_id":"cfg-alpha-0000000000000000000000000000000000000000000000000001","data":{"heartbeat":{"status":0},"monitor":{"name":"web-1"}},"request_id":"<uuid>","source_ip":"127.0.0.1","headers":{"Content-Type":"application/json","User-Agent":"hookwise-harness/1","Accept":"*/*","Host":"127.0.0.1:43639","Content-Length":"58"},"log_id":"<uuid>"}	dispatched	1	\N	<ts>	<ts>
  <uuid>	<uuid>	hookwise.process_webhook	{"config_id":"cfg-alpha-0000000000000000000000000000000000000000000000000001","data":{"monitor":{"name":"Test Monitor for Alpha uptime"},"status":"0","msg":"Common test message for webhook verification","heartbeat":{"status":"0"},"title":"Manual Test Trigger","message":"This is a simulated webhook payload."},"request_id":"test_1796074289_cdbfa8f3","source_ip":"system","headers":null,"log_id":"<uuid>"}	dispatched	1	\N	<ts>	<ts>
  <uuid>	<uuid>	hookwise.process_webhook	{"config_id":"cfg-bravo-0000000000000000000000000000000000000000000000000002","data":{"monitor":{"name":"Test Monitor for Bravo backups"},"status":"0","msg":"Common test message for webhook verification","heartbeat":{"status":"0"},"title":"Manual Test Trigger","message":"This is a simulated webhook payload."},"request_id":"test_1796074289_e2c1976f","source_ip":"system","headers":null,"log_id":"<uuid>"}	dispatched	1	\N	<ts>	<ts>
  ## table endpoint_tag
  ⋮
  cfg-alpha-0000000000000000000000000000000000000000000000000001	Alpha uptime	fernet(alpha-bearer-token-0001)	ACME	Service Board	New	\N	\N	\N	Priority 3	heartbeat.status	0	1	\N	\N	\N	\N	\N	\N	<ts>	\N	True	False	\N	\N	False	1	\N	False	True	False	OK	\N	\N	\N	\N	False	24	\N	\N	\N	60	True	5	1	300	False	\N	\N	60	\N	False	\N	\N	\N	True	True
  cfg-bravo-0000000000000000000000000000000000000000000000000002	Bravo backups	fernet(bravo-bearer-token-0002)	\N	\N	\N	\N	\N	\N	\N	heartbeat.status	0	1	\N	\N	[{"path": "$.monitor.name", "regex": "^db-(?=prod)", "overrides": {"priority": "Priority 1"}, "stop_processing": true}]	\N	10.0.0.0/8	\N	<ts>	\N	True	False	\N	\N	False	2	\N	False	True	False	OK	\N	\N	\N	\N	False	24	\N	\N	\N	60	True	5	1	300	False	\N	\N	60	\N	False	\N	\N	\N	True	True
  ## table webhook_log
- <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}	queued	\N	\N	<ts>	\N	{"Host": "127.0.0.1:[..]", "Connection": "close", "Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Content-Length": "58"}	\N	\N	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
- <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"rejected_body_sha256": "cb755fc252d5f15a58e660e781a8099fa5e0f3d84fba9d0f0356f6020a2cdf99", "rejected_body_bytes": 28, "preview": "{\"heartbeat\": {\"status\": 0}}", "preview_truncated": false}	failed	Missing Bearer Token	\N	<ts>	\N	{"Host": "127.0.0.1:[..]", "Connection": "close", "Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Content-Length": "28"}	\N	0.0	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	<ts>	\N	request_rejected	\N	\N	\N	\N	\N
+ <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}	queued	\N	\N	<ts>	\N	{"Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Accept": "*/*", "Host": "127.0.0.1:43639", "Content-Length": "58"}	\N	\N	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
+ <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"rejected_body_sha256": "cb755fc252d5f15a58e660e781a8099fa5e0f3d84fba9d0f0356f6020a2cdf99", "rejected_body_bytes": 28, "preview": "{\"heartbeat\": {\"status\": 0}}", "preview_truncated": false}	failed	Missing Bearer Token	\N	<ts>	\N	{"Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Accept": "*/*", "Host": "127.0.0.1:43639", "Content-Length": "28"}	\N	0.0	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	<ts>	\N	request_rejected	\N	\N	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	req-0000	{"heartbeat": {"status": 0}, "monitor": {"name": "web-0"}, "msg": "\u00dcn\u00efc\u00f8d\u00e9 \u2713"}	processed	\N	1000	<ts>	create	{"Content-Type": "application/json"}	\N	\N	203.0.113.7	0	\N	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	req-0001	{"heartbeat": {"status": 1}, "monitor": {"name": "web-1"}, "msg": "\u00dcn\u00efc\u00f8d\u00e9 \u2713"}	failed	\N	\N	<ts>	\N	{"Content-Type": "application/json"}	\N	\N	203.0.113.7	0	\N	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	req-0002	{"heartbeat": {"status": 0}, "monitor": {"name": "web-2"}, "msg": "\u00dcn\u00efc\u00f8d\u00e9 \u2713"}	dlq	\N	\N	<ts>	\N	{"Content-Type": "application/json"}	\N	\N	203.0.113.7	0	\N	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
  ⋮
  hookwise_cw_boards string expiring "[{\"id\": 1, \"name\": \"Service Board\", \"_info\": {\"x\": \"y\"}}, {\"id\": 2, \"name\": \"Ops \\u00fc\"}]"
  hookwise_cw_statuses_1 string expiring "[{\"id\": 11, \"name\": \"New\"}, {\"id\": 12, \"name\": \"Closed\", \"closedStatus\": true}]"
  ## queued jobs
- {"args": ["cfg-alpha-0000000000000000000000000000000000000000000000000001", {"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}, "[..]"], "kwargs": {"headers": {"Connection": "close", "Content-Length": "58", "Content-Type": "application/json", "Host": "127.0.0.1:[..]", "User-Agent": "hookwise-harness/1"}, "log_id": "[..]", "source_ip": "127.0.0.1"}, "task": "hookwise.process_webhook"}
  {"args": ["cfg-alpha-0000000000000000000000000000000000000000000000000001", {"heartbeat": {"status": 0}, "monitor": {"name": "web-1 #CW-ACME2"}, "msg": "down"}, null], "kwargs": {}, "task": "hookwise.run_llm_rca"}
  {"args": ["cfg-bravo-0000000000000000000000000000000000000000000000000002", {}, null], "kwargs": {}, "task": "hookwise.run_llm_rca"}
  {"args": ["cfg-alpha-0000000000000000000000000000000000000000000000000001", {"heartbeat": {"status": "0"}, "message": "This is a simulated webhook payload.", "monitor": {"name": "Test Monitor for Alpha uptime"}, "msg": "Common test message for webhook verification", "status": "0", "title": "Manual Test Trigger"}, "test_1796074289_cdbfa8f3"], "kwargs": {"log_id": "[..]", "source_ip": "system"}, "task": "hookwise.process_webhook"}
  {"args": ["cfg-bravo-0000000000000000000000000000000000000000000000000002", {"heartbeat": {"status": "0"}, "message": "This is a simulated webhook payload.", "monitor": {"name": "Test Monitor for Bravo backups"}, "msg": "Common test message for webhook verification", "status": "0", "title": "Manual Test Trigger"}, "test_1796074289_e2c1976f"], "kwargs": {"log_id": "[..]", "source_ip": "system"}, "task": "hookwise.process_webhook"}
+ {"args": ["cfg-alpha-0000000000000000000000000000000000000000000000000001", {"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}, "[..]"], "kwargs": {"headers": {"Accept": "*/*", "Content-Length": "58", "Content-Type": "application/json", "Host": "127.0.0.1:43639", "User-Agent": "hookwise-harness/1"}, "log_id": "[..]", "source_ip": "127.0.0.1"}, "task": "hookwise.process_webhook"}
```

### 845-cw-types

Arguments: `GET /api/cw/types/1`

at effects, line 22, column 237, char 1428: expected "….1\",\"headers\":{\"⟨H⟩ost\":\"127.0.0.1:", got "….1\",\"headers\":{\"⟨C⟩ontent-Type\":\"ap…"

effects:

```diff
  ⋮
  ## table customer_webhook
  ## table customer_webhook_delivery
  ## table delivery_outbox
- <uuid>	<uuid>	hookwise.process_webhook	{"config_id":"cfg-alpha-0000000000000000000000000000000000000000000000000001","data":{"heartbeat":{"status":0},"monitor":{"name":"web-1"}},"request_id":"<uuid>","source_ip":"127.0.0.1","headers":{"Host":"127.0.0.1:[..]","Connection":"close","Content-Type":"application/json","User-Agent":"hookwise-harness/1","Content-Length":"58"},"log_id":"<uuid>"}	dispatched	1	\N	<ts>	<ts>
+ <uuid>	<uuid>	hookwise.process_webhook	{"config_id":"cfg-alpha-0000000000000000000000000000000000000000000000000001","data":{"heartbeat":{"status":0},"monitor":{"name":"web-1"}},"request_id":"<uuid>","source_ip":"127.0.0.1","headers":{"Content-Type":"application/json","User-Agent":"hookwise-harness/1","Accept":"*/*","Host":"127.0.0.1:43639","Content-Length":"58"},"log_id":"<uuid>"}	dispatched	1	\N	<ts>	<ts>
  <uuid>	<uuid>	hookwise.process_webhook	{"config_id":"cfg-alpha-0000000000000000000000000000000000000000000000000001","data":{"monitor":{"name":"Test Monitor for Alpha uptime"},"status":"0","msg":"Common test message for webhook verification","heartbeat":{"status":"0"},"title":"Manual Test Trigger","message":"This is a simulated webhook payload."},"request_id":"test_1796074289_cdbfa8f3","source_ip":"system","headers":null,"log_id":"<uuid>"}	dispatched	1	\N	<ts>	<ts>
  <uuid>	<uuid>	hookwise.process_webhook	{"config_id":"cfg-bravo-0000000000000000000000000000000000000000000000000002","data":{"monitor":{"name":"Test Monitor for Bravo backups"},"status":"0","msg":"Common test message for webhook verification","heartbeat":{"status":"0"},"title":"Manual Test Trigger","message":"This is a simulated webhook payload."},"request_id":"test_1796074289_e2c1976f","source_ip":"system","headers":null,"log_id":"<uuid>"}	dispatched	1	\N	<ts>	<ts>
  ## table endpoint_tag
  ⋮
  cfg-alpha-0000000000000000000000000000000000000000000000000001	Alpha uptime	fernet(alpha-bearer-token-0001)	ACME	Service Board	New	\N	\N	\N	Priority 3	heartbeat.status	0	1	\N	\N	\N	\N	\N	\N	<ts>	\N	True	False	\N	\N	False	1	\N	False	True	False	OK	\N	\N	\N	\N	False	24	\N	\N	\N	60	True	5	1	300	False	\N	\N	60	\N	False	\N	\N	\N	True	True
  cfg-bravo-0000000000000000000000000000000000000000000000000002	Bravo backups	fernet(bravo-bearer-token-0002)	\N	\N	\N	\N	\N	\N	\N	heartbeat.status	0	1	\N	\N	[{"path": "$.monitor.name", "regex": "^db-(?=prod)", "overrides": {"priority": "Priority 1"}, "stop_processing": true}]	\N	10.0.0.0/8	\N	<ts>	\N	True	False	\N	\N	False	2	\N	False	True	False	OK	\N	\N	\N	\N	False	24	\N	\N	\N	60	True	5	1	300	False	\N	\N	60	\N	False	\N	\N	\N	True	True
  ## table webhook_log
- <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}	queued	\N	\N	<ts>	\N	{"Host": "127.0.0.1:[..]", "Connection": "close", "Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Content-Length": "58"}	\N	\N	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
- <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"rejected_body_sha256": "cb755fc252d5f15a58e660e781a8099fa5e0f3d84fba9d0f0356f6020a2cdf99", "rejected_body_bytes": 28, "preview": "{\"heartbeat\": {\"status\": 0}}", "preview_truncated": false}	failed	Missing Bearer Token	\N	<ts>	\N	{"Host": "127.0.0.1:[..]", "Connection": "close", "Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Content-Length": "28"}	\N	0.0	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	<ts>	\N	request_rejected	\N	\N	\N	\N	\N
+ <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}	queued	\N	\N	<ts>	\N	{"Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Accept": "*/*", "Host": "127.0.0.1:43639", "Content-Length": "58"}	\N	\N	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
+ <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"rejected_body_sha256": "cb755fc252d5f15a58e660e781a8099fa5e0f3d84fba9d0f0356f6020a2cdf99", "rejected_body_bytes": 28, "preview": "{\"heartbeat\": {\"status\": 0}}", "preview_truncated": false}	failed	Missing Bearer Token	\N	<ts>	\N	{"Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Accept": "*/*", "Host": "127.0.0.1:43639", "Content-Length": "28"}	\N	0.0	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	<ts>	\N	request_rejected	\N	\N	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	req-0000	{"heartbeat": {"status": 0}, "monitor": {"name": "web-0"}, "msg": "\u00dcn\u00efc\u00f8d\u00e9 \u2713"}	processed	\N	1000	<ts>	create	{"Content-Type": "application/json"}	\N	\N	203.0.113.7	0	\N	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	req-0001	{"heartbeat": {"status": 1}, "monitor": {"name": "web-1"}, "msg": "\u00dcn\u00efc\u00f8d\u00e9 \u2713"}	failed	\N	\N	<ts>	\N	{"Content-Type": "application/json"}	\N	\N	203.0.113.7	0	\N	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	req-0002	{"heartbeat": {"status": 0}, "monitor": {"name": "web-2"}, "msg": "\u00dcn\u00efc\u00f8d\u00e9 \u2713"}	dlq	\N	\N	<ts>	\N	{"Content-Type": "application/json"}	\N	\N	203.0.113.7	0	\N	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
  ⋮
  hookwise_cw_boards string expiring "[{\"id\": 1, \"name\": \"Service Board\", \"_info\": {\"x\": \"y\"}}, {\"id\": 2, \"name\": \"Ops \\u00fc\"}]"
  hookwise_cw_statuses_1 string expiring "[{\"id\": 11, \"name\": \"New\"}, {\"id\": 12, \"name\": \"Closed\", \"closedStatus\": true}]"
  ## queued jobs
- {"args": ["cfg-alpha-0000000000000000000000000000000000000000000000000001", {"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}, "[..]"], "kwargs": {"headers": {"Connection": "close", "Content-Length": "58", "Content-Type": "application/json", "Host": "127.0.0.1:[..]", "User-Agent": "hookwise-harness/1"}, "log_id": "[..]", "source_ip": "127.0.0.1"}, "task": "hookwise.process_webhook"}
  {"args": ["cfg-alpha-0000000000000000000000000000000000000000000000000001", {"heartbeat": {"status": 0}, "monitor": {"name": "web-1 #CW-ACME2"}, "msg": "down"}, null], "kwargs": {}, "task": "hookwise.run_llm_rca"}
  {"args": ["cfg-bravo-0000000000000000000000000000000000000000000000000002", {}, null], "kwargs": {}, "task": "hookwise.run_llm_rca"}
  {"args": ["cfg-alpha-0000000000000000000000000000000000000000000000000001", {"heartbeat": {"status": "0"}, "message": "This is a simulated webhook payload.", "monitor": {"name": "Test Monitor for Alpha uptime"}, "msg": "Common test message for webhook verification", "status": "0", "title": "Manual Test Trigger"}, "test_1796074289_cdbfa8f3"], "kwargs": {"log_id": "[..]", "source_ip": "system"}, "task": "hookwise.process_webhook"}
  {"args": ["cfg-bravo-0000000000000000000000000000000000000000000000000002", {"heartbeat": {"status": "0"}, "message": "This is a simulated webhook payload.", "monitor": {"name": "Test Monitor for Bravo backups"}, "msg": "Common test message for webhook verification", "status": "0", "title": "Manual Test Trigger"}, "test_1796074289_e2c1976f"], "kwargs": {"log_id": "[..]", "source_ip": "system"}, "task": "hookwise.process_webhook"}
+ {"args": ["cfg-alpha-0000000000000000000000000000000000000000000000000001", {"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}, "[..]"], "kwargs": {"headers": {"Accept": "*/*", "Content-Length": "58", "Content-Type": "application/json", "Host": "127.0.0.1:43639", "User-Agent": "hookwise-harness/1"}, "log_id": "[..]", "source_ip": "127.0.0.1"}, "task": "hookwise.process_webhook"}
```

### 846-cw-subtypes

Arguments: `GET /api/cw/subtypes/1`

at effects, line 22, column 237, char 1431: expected "….1\",\"headers\":{\"⟨H⟩ost\":\"127.0.0.1:", got "….1\",\"headers\":{\"⟨C⟩ontent-Type\":\"ap…"

effects:

```diff
  ⋮
  ## table customer_webhook
  ## table customer_webhook_delivery
  ## table delivery_outbox
- <uuid>	<uuid>	hookwise.process_webhook	{"config_id":"cfg-alpha-0000000000000000000000000000000000000000000000000001","data":{"heartbeat":{"status":0},"monitor":{"name":"web-1"}},"request_id":"<uuid>","source_ip":"127.0.0.1","headers":{"Host":"127.0.0.1:[..]","Connection":"close","Content-Type":"application/json","User-Agent":"hookwise-harness/1","Content-Length":"58"},"log_id":"<uuid>"}	dispatched	1	\N	<ts>	<ts>
+ <uuid>	<uuid>	hookwise.process_webhook	{"config_id":"cfg-alpha-0000000000000000000000000000000000000000000000000001","data":{"heartbeat":{"status":0},"monitor":{"name":"web-1"}},"request_id":"<uuid>","source_ip":"127.0.0.1","headers":{"Content-Type":"application/json","User-Agent":"hookwise-harness/1","Accept":"*/*","Host":"127.0.0.1:43639","Content-Length":"58"},"log_id":"<uuid>"}	dispatched	1	\N	<ts>	<ts>
  <uuid>	<uuid>	hookwise.process_webhook	{"config_id":"cfg-alpha-0000000000000000000000000000000000000000000000000001","data":{"monitor":{"name":"Test Monitor for Alpha uptime"},"status":"0","msg":"Common test message for webhook verification","heartbeat":{"status":"0"},"title":"Manual Test Trigger","message":"This is a simulated webhook payload."},"request_id":"test_1796074289_cdbfa8f3","source_ip":"system","headers":null,"log_id":"<uuid>"}	dispatched	1	\N	<ts>	<ts>
  <uuid>	<uuid>	hookwise.process_webhook	{"config_id":"cfg-bravo-0000000000000000000000000000000000000000000000000002","data":{"monitor":{"name":"Test Monitor for Bravo backups"},"status":"0","msg":"Common test message for webhook verification","heartbeat":{"status":"0"},"title":"Manual Test Trigger","message":"This is a simulated webhook payload."},"request_id":"test_1796074289_e2c1976f","source_ip":"system","headers":null,"log_id":"<uuid>"}	dispatched	1	\N	<ts>	<ts>
  ## table endpoint_tag
  ⋮
  cfg-alpha-0000000000000000000000000000000000000000000000000001	Alpha uptime	fernet(alpha-bearer-token-0001)	ACME	Service Board	New	\N	\N	\N	Priority 3	heartbeat.status	0	1	\N	\N	\N	\N	\N	\N	<ts>	\N	True	False	\N	\N	False	1	\N	False	True	False	OK	\N	\N	\N	\N	False	24	\N	\N	\N	60	True	5	1	300	False	\N	\N	60	\N	False	\N	\N	\N	True	True
  cfg-bravo-0000000000000000000000000000000000000000000000000002	Bravo backups	fernet(bravo-bearer-token-0002)	\N	\N	\N	\N	\N	\N	\N	heartbeat.status	0	1	\N	\N	[{"path": "$.monitor.name", "regex": "^db-(?=prod)", "overrides": {"priority": "Priority 1"}, "stop_processing": true}]	\N	10.0.0.0/8	\N	<ts>	\N	True	False	\N	\N	False	2	\N	False	True	False	OK	\N	\N	\N	\N	False	24	\N	\N	\N	60	True	5	1	300	False	\N	\N	60	\N	False	\N	\N	\N	True	True
  ## table webhook_log
- <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}	queued	\N	\N	<ts>	\N	{"Host": "127.0.0.1:[..]", "Connection": "close", "Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Content-Length": "58"}	\N	\N	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
- <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"rejected_body_sha256": "cb755fc252d5f15a58e660e781a8099fa5e0f3d84fba9d0f0356f6020a2cdf99", "rejected_body_bytes": 28, "preview": "{\"heartbeat\": {\"status\": 0}}", "preview_truncated": false}	failed	Missing Bearer Token	\N	<ts>	\N	{"Host": "127.0.0.1:[..]", "Connection": "close", "Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Content-Length": "28"}	\N	0.0	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	<ts>	\N	request_rejected	\N	\N	\N	\N	\N
+ <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}	queued	\N	\N	<ts>	\N	{"Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Accept": "*/*", "Host": "127.0.0.1:43639", "Content-Length": "58"}	\N	\N	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
+ <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"rejected_body_sha256": "cb755fc252d5f15a58e660e781a8099fa5e0f3d84fba9d0f0356f6020a2cdf99", "rejected_body_bytes": 28, "preview": "{\"heartbeat\": {\"status\": 0}}", "preview_truncated": false}	failed	Missing Bearer Token	\N	<ts>	\N	{"Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Accept": "*/*", "Host": "127.0.0.1:43639", "Content-Length": "28"}	\N	0.0	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	<ts>	\N	request_rejected	\N	\N	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	req-0000	{"heartbeat": {"status": 0}, "monitor": {"name": "web-0"}, "msg": "\u00dcn\u00efc\u00f8d\u00e9 \u2713"}	processed	\N	1000	<ts>	create	{"Content-Type": "application/json"}	\N	\N	203.0.113.7	0	\N	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	req-0001	{"heartbeat": {"status": 1}, "monitor": {"name": "web-1"}, "msg": "\u00dcn\u00efc\u00f8d\u00e9 \u2713"}	failed	\N	\N	<ts>	\N	{"Content-Type": "application/json"}	\N	\N	203.0.113.7	0	\N	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	req-0002	{"heartbeat": {"status": 0}, "monitor": {"name": "web-2"}, "msg": "\u00dcn\u00efc\u00f8d\u00e9 \u2713"}	dlq	\N	\N	<ts>	\N	{"Content-Type": "application/json"}	\N	\N	203.0.113.7	0	\N	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
  ⋮
  hookwise_cw_boards string expiring "[{\"id\": 1, \"name\": \"Service Board\", \"_info\": {\"x\": \"y\"}}, {\"id\": 2, \"name\": \"Ops \\u00fc\"}]"
  hookwise_cw_statuses_1 string expiring "[{\"id\": 11, \"name\": \"New\"}, {\"id\": 12, \"name\": \"Closed\", \"closedStatus\": true}]"
  ## queued jobs
- {"args": ["cfg-alpha-0000000000000000000000000000000000000000000000000001", {"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}, "[..]"], "kwargs": {"headers": {"Connection": "close", "Content-Length": "58", "Content-Type": "application/json", "Host": "127.0.0.1:[..]", "User-Agent": "hookwise-harness/1"}, "log_id": "[..]", "source_ip": "127.0.0.1"}, "task": "hookwise.process_webhook"}
  {"args": ["cfg-alpha-0000000000000000000000000000000000000000000000000001", {"heartbeat": {"status": 0}, "monitor": {"name": "web-1 #CW-ACME2"}, "msg": "down"}, null], "kwargs": {}, "task": "hookwise.run_llm_rca"}
  {"args": ["cfg-bravo-0000000000000000000000000000000000000000000000000002", {}, null], "kwargs": {}, "task": "hookwise.run_llm_rca"}
  {"args": ["cfg-alpha-0000000000000000000000000000000000000000000000000001", {"heartbeat": {"status": "0"}, "message": "This is a simulated webhook payload.", "monitor": {"name": "Test Monitor for Alpha uptime"}, "msg": "Common test message for webhook verification", "status": "0", "title": "Manual Test Trigger"}, "test_1796074289_cdbfa8f3"], "kwargs": {"log_id": "[..]", "source_ip": "system"}, "task": "hookwise.process_webhook"}
  {"args": ["cfg-bravo-0000000000000000000000000000000000000000000000000002", {"heartbeat": {"status": "0"}, "message": "This is a simulated webhook payload.", "monitor": {"name": "Test Monitor for Bravo backups"}, "msg": "Common test message for webhook verification", "status": "0", "title": "Manual Test Trigger"}, "test_1796074289_e2c1976f"], "kwargs": {"log_id": "[..]", "source_ip": "system"}, "task": "hookwise.process_webhook"}
+ {"args": ["cfg-alpha-0000000000000000000000000000000000000000000000000001", {"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}, "[..]"], "kwargs": {"headers": {"Accept": "*/*", "Content-Length": "58", "Content-Type": "application/json", "Host": "127.0.0.1:43639", "User-Agent": "hookwise-harness/1"}, "log_id": "[..]", "source_ip": "127.0.0.1"}, "task": "hookwise.process_webhook"}
```

### 847-cw-items

Arguments: `GET /api/cw/items/2`

at effects, line 22, column 237, char 1428: expected "….1\",\"headers\":{\"⟨H⟩ost\":\"127.0.0.1:", got "….1\",\"headers\":{\"⟨C⟩ontent-Type\":\"ap…"

effects:

```diff
  ⋮
  ## table customer_webhook
  ## table customer_webhook_delivery
  ## table delivery_outbox
- <uuid>	<uuid>	hookwise.process_webhook	{"config_id":"cfg-alpha-0000000000000000000000000000000000000000000000000001","data":{"heartbeat":{"status":0},"monitor":{"name":"web-1"}},"request_id":"<uuid>","source_ip":"127.0.0.1","headers":{"Host":"127.0.0.1:[..]","Connection":"close","Content-Type":"application/json","User-Agent":"hookwise-harness/1","Content-Length":"58"},"log_id":"<uuid>"}	dispatched	1	\N	<ts>	<ts>
+ <uuid>	<uuid>	hookwise.process_webhook	{"config_id":"cfg-alpha-0000000000000000000000000000000000000000000000000001","data":{"heartbeat":{"status":0},"monitor":{"name":"web-1"}},"request_id":"<uuid>","source_ip":"127.0.0.1","headers":{"Content-Type":"application/json","User-Agent":"hookwise-harness/1","Accept":"*/*","Host":"127.0.0.1:43639","Content-Length":"58"},"log_id":"<uuid>"}	dispatched	1	\N	<ts>	<ts>
  <uuid>	<uuid>	hookwise.process_webhook	{"config_id":"cfg-alpha-0000000000000000000000000000000000000000000000000001","data":{"monitor":{"name":"Test Monitor for Alpha uptime"},"status":"0","msg":"Common test message for webhook verification","heartbeat":{"status":"0"},"title":"Manual Test Trigger","message":"This is a simulated webhook payload."},"request_id":"test_1796074289_cdbfa8f3","source_ip":"system","headers":null,"log_id":"<uuid>"}	dispatched	1	\N	<ts>	<ts>
  <uuid>	<uuid>	hookwise.process_webhook	{"config_id":"cfg-bravo-0000000000000000000000000000000000000000000000000002","data":{"monitor":{"name":"Test Monitor for Bravo backups"},"status":"0","msg":"Common test message for webhook verification","heartbeat":{"status":"0"},"title":"Manual Test Trigger","message":"This is a simulated webhook payload."},"request_id":"test_1796074289_e2c1976f","source_ip":"system","headers":null,"log_id":"<uuid>"}	dispatched	1	\N	<ts>	<ts>
  ## table endpoint_tag
  ⋮
  cfg-alpha-0000000000000000000000000000000000000000000000000001	Alpha uptime	fernet(alpha-bearer-token-0001)	ACME	Service Board	New	\N	\N	\N	Priority 3	heartbeat.status	0	1	\N	\N	\N	\N	\N	\N	<ts>	\N	True	False	\N	\N	False	1	\N	False	True	False	OK	\N	\N	\N	\N	False	24	\N	\N	\N	60	True	5	1	300	False	\N	\N	60	\N	False	\N	\N	\N	True	True
  cfg-bravo-0000000000000000000000000000000000000000000000000002	Bravo backups	fernet(bravo-bearer-token-0002)	\N	\N	\N	\N	\N	\N	\N	heartbeat.status	0	1	\N	\N	[{"path": "$.monitor.name", "regex": "^db-(?=prod)", "overrides": {"priority": "Priority 1"}, "stop_processing": true}]	\N	10.0.0.0/8	\N	<ts>	\N	True	False	\N	\N	False	2	\N	False	True	False	OK	\N	\N	\N	\N	False	24	\N	\N	\N	60	True	5	1	300	False	\N	\N	60	\N	False	\N	\N	\N	True	True
  ## table webhook_log
- <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}	queued	\N	\N	<ts>	\N	{"Host": "127.0.0.1:[..]", "Connection": "close", "Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Content-Length": "58"}	\N	\N	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
- <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"rejected_body_sha256": "cb755fc252d5f15a58e660e781a8099fa5e0f3d84fba9d0f0356f6020a2cdf99", "rejected_body_bytes": 28, "preview": "{\"heartbeat\": {\"status\": 0}}", "preview_truncated": false}	failed	Missing Bearer Token	\N	<ts>	\N	{"Host": "127.0.0.1:[..]", "Connection": "close", "Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Content-Length": "28"}	\N	0.0	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	<ts>	\N	request_rejected	\N	\N	\N	\N	\N
+ <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}	queued	\N	\N	<ts>	\N	{"Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Accept": "*/*", "Host": "127.0.0.1:43639", "Content-Length": "58"}	\N	\N	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
+ <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"rejected_body_sha256": "cb755fc252d5f15a58e660e781a8099fa5e0f3d84fba9d0f0356f6020a2cdf99", "rejected_body_bytes": 28, "preview": "{\"heartbeat\": {\"status\": 0}}", "preview_truncated": false}	failed	Missing Bearer Token	\N	<ts>	\N	{"Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Accept": "*/*", "Host": "127.0.0.1:43639", "Content-Length": "28"}	\N	0.0	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	<ts>	\N	request_rejected	\N	\N	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	req-0000	{"heartbeat": {"status": 0}, "monitor": {"name": "web-0"}, "msg": "\u00dcn\u00efc\u00f8d\u00e9 \u2713"}	processed	\N	1000	<ts>	create	{"Content-Type": "application/json"}	\N	\N	203.0.113.7	0	\N	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	req-0001	{"heartbeat": {"status": 1}, "monitor": {"name": "web-1"}, "msg": "\u00dcn\u00efc\u00f8d\u00e9 \u2713"}	failed	\N	\N	<ts>	\N	{"Content-Type": "application/json"}	\N	\N	203.0.113.7	0	\N	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	req-0002	{"heartbeat": {"status": 0}, "monitor": {"name": "web-2"}, "msg": "\u00dcn\u00efc\u00f8d\u00e9 \u2713"}	dlq	\N	\N	<ts>	\N	{"Content-Type": "application/json"}	\N	\N	203.0.113.7	0	\N	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
  ⋮
  hookwise_cw_items_2 string expiring "[{\"id\": 31, \"name\": \"Item A\"}, {\"id\": 32, \"name\": \"Item B\", \"inactiveFlag\": false}]"
  hookwise_cw_statuses_1 string expiring "[{\"id\": 11, \"name\": \"New\"}, {\"id\": 12, \"name\": \"Closed\", \"closedStatus\": true}]"
  ## queued jobs
- {"args": ["cfg-alpha-0000000000000000000000000000000000000000000000000001", {"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}, "[..]"], "kwargs": {"headers": {"Connection": "close", "Content-Length": "58", "Content-Type": "application/json", "Host": "127.0.0.1:[..]", "User-Agent": "hookwise-harness/1"}, "log_id": "[..]", "source_ip": "127.0.0.1"}, "task": "hookwise.process_webhook"}
  {"args": ["cfg-alpha-0000000000000000000000000000000000000000000000000001", {"heartbeat": {"status": 0}, "monitor": {"name": "web-1 #CW-ACME2"}, "msg": "down"}, null], "kwargs": {}, "task": "hookwise.run_llm_rca"}
  {"args": ["cfg-bravo-0000000000000000000000000000000000000000000000000002", {}, null], "kwargs": {}, "task": "hookwise.run_llm_rca"}
  {"args": ["cfg-alpha-0000000000000000000000000000000000000000000000000001", {"heartbeat": {"status": "0"}, "message": "This is a simulated webhook payload.", "monitor": {"name": "Test Monitor for Alpha uptime"}, "msg": "Common test message for webhook verification", "status": "0", "title": "Manual Test Trigger"}, "test_1796074289_cdbfa8f3"], "kwargs": {"log_id": "[..]", "source_ip": "system"}, "task": "hookwise.process_webhook"}
  {"args": ["cfg-bravo-0000000000000000000000000000000000000000000000000002", {"heartbeat": {"status": "0"}, "message": "This is a simulated webhook payload.", "monitor": {"name": "Test Monitor for Bravo backups"}, "msg": "Common test message for webhook verification", "status": "0", "title": "Manual Test Trigger"}, "test_1796074289_e2c1976f"], "kwargs": {"log_id": "[..]", "source_ip": "system"}, "task": "hookwise.process_webhook"}
+ {"args": ["cfg-alpha-0000000000000000000000000000000000000000000000000001", {"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}, "[..]"], "kwargs": {"headers": {"Accept": "*/*", "Content-Length": "58", "Content-Type": "application/json", "Host": "127.0.0.1:43639", "User-Agent": "hookwise-harness/1"}, "log_id": "[..]", "source_ip": "127.0.0.1"}, "task": "hookwise.process_webhook"}
```

### 848-cw-companies

Arguments: `GET /api/cw/companies`

at effects, line 22, column 237, char 1435: expected "….1\",\"headers\":{\"⟨H⟩ost\":\"127.0.0.1:", got "….1\",\"headers\":{\"⟨C⟩ontent-Type\":\"ap…"

effects:

```diff
  ⋮
  ## table customer_webhook
  ## table customer_webhook_delivery
  ## table delivery_outbox
- <uuid>	<uuid>	hookwise.process_webhook	{"config_id":"cfg-alpha-0000000000000000000000000000000000000000000000000001","data":{"heartbeat":{"status":0},"monitor":{"name":"web-1"}},"request_id":"<uuid>","source_ip":"127.0.0.1","headers":{"Host":"127.0.0.1:[..]","Connection":"close","Content-Type":"application/json","User-Agent":"hookwise-harness/1","Content-Length":"58"},"log_id":"<uuid>"}	dispatched	1	\N	<ts>	<ts>
+ <uuid>	<uuid>	hookwise.process_webhook	{"config_id":"cfg-alpha-0000000000000000000000000000000000000000000000000001","data":{"heartbeat":{"status":0},"monitor":{"name":"web-1"}},"request_id":"<uuid>","source_ip":"127.0.0.1","headers":{"Content-Type":"application/json","User-Agent":"hookwise-harness/1","Accept":"*/*","Host":"127.0.0.1:43639","Content-Length":"58"},"log_id":"<uuid>"}	dispatched	1	\N	<ts>	<ts>
  <uuid>	<uuid>	hookwise.process_webhook	{"config_id":"cfg-alpha-0000000000000000000000000000000000000000000000000001","data":{"monitor":{"name":"Test Monitor for Alpha uptime"},"status":"0","msg":"Common test message for webhook verification","heartbeat":{"status":"0"},"title":"Manual Test Trigger","message":"This is a simulated webhook payload."},"request_id":"test_1796074289_cdbfa8f3","source_ip":"system","headers":null,"log_id":"<uuid>"}	dispatched	1	\N	<ts>	<ts>
  <uuid>	<uuid>	hookwise.process_webhook	{"config_id":"cfg-bravo-0000000000000000000000000000000000000000000000000002","data":{"monitor":{"name":"Test Monitor for Bravo backups"},"status":"0","msg":"Common test message for webhook verification","heartbeat":{"status":"0"},"title":"Manual Test Trigger","message":"This is a simulated webhook payload."},"request_id":"test_1796074289_e2c1976f","source_ip":"system","headers":null,"log_id":"<uuid>"}	dispatched	1	\N	<ts>	<ts>
  ## table endpoint_tag
  ⋮
  cfg-alpha-0000000000000000000000000000000000000000000000000001	Alpha uptime	fernet(alpha-bearer-token-0001)	ACME	Service Board	New	\N	\N	\N	Priority 3	heartbeat.status	0	1	\N	\N	\N	\N	\N	\N	<ts>	\N	True	False	\N	\N	False	1	\N	False	True	False	OK	\N	\N	\N	\N	False	24	\N	\N	\N	60	True	5	1	300	False	\N	\N	60	\N	False	\N	\N	\N	True	True
  cfg-bravo-0000000000000000000000000000000000000000000000000002	Bravo backups	fernet(bravo-bearer-token-0002)	\N	\N	\N	\N	\N	\N	\N	heartbeat.status	0	1	\N	\N	[{"path": "$.monitor.name", "regex": "^db-(?=prod)", "overrides": {"priority": "Priority 1"}, "stop_processing": true}]	\N	10.0.0.0/8	\N	<ts>	\N	True	False	\N	\N	False	2	\N	False	True	False	OK	\N	\N	\N	\N	False	24	\N	\N	\N	60	True	5	1	300	False	\N	\N	60	\N	False	\N	\N	\N	True	True
  ## table webhook_log
- <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}	queued	\N	\N	<ts>	\N	{"Host": "127.0.0.1:[..]", "Connection": "close", "Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Content-Length": "58"}	\N	\N	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
- <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"rejected_body_sha256": "cb755fc252d5f15a58e660e781a8099fa5e0f3d84fba9d0f0356f6020a2cdf99", "rejected_body_bytes": 28, "preview": "{\"heartbeat\": {\"status\": 0}}", "preview_truncated": false}	failed	Missing Bearer Token	\N	<ts>	\N	{"Host": "127.0.0.1:[..]", "Connection": "close", "Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Content-Length": "28"}	\N	0.0	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	<ts>	\N	request_rejected	\N	\N	\N	\N	\N
+ <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}	queued	\N	\N	<ts>	\N	{"Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Accept": "*/*", "Host": "127.0.0.1:43639", "Content-Length": "58"}	\N	\N	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
+ <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"rejected_body_sha256": "cb755fc252d5f15a58e660e781a8099fa5e0f3d84fba9d0f0356f6020a2cdf99", "rejected_body_bytes": 28, "preview": "{\"heartbeat\": {\"status\": 0}}", "preview_truncated": false}	failed	Missing Bearer Token	\N	<ts>	\N	{"Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Accept": "*/*", "Host": "127.0.0.1:43639", "Content-Length": "28"}	\N	0.0	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	<ts>	\N	request_rejected	\N	\N	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	req-0000	{"heartbeat": {"status": 0}, "monitor": {"name": "web-0"}, "msg": "\u00dcn\u00efc\u00f8d\u00e9 \u2713"}	processed	\N	1000	<ts>	create	{"Content-Type": "application/json"}	\N	\N	203.0.113.7	0	\N	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	req-0001	{"heartbeat": {"status": 1}, "monitor": {"name": "web-1"}, "msg": "\u00dcn\u00efc\u00f8d\u00e9 \u2713"}	failed	\N	\N	<ts>	\N	{"Content-Type": "application/json"}	\N	\N	203.0.113.7	0	\N	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	req-0002	{"heartbeat": {"status": 0}, "monitor": {"name": "web-2"}, "msg": "\u00dcn\u00efc\u00f8d\u00e9 \u2713"}	dlq	\N	\N	<ts>	\N	{"Content-Type": "application/json"}	\N	\N	203.0.113.7	0	\N	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
  ⋮
  hookwise_cw_items_2 string expiring "[{\"id\": 31, \"name\": \"Item A\"}, {\"id\": 32, \"name\": \"Item B\", \"inactiveFlag\": false}]"
  hookwise_cw_statuses_1 string expiring "[{\"id\": 11, \"name\": \"New\"}, {\"id\": 12, \"name\": \"Closed\", \"closedStatus\": true}]"
  ## queued jobs
- {"args": ["cfg-alpha-0000000000000000000000000000000000000000000000000001", {"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}, "[..]"], "kwargs": {"headers": {"Connection": "close", "Content-Length": "58", "Content-Type": "application/json", "Host": "127.0.0.1:[..]", "User-Agent": "hookwise-harness/1"}, "log_id": "[..]", "source_ip": "127.0.0.1"}, "task": "hookwise.process_webhook"}
  {"args": ["cfg-alpha-0000000000000000000000000000000000000000000000000001", {"heartbeat": {"status": 0}, "monitor": {"name": "web-1 #CW-ACME2"}, "msg": "down"}, null], "kwargs": {}, "task": "hookwise.run_llm_rca"}
  {"args": ["cfg-bravo-0000000000000000000000000000000000000000000000000002", {}, null], "kwargs": {}, "task": "hookwise.run_llm_rca"}
  {"args": ["cfg-alpha-0000000000000000000000000000000000000000000000000001", {"heartbeat": {"status": "0"}, "message": "This is a simulated webhook payload.", "monitor": {"name": "Test Monitor for Alpha uptime"}, "msg": "Common test message for webhook verification", "status": "0", "title": "Manual Test Trigger"}, "test_1796074289_cdbfa8f3"], "kwargs": {"log_id": "[..]", "source_ip": "system"}, "task": "hookwise.process_webhook"}
  {"args": ["cfg-bravo-0000000000000000000000000000000000000000000000000002", {"heartbeat": {"status": "0"}, "message": "This is a simulated webhook payload.", "monitor": {"name": "Test Monitor for Bravo backups"}, "msg": "Common test message for webhook verification", "status": "0", "title": "Manual Test Trigger"}, "test_1796074289_e2c1976f"], "kwargs": {"log_id": "[..]", "source_ip": "system"}, "task": "hookwise.process_webhook"}
+ {"args": ["cfg-alpha-0000000000000000000000000000000000000000000000000001", {"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}, "[..]"], "kwargs": {"headers": {"Accept": "*/*", "Content-Length": "58", "Content-Type": "application/json", "Host": "127.0.0.1:43639", "User-Agent": "hookwise-harness/1"}, "log_id": "[..]", "source_ip": "127.0.0.1"}, "task": "hookwise.process_webhook"}
```

### 849-cw-companies-search

Arguments: `GET '/api/cw/companies?search=O%27Brien+%26+Co'`

at effects, line 22, column 237, char 1535: expected "….1\",\"headers\":{\"⟨H⟩ost\":\"127.0.0.1:", got "….1\",\"headers\":{\"⟨C⟩ontent-Type\":\"ap…"

effects:

```diff
  ⋮
  ## table customer_webhook
  ## table customer_webhook_delivery
  ## table delivery_outbox
- <uuid>	<uuid>	hookwise.process_webhook	{"config_id":"cfg-alpha-0000000000000000000000000000000000000000000000000001","data":{"heartbeat":{"status":0},"monitor":{"name":"web-1"}},"request_id":"<uuid>","source_ip":"127.0.0.1","headers":{"Host":"127.0.0.1:[..]","Connection":"close","Content-Type":"application/json","User-Agent":"hookwise-harness/1","Content-Length":"58"},"log_id":"<uuid>"}	dispatched	1	\N	<ts>	<ts>
+ <uuid>	<uuid>	hookwise.process_webhook	{"config_id":"cfg-alpha-0000000000000000000000000000000000000000000000000001","data":{"heartbeat":{"status":0},"monitor":{"name":"web-1"}},"request_id":"<uuid>","source_ip":"127.0.0.1","headers":{"Content-Type":"application/json","User-Agent":"hookwise-harness/1","Accept":"*/*","Host":"127.0.0.1:43639","Content-Length":"58"},"log_id":"<uuid>"}	dispatched	1	\N	<ts>	<ts>
  <uuid>	<uuid>	hookwise.process_webhook	{"config_id":"cfg-alpha-0000000000000000000000000000000000000000000000000001","data":{"monitor":{"name":"Test Monitor for Alpha uptime"},"status":"0","msg":"Common test message for webhook verification","heartbeat":{"status":"0"},"title":"Manual Test Trigger","message":"This is a simulated webhook payload."},"request_id":"test_1796074289_cdbfa8f3","source_ip":"system","headers":null,"log_id":"<uuid>"}	dispatched	1	\N	<ts>	<ts>
  <uuid>	<uuid>	hookwise.process_webhook	{"config_id":"cfg-bravo-0000000000000000000000000000000000000000000000000002","data":{"monitor":{"name":"Test Monitor for Bravo backups"},"status":"0","msg":"Common test message for webhook verification","heartbeat":{"status":"0"},"title":"Manual Test Trigger","message":"This is a simulated webhook payload."},"request_id":"test_1796074289_e2c1976f","source_ip":"system","headers":null,"log_id":"<uuid>"}	dispatched	1	\N	<ts>	<ts>
  ## table endpoint_tag
  ⋮
  cfg-alpha-0000000000000000000000000000000000000000000000000001	Alpha uptime	fernet(alpha-bearer-token-0001)	ACME	Service Board	New	\N	\N	\N	Priority 3	heartbeat.status	0	1	\N	\N	\N	\N	\N	\N	<ts>	\N	True	False	\N	\N	False	1	\N	False	True	False	OK	\N	\N	\N	\N	False	24	\N	\N	\N	60	True	5	1	300	False	\N	\N	60	\N	False	\N	\N	\N	True	True
  cfg-bravo-0000000000000000000000000000000000000000000000000002	Bravo backups	fernet(bravo-bearer-token-0002)	\N	\N	\N	\N	\N	\N	\N	heartbeat.status	0	1	\N	\N	[{"path": "$.monitor.name", "regex": "^db-(?=prod)", "overrides": {"priority": "Priority 1"}, "stop_processing": true}]	\N	10.0.0.0/8	\N	<ts>	\N	True	False	\N	\N	False	2	\N	False	True	False	OK	\N	\N	\N	\N	False	24	\N	\N	\N	60	True	5	1	300	False	\N	\N	60	\N	False	\N	\N	\N	True	True
  ## table webhook_log
- <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}	queued	\N	\N	<ts>	\N	{"Host": "127.0.0.1:[..]", "Connection": "close", "Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Content-Length": "58"}	\N	\N	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
- <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"rejected_body_sha256": "cb755fc252d5f15a58e660e781a8099fa5e0f3d84fba9d0f0356f6020a2cdf99", "rejected_body_bytes": 28, "preview": "{\"heartbeat\": {\"status\": 0}}", "preview_truncated": false}	failed	Missing Bearer Token	\N	<ts>	\N	{"Host": "127.0.0.1:[..]", "Connection": "close", "Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Content-Length": "28"}	\N	0.0	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	<ts>	\N	request_rejected	\N	\N	\N	\N	\N
+ <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}	queued	\N	\N	<ts>	\N	{"Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Accept": "*/*", "Host": "127.0.0.1:43639", "Content-Length": "58"}	\N	\N	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
+ <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"rejected_body_sha256": "cb755fc252d5f15a58e660e781a8099fa5e0f3d84fba9d0f0356f6020a2cdf99", "rejected_body_bytes": 28, "preview": "{\"heartbeat\": {\"status\": 0}}", "preview_truncated": false}	failed	Missing Bearer Token	\N	<ts>	\N	{"Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Accept": "*/*", "Host": "127.0.0.1:43639", "Content-Length": "28"}	\N	0.0	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	<ts>	\N	request_rejected	\N	\N	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	req-0000	{"heartbeat": {"status": 0}, "monitor": {"name": "web-0"}, "msg": "\u00dcn\u00efc\u00f8d\u00e9 \u2713"}	processed	\N	1000	<ts>	create	{"Content-Type": "application/json"}	\N	\N	203.0.113.7	0	\N	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	req-0001	{"heartbeat": {"status": 1}, "monitor": {"name": "web-1"}, "msg": "\u00dcn\u00efc\u00f8d\u00e9 \u2713"}	failed	\N	\N	<ts>	\N	{"Content-Type": "application/json"}	\N	\N	203.0.113.7	0	\N	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	req-0002	{"heartbeat": {"status": 0}, "monitor": {"name": "web-2"}, "msg": "\u00dcn\u00efc\u00f8d\u00e9 \u2713"}	dlq	\N	\N	<ts>	\N	{"Content-Type": "application/json"}	\N	\N	203.0.113.7	0	\N	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
  ⋮
  hookwise_cw_items_2 string expiring "[{\"id\": 31, \"name\": \"Item A\"}, {\"id\": 32, \"name\": \"Item B\", \"inactiveFlag\": false}]"
  hookwise_cw_statuses_1 string expiring "[{\"id\": 11, \"name\": \"New\"}, {\"id\": 12, \"name\": \"Closed\", \"closedStatus\": true}]"
  ## queued jobs
- {"args": ["cfg-alpha-0000000000000000000000000000000000000000000000000001", {"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}, "[..]"], "kwargs": {"headers": {"Connection": "close", "Content-Length": "58", "Content-Type": "application/json", "Host": "127.0.0.1:[..]", "User-Agent": "hookwise-harness/1"}, "log_id": "[..]", "source_ip": "127.0.0.1"}, "task": "hookwise.process_webhook"}
  {"args": ["cfg-alpha-0000000000000000000000000000000000000000000000000001", {"heartbeat": {"status": 0}, "monitor": {"name": "web-1 #CW-ACME2"}, "msg": "down"}, null], "kwargs": {}, "task": "hookwise.run_llm_rca"}
  {"args": ["cfg-bravo-0000000000000000000000000000000000000000000000000002", {}, null], "kwargs": {}, "task": "hookwise.run_llm_rca"}
  {"args": ["cfg-alpha-0000000000000000000000000000000000000000000000000001", {"heartbeat": {"status": "0"}, "message": "This is a simulated webhook payload.", "monitor": {"name": "Test Monitor for Alpha uptime"}, "msg": "Common test message for webhook verification", "status": "0", "title": "Manual Test Trigger"}, "test_1796074289_cdbfa8f3"], "kwargs": {"log_id": "[..]", "source_ip": "system"}, "task": "hookwise.process_webhook"}
  {"args": ["cfg-bravo-0000000000000000000000000000000000000000000000000002", {"heartbeat": {"status": "0"}, "message": "This is a simulated webhook payload.", "monitor": {"name": "Test Monitor for Bravo backups"}, "msg": "Common test message for webhook verification", "status": "0", "title": "Manual Test Trigger"}, "test_1796074289_e2c1976f"], "kwargs": {"log_id": "[..]", "source_ip": "system"}, "task": "hookwise.process_webhook"}
+ {"args": ["cfg-alpha-0000000000000000000000000000000000000000000000000001", {"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}, "[..]"], "kwargs": {"headers": {"Accept": "*/*", "Content-Length": "58", "Content-Type": "application/json", "Host": "127.0.0.1:43639", "User-Agent": "hookwise-harness/1"}, "log_id": "[..]", "source_ip": "127.0.0.1"}, "task": "hookwise.process_webhook"}
```

### 850-cw-boards-anon

Arguments: `GET /api/cw/boards`

at effects, line 20, column 237, char 1353: expected "….1\",\"headers\":{\"⟨H⟩ost\":\"127.0.0.1:", got "….1\",\"headers\":{\"⟨C⟩ontent-Type\":\"ap…"

effects:

```diff
  ⋮
  ## table customer_webhook
  ## table customer_webhook_delivery
  ## table delivery_outbox
- <uuid>	<uuid>	hookwise.process_webhook	{"config_id":"cfg-alpha-0000000000000000000000000000000000000000000000000001","data":{"heartbeat":{"status":0},"monitor":{"name":"web-1"}},"request_id":"<uuid>","source_ip":"127.0.0.1","headers":{"Host":"127.0.0.1:[..]","Connection":"close","Content-Type":"application/json","User-Agent":"hookwise-harness/1","Content-Length":"58"},"log_id":"<uuid>"}	dispatched	1	\N	<ts>	<ts>
+ <uuid>	<uuid>	hookwise.process_webhook	{"config_id":"cfg-alpha-0000000000000000000000000000000000000000000000000001","data":{"heartbeat":{"status":0},"monitor":{"name":"web-1"}},"request_id":"<uuid>","source_ip":"127.0.0.1","headers":{"Content-Type":"application/json","User-Agent":"hookwise-harness/1","Accept":"*/*","Host":"127.0.0.1:43639","Content-Length":"58"},"log_id":"<uuid>"}	dispatched	1	\N	<ts>	<ts>
  <uuid>	<uuid>	hookwise.process_webhook	{"config_id":"cfg-alpha-0000000000000000000000000000000000000000000000000001","data":{"monitor":{"name":"Test Monitor for Alpha uptime"},"status":"0","msg":"Common test message for webhook verification","heartbeat":{"status":"0"},"title":"Manual Test Trigger","message":"This is a simulated webhook payload."},"request_id":"test_1796074289_cdbfa8f3","source_ip":"system","headers":null,"log_id":"<uuid>"}	dispatched	1	\N	<ts>	<ts>
  <uuid>	<uuid>	hookwise.process_webhook	{"config_id":"cfg-bravo-0000000000000000000000000000000000000000000000000002","data":{"monitor":{"name":"Test Monitor for Bravo backups"},"status":"0","msg":"Common test message for webhook verification","heartbeat":{"status":"0"},"title":"Manual Test Trigger","message":"This is a simulated webhook payload."},"request_id":"test_1796074289_e2c1976f","source_ip":"system","headers":null,"log_id":"<uuid>"}	dispatched	1	\N	<ts>	<ts>
  ## table endpoint_tag
  ⋮
  cfg-alpha-0000000000000000000000000000000000000000000000000001	Alpha uptime	fernet(alpha-bearer-token-0001)	ACME	Service Board	New	\N	\N	\N	Priority 3	heartbeat.status	0	1	\N	\N	\N	\N	\N	\N	<ts>	\N	True	False	\N	\N	False	1	\N	False	True	False	OK	\N	\N	\N	\N	False	24	\N	\N	\N	60	True	5	1	300	False	\N	\N	60	\N	False	\N	\N	\N	True	True
  cfg-bravo-0000000000000000000000000000000000000000000000000002	Bravo backups	fernet(bravo-bearer-token-0002)	\N	\N	\N	\N	\N	\N	\N	heartbeat.status	0	1	\N	\N	[{"path": "$.monitor.name", "regex": "^db-(?=prod)", "overrides": {"priority": "Priority 1"}, "stop_processing": true}]	\N	10.0.0.0/8	\N	<ts>	\N	True	False	\N	\N	False	2	\N	False	True	False	OK	\N	\N	\N	\N	False	24	\N	\N	\N	60	True	5	1	300	False	\N	\N	60	\N	False	\N	\N	\N	True	True
  ## table webhook_log
- <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}	queued	\N	\N	<ts>	\N	{"Host": "127.0.0.1:[..]", "Connection": "close", "Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Content-Length": "58"}	\N	\N	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
- <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"rejected_body_sha256": "cb755fc252d5f15a58e660e781a8099fa5e0f3d84fba9d0f0356f6020a2cdf99", "rejected_body_bytes": 28, "preview": "{\"heartbeat\": {\"status\": 0}}", "preview_truncated": false}	failed	Missing Bearer Token	\N	<ts>	\N	{"Host": "127.0.0.1:[..]", "Connection": "close", "Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Content-Length": "28"}	\N	0.0	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	<ts>	\N	request_rejected	\N	\N	\N	\N	\N
+ <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}	queued	\N	\N	<ts>	\N	{"Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Accept": "*/*", "Host": "127.0.0.1:43639", "Content-Length": "58"}	\N	\N	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
+ <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"rejected_body_sha256": "cb755fc252d5f15a58e660e781a8099fa5e0f3d84fba9d0f0356f6020a2cdf99", "rejected_body_bytes": 28, "preview": "{\"heartbeat\": {\"status\": 0}}", "preview_truncated": false}	failed	Missing Bearer Token	\N	<ts>	\N	{"Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Accept": "*/*", "Host": "127.0.0.1:43639", "Content-Length": "28"}	\N	0.0	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	<ts>	\N	request_rejected	\N	\N	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	req-0000	{"heartbeat": {"status": 0}, "monitor": {"name": "web-0"}, "msg": "\u00dcn\u00efc\u00f8d\u00e9 \u2713"}	processed	\N	1000	<ts>	create	{"Content-Type": "application/json"}	\N	\N	203.0.113.7	0	\N	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	req-0001	{"heartbeat": {"status": 1}, "monitor": {"name": "web-1"}, "msg": "\u00dcn\u00efc\u00f8d\u00e9 \u2713"}	failed	\N	\N	<ts>	\N	{"Content-Type": "application/json"}	\N	\N	203.0.113.7	0	\N	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	req-0002	{"heartbeat": {"status": 0}, "monitor": {"name": "web-2"}, "msg": "\u00dcn\u00efc\u00f8d\u00e9 \u2713"}	dlq	\N	\N	<ts>	\N	{"Content-Type": "application/json"}	\N	\N	203.0.113.7	0	\N	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
  ⋮
  hookwise_cw_items_2 string expiring "[{\"id\": 31, \"name\": \"Item A\"}, {\"id\": 32, \"name\": \"Item B\", \"inactiveFlag\": false}]"
  hookwise_cw_statuses_1 string expiring "[{\"id\": 11, \"name\": \"New\"}, {\"id\": 12, \"name\": \"Closed\", \"closedStatus\": true}]"
  ## queued jobs
- {"args": ["cfg-alpha-0000000000000000000000000000000000000000000000000001", {"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}, "[..]"], "kwargs": {"headers": {"Connection": "close", "Content-Length": "58", "Content-Type": "application/json", "Host": "127.0.0.1:[..]", "User-Agent": "hookwise-harness/1"}, "log_id": "[..]", "source_ip": "127.0.0.1"}, "task": "hookwise.process_webhook"}
  {"args": ["cfg-alpha-0000000000000000000000000000000000000000000000000001", {"heartbeat": {"status": 0}, "monitor": {"name": "web-1 #CW-ACME2"}, "msg": "down"}, null], "kwargs": {}, "task": "hookwise.run_llm_rca"}
  {"args": ["cfg-bravo-0000000000000000000000000000000000000000000000000002", {}, null], "kwargs": {}, "task": "hookwise.run_llm_rca"}
  {"args": ["cfg-alpha-0000000000000000000000000000000000000000000000000001", {"heartbeat": {"status": "0"}, "message": "This is a simulated webhook payload.", "monitor": {"name": "Test Monitor for Alpha uptime"}, "msg": "Common test message for webhook verification", "status": "0", "title": "Manual Test Trigger"}, "test_1796074289_cdbfa8f3"], "kwargs": {"log_id": "[..]", "source_ip": "system"}, "task": "hookwise.process_webhook"}
  {"args": ["cfg-bravo-0000000000000000000000000000000000000000000000000002", {"heartbeat": {"status": "0"}, "message": "This is a simulated webhook payload.", "monitor": {"name": "Test Monitor for Bravo backups"}, "msg": "Common test message for webhook verification", "status": "0", "title": "Manual Test Trigger"}, "test_1796074289_e2c1976f"], "kwargs": {"log_id": "[..]", "source_ip": "system"}, "task": "hookwise.process_webhook"}
+ {"args": ["cfg-alpha-0000000000000000000000000000000000000000000000000001", {"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}, "[..]"], "kwargs": {"headers": {"Accept": "*/*", "Content-Length": "58", "Content-Type": "application/json", "Host": "127.0.0.1:43639", "User-Agent": "hookwise-harness/1"}, "log_id": "[..]", "source_ip": "127.0.0.1"}, "task": "hookwise.process_webhook"}
```

### 851-cw-companies-cached

Arguments: `GET /api/cw/companies`

at effects, line 20, column 237, char 1353: expected "….1\",\"headers\":{\"⟨H⟩ost\":\"127.0.0.1:", got "….1\",\"headers\":{\"⟨C⟩ontent-Type\":\"ap…"

effects:

```diff
  ⋮
  ## table customer_webhook
  ## table customer_webhook_delivery
  ## table delivery_outbox
- <uuid>	<uuid>	hookwise.process_webhook	{"config_id":"cfg-alpha-0000000000000000000000000000000000000000000000000001","data":{"heartbeat":{"status":0},"monitor":{"name":"web-1"}},"request_id":"<uuid>","source_ip":"127.0.0.1","headers":{"Host":"127.0.0.1:[..]","Connection":"close","Content-Type":"application/json","User-Agent":"hookwise-harness/1","Content-Length":"58"},"log_id":"<uuid>"}	dispatched	1	\N	<ts>	<ts>
+ <uuid>	<uuid>	hookwise.process_webhook	{"config_id":"cfg-alpha-0000000000000000000000000000000000000000000000000001","data":{"heartbeat":{"status":0},"monitor":{"name":"web-1"}},"request_id":"<uuid>","source_ip":"127.0.0.1","headers":{"Content-Type":"application/json","User-Agent":"hookwise-harness/1","Accept":"*/*","Host":"127.0.0.1:43639","Content-Length":"58"},"log_id":"<uuid>"}	dispatched	1	\N	<ts>	<ts>
  <uuid>	<uuid>	hookwise.process_webhook	{"config_id":"cfg-alpha-0000000000000000000000000000000000000000000000000001","data":{"monitor":{"name":"Test Monitor for Alpha uptime"},"status":"0","msg":"Common test message for webhook verification","heartbeat":{"status":"0"},"title":"Manual Test Trigger","message":"This is a simulated webhook payload."},"request_id":"test_1796074289_cdbfa8f3","source_ip":"system","headers":null,"log_id":"<uuid>"}	dispatched	1	\N	<ts>	<ts>
  <uuid>	<uuid>	hookwise.process_webhook	{"config_id":"cfg-bravo-0000000000000000000000000000000000000000000000000002","data":{"monitor":{"name":"Test Monitor for Bravo backups"},"status":"0","msg":"Common test message for webhook verification","heartbeat":{"status":"0"},"title":"Manual Test Trigger","message":"This is a simulated webhook payload."},"request_id":"test_1796074289_e2c1976f","source_ip":"system","headers":null,"log_id":"<uuid>"}	dispatched	1	\N	<ts>	<ts>
  ## table endpoint_tag
  ⋮
  cfg-alpha-0000000000000000000000000000000000000000000000000001	Alpha uptime	fernet(alpha-bearer-token-0001)	ACME	Service Board	New	\N	\N	\N	Priority 3	heartbeat.status	0	1	\N	\N	\N	\N	\N	\N	<ts>	\N	True	False	\N	\N	False	1	\N	False	True	False	OK	\N	\N	\N	\N	False	24	\N	\N	\N	60	True	5	1	300	False	\N	\N	60	\N	False	\N	\N	\N	True	True
  cfg-bravo-0000000000000000000000000000000000000000000000000002	Bravo backups	fernet(bravo-bearer-token-0002)	\N	\N	\N	\N	\N	\N	\N	heartbeat.status	0	1	\N	\N	[{"path": "$.monitor.name", "regex": "^db-(?=prod)", "overrides": {"priority": "Priority 1"}, "stop_processing": true}]	\N	10.0.0.0/8	\N	<ts>	\N	True	False	\N	\N	False	2	\N	False	True	False	OK	\N	\N	\N	\N	False	24	\N	\N	\N	60	True	5	1	300	False	\N	\N	60	\N	False	\N	\N	\N	True	True
  ## table webhook_log
- <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}	queued	\N	\N	<ts>	\N	{"Host": "127.0.0.1:[..]", "Connection": "close", "Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Content-Length": "58"}	\N	\N	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
- <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"rejected_body_sha256": "cb755fc252d5f15a58e660e781a8099fa5e0f3d84fba9d0f0356f6020a2cdf99", "rejected_body_bytes": 28, "preview": "{\"heartbeat\": {\"status\": 0}}", "preview_truncated": false}	failed	Missing Bearer Token	\N	<ts>	\N	{"Host": "127.0.0.1:[..]", "Connection": "close", "Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Content-Length": "28"}	\N	0.0	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	<ts>	\N	request_rejected	\N	\N	\N	\N	\N
+ <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}	queued	\N	\N	<ts>	\N	{"Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Accept": "*/*", "Host": "127.0.0.1:43639", "Content-Length": "58"}	\N	\N	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
+ <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"rejected_body_sha256": "cb755fc252d5f15a58e660e781a8099fa5e0f3d84fba9d0f0356f6020a2cdf99", "rejected_body_bytes": 28, "preview": "{\"heartbeat\": {\"status\": 0}}", "preview_truncated": false}	failed	Missing Bearer Token	\N	<ts>	\N	{"Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Accept": "*/*", "Host": "127.0.0.1:43639", "Content-Length": "28"}	\N	0.0	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	<ts>	\N	request_rejected	\N	\N	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	req-0000	{"heartbeat": {"status": 0}, "monitor": {"name": "web-0"}, "msg": "\u00dcn\u00efc\u00f8d\u00e9 \u2713"}	processed	\N	1000	<ts>	create	{"Content-Type": "application/json"}	\N	\N	203.0.113.7	0	\N	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	req-0001	{"heartbeat": {"status": 1}, "monitor": {"name": "web-1"}, "msg": "\u00dcn\u00efc\u00f8d\u00e9 \u2713"}	failed	\N	\N	<ts>	\N	{"Content-Type": "application/json"}	\N	\N	203.0.113.7	0	\N	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	req-0002	{"heartbeat": {"status": 0}, "monitor": {"name": "web-2"}, "msg": "\u00dcn\u00efc\u00f8d\u00e9 \u2713"}	dlq	\N	\N	<ts>	\N	{"Content-Type": "application/json"}	\N	\N	203.0.113.7	0	\N	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
  ⋮
  hookwise_cw_items_2 string expiring "[{\"id\": 31, \"name\": \"Item A\"}, {\"id\": 32, \"name\": \"Item B\", \"inactiveFlag\": false}]"
  hookwise_cw_statuses_1 string expiring "[{\"id\": 11, \"name\": \"New\"}, {\"id\": 12, \"name\": \"Closed\", \"closedStatus\": true}]"
  ## queued jobs
- {"args": ["cfg-alpha-0000000000000000000000000000000000000000000000000001", {"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}, "[..]"], "kwargs": {"headers": {"Connection": "close", "Content-Length": "58", "Content-Type": "application/json", "Host": "127.0.0.1:[..]", "User-Agent": "hookwise-harness/1"}, "log_id": "[..]", "source_ip": "127.0.0.1"}, "task": "hookwise.process_webhook"}
  {"args": ["cfg-alpha-0000000000000000000000000000000000000000000000000001", {"heartbeat": {"status": 0}, "monitor": {"name": "web-1 #CW-ACME2"}, "msg": "down"}, null], "kwargs": {}, "task": "hookwise.run_llm_rca"}
  {"args": ["cfg-bravo-0000000000000000000000000000000000000000000000000002", {}, null], "kwargs": {}, "task": "hookwise.run_llm_rca"}
  {"args": ["cfg-alpha-0000000000000000000000000000000000000000000000000001", {"heartbeat": {"status": "0"}, "message": "This is a simulated webhook payload.", "monitor": {"name": "Test Monitor for Alpha uptime"}, "msg": "Common test message for webhook verification", "status": "0", "title": "Manual Test Trigger"}, "test_1796074289_cdbfa8f3"], "kwargs": {"log_id": "[..]", "source_ip": "system"}, "task": "hookwise.process_webhook"}
  {"args": ["cfg-bravo-0000000000000000000000000000000000000000000000000002", {"heartbeat": {"status": "0"}, "message": "This is a simulated webhook payload.", "monitor": {"name": "Test Monitor for Bravo backups"}, "msg": "Common test message for webhook verification", "status": "0", "title": "Manual Test Trigger"}, "test_1796074289_e2c1976f"], "kwargs": {"log_id": "[..]", "source_ip": "system"}, "task": "hookwise.process_webhook"}
+ {"args": ["cfg-alpha-0000000000000000000000000000000000000000000000000001", {"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}, "[..]"], "kwargs": {"headers": {"Accept": "*/*", "Content-Length": "58", "Content-Type": "application/json", "Host": "127.0.0.1:43639", "User-Agent": "hookwise-harness/1"}, "log_id": "[..]", "source_ip": "127.0.0.1"}, "task": "hookwise.process_webhook"}
```

### 990-logout-viewer

Arguments: `POST /logout`

at effects, line 21, column 237, char 1405: expected "….1\",\"headers\":{\"⟨H⟩ost\":\"127.0.0.1:", got "….1\",\"headers\":{\"⟨C⟩ontent-Type\":\"ap…"

effects:

```diff
  ⋮
  ## table customer_webhook
  ## table customer_webhook_delivery
  ## table delivery_outbox
- <uuid>	<uuid>	hookwise.process_webhook	{"config_id":"cfg-alpha-0000000000000000000000000000000000000000000000000001","data":{"heartbeat":{"status":0},"monitor":{"name":"web-1"}},"request_id":"<uuid>","source_ip":"127.0.0.1","headers":{"Host":"127.0.0.1:[..]","Connection":"close","Content-Type":"application/json","User-Agent":"hookwise-harness/1","Content-Length":"58"},"log_id":"<uuid>"}	dispatched	1	\N	<ts>	<ts>
+ <uuid>	<uuid>	hookwise.process_webhook	{"config_id":"cfg-alpha-0000000000000000000000000000000000000000000000000001","data":{"heartbeat":{"status":0},"monitor":{"name":"web-1"}},"request_id":"<uuid>","source_ip":"127.0.0.1","headers":{"Content-Type":"application/json","User-Agent":"hookwise-harness/1","Accept":"*/*","Host":"127.0.0.1:43639","Content-Length":"58"},"log_id":"<uuid>"}	dispatched	1	\N	<ts>	<ts>
  <uuid>	<uuid>	hookwise.process_webhook	{"config_id":"cfg-alpha-0000000000000000000000000000000000000000000000000001","data":{"monitor":{"name":"Test Monitor for Alpha uptime"},"status":"0","msg":"Common test message for webhook verification","heartbeat":{"status":"0"},"title":"Manual Test Trigger","message":"This is a simulated webhook payload."},"request_id":"test_1796074289_cdbfa8f3","source_ip":"system","headers":null,"log_id":"<uuid>"}	dispatched	1	\N	<ts>	<ts>
  <uuid>	<uuid>	hookwise.process_webhook	{"config_id":"cfg-bravo-0000000000000000000000000000000000000000000000000002","data":{"monitor":{"name":"Test Monitor for Bravo backups"},"status":"0","msg":"Common test message for webhook verification","heartbeat":{"status":"0"},"title":"Manual Test Trigger","message":"This is a simulated webhook payload."},"request_id":"test_1796074289_e2c1976f","source_ip":"system","headers":null,"log_id":"<uuid>"}	dispatched	1	\N	<ts>	<ts>
  ## table endpoint_tag
  ⋮
  cfg-alpha-0000000000000000000000000000000000000000000000000001	Alpha uptime	fernet(alpha-bearer-token-0001)	ACME	Service Board	New	\N	\N	\N	Priority 3	heartbeat.status	0	1	\N	\N	\N	\N	\N	\N	<ts>	\N	True	False	\N	\N	False	1	\N	False	True	False	OK	\N	\N	\N	\N	False	24	\N	\N	\N	60	True	5	1	300	False	\N	\N	60	\N	False	\N	\N	\N	True	True
  cfg-bravo-0000000000000000000000000000000000000000000000000002	Bravo backups	fernet(bravo-bearer-token-0002)	\N	\N	\N	\N	\N	\N	\N	heartbeat.status	0	1	\N	\N	[{"path": "$.monitor.name", "regex": "^db-(?=prod)", "overrides": {"priority": "Priority 1"}, "stop_processing": true}]	\N	10.0.0.0/8	\N	<ts>	\N	True	False	\N	\N	False	2	\N	False	True	False	OK	\N	\N	\N	\N	False	24	\N	\N	\N	60	True	5	1	300	False	\N	\N	60	\N	False	\N	\N	\N	True	True
  ## table webhook_log
- <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}	queued	\N	\N	<ts>	\N	{"Host": "127.0.0.1:[..]", "Connection": "close", "Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Content-Length": "58"}	\N	\N	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
- <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"rejected_body_sha256": "cb755fc252d5f15a58e660e781a8099fa5e0f3d84fba9d0f0356f6020a2cdf99", "rejected_body_bytes": 28, "preview": "{\"heartbeat\": {\"status\": 0}}", "preview_truncated": false}	failed	Missing Bearer Token	\N	<ts>	\N	{"Host": "127.0.0.1:[..]", "Connection": "close", "Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Content-Length": "28"}	\N	0.0	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	<ts>	\N	request_rejected	\N	\N	\N	\N	\N
+ <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}	queued	\N	\N	<ts>	\N	{"Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Accept": "*/*", "Host": "127.0.0.1:43639", "Content-Length": "58"}	\N	\N	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
+ <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"rejected_body_sha256": "cb755fc252d5f15a58e660e781a8099fa5e0f3d84fba9d0f0356f6020a2cdf99", "rejected_body_bytes": 28, "preview": "{\"heartbeat\": {\"status\": 0}}", "preview_truncated": false}	failed	Missing Bearer Token	\N	<ts>	\N	{"Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Accept": "*/*", "Host": "127.0.0.1:43639", "Content-Length": "28"}	\N	0.0	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	<ts>	\N	request_rejected	\N	\N	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	req-0000	{"heartbeat": {"status": 0}, "monitor": {"name": "web-0"}, "msg": "\u00dcn\u00efc\u00f8d\u00e9 \u2713"}	processed	\N	1000	<ts>	create	{"Content-Type": "application/json"}	\N	\N	203.0.113.7	0	\N	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	req-0001	{"heartbeat": {"status": 1}, "monitor": {"name": "web-1"}, "msg": "\u00dcn\u00efc\u00f8d\u00e9 \u2713"}	failed	\N	\N	<ts>	\N	{"Content-Type": "application/json"}	\N	\N	203.0.113.7	0	\N	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	req-0002	{"heartbeat": {"status": 0}, "monitor": {"name": "web-2"}, "msg": "\u00dcn\u00efc\u00f8d\u00e9 \u2713"}	dlq	\N	\N	<ts>	\N	{"Content-Type": "application/json"}	\N	\N	203.0.113.7	0	\N	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
  ⋮
  hookwise_cw_items_2 string expiring "[{\"id\": 31, \"name\": \"Item A\"}, {\"id\": 32, \"name\": \"Item B\", \"inactiveFlag\": false}]"
  hookwise_cw_statuses_1 string expiring "[{\"id\": 11, \"name\": \"New\"}, {\"id\": 12, \"name\": \"Closed\", \"closedStatus\": true}]"
  ## queued jobs
- {"args": ["cfg-alpha-0000000000000000000000000000000000000000000000000001", {"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}, "[..]"], "kwargs": {"headers": {"Connection": "close", "Content-Length": "58", "Content-Type": "application/json", "Host": "127.0.0.1:[..]", "User-Agent": "hookwise-harness/1"}, "log_id": "[..]", "source_ip": "127.0.0.1"}, "task": "hookwise.process_webhook"}
  {"args": ["cfg-alpha-0000000000000000000000000000000000000000000000000001", {"heartbeat": {"status": 0}, "monitor": {"name": "web-1 #CW-ACME2"}, "msg": "down"}, null], "kwargs": {}, "task": "hookwise.run_llm_rca"}
  {"args": ["cfg-bravo-0000000000000000000000000000000000000000000000000002", {}, null], "kwargs": {}, "task": "hookwise.run_llm_rca"}
  {"args": ["cfg-alpha-0000000000000000000000000000000000000000000000000001", {"heartbeat": {"status": "0"}, "message": "This is a simulated webhook payload.", "monitor": {"name": "Test Monitor for Alpha uptime"}, "msg": "Common test message for webhook verification", "status": "0", "title": "Manual Test Trigger"}, "test_1796074289_cdbfa8f3"], "kwargs": {"log_id": "[..]", "source_ip": "system"}, "task": "hookwise.process_webhook"}
  {"args": ["cfg-bravo-0000000000000000000000000000000000000000000000000002", {"heartbeat": {"status": "0"}, "message": "This is a simulated webhook payload.", "monitor": {"name": "Test Monitor for Bravo backups"}, "msg": "Common test message for webhook verification", "status": "0", "title": "Manual Test Trigger"}, "test_1796074289_e2c1976f"], "kwargs": {"log_id": "[..]", "source_ip": "system"}, "task": "hookwise.process_webhook"}
+ {"args": ["cfg-alpha-0000000000000000000000000000000000000000000000000001", {"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}, "[..]"], "kwargs": {"headers": {"Accept": "*/*", "Content-Length": "58", "Content-Type": "application/json", "Host": "127.0.0.1:43639", "User-Agent": "hookwise-harness/1"}, "log_id": "[..]", "source_ip": "127.0.0.1"}, "task": "hookwise.process_webhook"}
```

### 991-after-logout-viewer

Arguments: `GET /api/stats`

at effects, line 21, column 237, char 1405: expected "….1\",\"headers\":{\"⟨H⟩ost\":\"127.0.0.1:", got "….1\",\"headers\":{\"⟨C⟩ontent-Type\":\"ap…"

effects:

```diff
  ⋮
  ## table customer_webhook
  ## table customer_webhook_delivery
  ## table delivery_outbox
- <uuid>	<uuid>	hookwise.process_webhook	{"config_id":"cfg-alpha-0000000000000000000000000000000000000000000000000001","data":{"heartbeat":{"status":0},"monitor":{"name":"web-1"}},"request_id":"<uuid>","source_ip":"127.0.0.1","headers":{"Host":"127.0.0.1:[..]","Connection":"close","Content-Type":"application/json","User-Agent":"hookwise-harness/1","Content-Length":"58"},"log_id":"<uuid>"}	dispatched	1	\N	<ts>	<ts>
+ <uuid>	<uuid>	hookwise.process_webhook	{"config_id":"cfg-alpha-0000000000000000000000000000000000000000000000000001","data":{"heartbeat":{"status":0},"monitor":{"name":"web-1"}},"request_id":"<uuid>","source_ip":"127.0.0.1","headers":{"Content-Type":"application/json","User-Agent":"hookwise-harness/1","Accept":"*/*","Host":"127.0.0.1:43639","Content-Length":"58"},"log_id":"<uuid>"}	dispatched	1	\N	<ts>	<ts>
  <uuid>	<uuid>	hookwise.process_webhook	{"config_id":"cfg-alpha-0000000000000000000000000000000000000000000000000001","data":{"monitor":{"name":"Test Monitor for Alpha uptime"},"status":"0","msg":"Common test message for webhook verification","heartbeat":{"status":"0"},"title":"Manual Test Trigger","message":"This is a simulated webhook payload."},"request_id":"test_1796074289_cdbfa8f3","source_ip":"system","headers":null,"log_id":"<uuid>"}	dispatched	1	\N	<ts>	<ts>
  <uuid>	<uuid>	hookwise.process_webhook	{"config_id":"cfg-bravo-0000000000000000000000000000000000000000000000000002","data":{"monitor":{"name":"Test Monitor for Bravo backups"},"status":"0","msg":"Common test message for webhook verification","heartbeat":{"status":"0"},"title":"Manual Test Trigger","message":"This is a simulated webhook payload."},"request_id":"test_1796074289_e2c1976f","source_ip":"system","headers":null,"log_id":"<uuid>"}	dispatched	1	\N	<ts>	<ts>
  ## table endpoint_tag
  ⋮
  cfg-alpha-0000000000000000000000000000000000000000000000000001	Alpha uptime	fernet(alpha-bearer-token-0001)	ACME	Service Board	New	\N	\N	\N	Priority 3	heartbeat.status	0	1	\N	\N	\N	\N	\N	\N	<ts>	\N	True	False	\N	\N	False	1	\N	False	True	False	OK	\N	\N	\N	\N	False	24	\N	\N	\N	60	True	5	1	300	False	\N	\N	60	\N	False	\N	\N	\N	True	True
  cfg-bravo-0000000000000000000000000000000000000000000000000002	Bravo backups	fernet(bravo-bearer-token-0002)	\N	\N	\N	\N	\N	\N	\N	heartbeat.status	0	1	\N	\N	[{"path": "$.monitor.name", "regex": "^db-(?=prod)", "overrides": {"priority": "Priority 1"}, "stop_processing": true}]	\N	10.0.0.0/8	\N	<ts>	\N	True	False	\N	\N	False	2	\N	False	True	False	OK	\N	\N	\N	\N	False	24	\N	\N	\N	60	True	5	1	300	False	\N	\N	60	\N	False	\N	\N	\N	True	True
  ## table webhook_log
- <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}	queued	\N	\N	<ts>	\N	{"Host": "127.0.0.1:[..]", "Connection": "close", "Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Content-Length": "58"}	\N	\N	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
- <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"rejected_body_sha256": "cb755fc252d5f15a58e660e781a8099fa5e0f3d84fba9d0f0356f6020a2cdf99", "rejected_body_bytes": 28, "preview": "{\"heartbeat\": {\"status\": 0}}", "preview_truncated": false}	failed	Missing Bearer Token	\N	<ts>	\N	{"Host": "127.0.0.1:[..]", "Connection": "close", "Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Content-Length": "28"}	\N	0.0	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	<ts>	\N	request_rejected	\N	\N	\N	\N	\N
+ <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}	queued	\N	\N	<ts>	\N	{"Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Accept": "*/*", "Host": "127.0.0.1:43639", "Content-Length": "58"}	\N	\N	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
+ <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"rejected_body_sha256": "cb755fc252d5f15a58e660e781a8099fa5e0f3d84fba9d0f0356f6020a2cdf99", "rejected_body_bytes": 28, "preview": "{\"heartbeat\": {\"status\": 0}}", "preview_truncated": false}	failed	Missing Bearer Token	\N	<ts>	\N	{"Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Accept": "*/*", "Host": "127.0.0.1:43639", "Content-Length": "28"}	\N	0.0	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	<ts>	\N	request_rejected	\N	\N	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	req-0000	{"heartbeat": {"status": 0}, "monitor": {"name": "web-0"}, "msg": "\u00dcn\u00efc\u00f8d\u00e9 \u2713"}	processed	\N	1000	<ts>	create	{"Content-Type": "application/json"}	\N	\N	203.0.113.7	0	\N	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	req-0001	{"heartbeat": {"status": 1}, "monitor": {"name": "web-1"}, "msg": "\u00dcn\u00efc\u00f8d\u00e9 \u2713"}	failed	\N	\N	<ts>	\N	{"Content-Type": "application/json"}	\N	\N	203.0.113.7	0	\N	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	req-0002	{"heartbeat": {"status": 0}, "monitor": {"name": "web-2"}, "msg": "\u00dcn\u00efc\u00f8d\u00e9 \u2713"}	dlq	\N	\N	<ts>	\N	{"Content-Type": "application/json"}	\N	\N	203.0.113.7	0	\N	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
  ⋮
  hookwise_cw_items_2 string expiring "[{\"id\": 31, \"name\": \"Item A\"}, {\"id\": 32, \"name\": \"Item B\", \"inactiveFlag\": false}]"
  hookwise_cw_statuses_1 string expiring "[{\"id\": 11, \"name\": \"New\"}, {\"id\": 12, \"name\": \"Closed\", \"closedStatus\": true}]"
  ## queued jobs
- {"args": ["cfg-alpha-0000000000000000000000000000000000000000000000000001", {"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}, "[..]"], "kwargs": {"headers": {"Connection": "close", "Content-Length": "58", "Content-Type": "application/json", "Host": "127.0.0.1:[..]", "User-Agent": "hookwise-harness/1"}, "log_id": "[..]", "source_ip": "127.0.0.1"}, "task": "hookwise.process_webhook"}
  {"args": ["cfg-alpha-0000000000000000000000000000000000000000000000000001", {"heartbeat": {"status": 0}, "monitor": {"name": "web-1 #CW-ACME2"}, "msg": "down"}, null], "kwargs": {}, "task": "hookwise.run_llm_rca"}
  {"args": ["cfg-bravo-0000000000000000000000000000000000000000000000000002", {}, null], "kwargs": {}, "task": "hookwise.run_llm_rca"}
  {"args": ["cfg-alpha-0000000000000000000000000000000000000000000000000001", {"heartbeat": {"status": "0"}, "message": "This is a simulated webhook payload.", "monitor": {"name": "Test Monitor for Alpha uptime"}, "msg": "Common test message for webhook verification", "status": "0", "title": "Manual Test Trigger"}, "test_1796074289_cdbfa8f3"], "kwargs": {"log_id": "[..]", "source_ip": "system"}, "task": "hookwise.process_webhook"}
  {"args": ["cfg-bravo-0000000000000000000000000000000000000000000000000002", {"heartbeat": {"status": "0"}, "message": "This is a simulated webhook payload.", "monitor": {"name": "Test Monitor for Bravo backups"}, "msg": "Common test message for webhook verification", "status": "0", "title": "Manual Test Trigger"}, "test_1796074289_e2c1976f"], "kwargs": {"log_id": "[..]", "source_ip": "system"}, "task": "hookwise.process_webhook"}
+ {"args": ["cfg-alpha-0000000000000000000000000000000000000000000000000001", {"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}, "[..]"], "kwargs": {"headers": {"Accept": "*/*", "Content-Length": "58", "Content-Type": "application/json", "Host": "127.0.0.1:43639", "User-Agent": "hookwise-harness/1"}, "log_id": "[..]", "source_ip": "127.0.0.1"}, "task": "hookwise.process_webhook"}
```

### 999-unknown-route

Arguments: `GET /does-not-exist`

at effects, line 21, column 237, char 1405: expected "….1\",\"headers\":{\"⟨H⟩ost\":\"127.0.0.1:", got "….1\",\"headers\":{\"⟨C⟩ontent-Type\":\"ap…"

effects:

```diff
  ⋮
  ## table customer_webhook
  ## table customer_webhook_delivery
  ## table delivery_outbox
- <uuid>	<uuid>	hookwise.process_webhook	{"config_id":"cfg-alpha-0000000000000000000000000000000000000000000000000001","data":{"heartbeat":{"status":0},"monitor":{"name":"web-1"}},"request_id":"<uuid>","source_ip":"127.0.0.1","headers":{"Host":"127.0.0.1:[..]","Connection":"close","Content-Type":"application/json","User-Agent":"hookwise-harness/1","Content-Length":"58"},"log_id":"<uuid>"}	dispatched	1	\N	<ts>	<ts>
+ <uuid>	<uuid>	hookwise.process_webhook	{"config_id":"cfg-alpha-0000000000000000000000000000000000000000000000000001","data":{"heartbeat":{"status":0},"monitor":{"name":"web-1"}},"request_id":"<uuid>","source_ip":"127.0.0.1","headers":{"Content-Type":"application/json","User-Agent":"hookwise-harness/1","Accept":"*/*","Host":"127.0.0.1:43639","Content-Length":"58"},"log_id":"<uuid>"}	dispatched	1	\N	<ts>	<ts>
  <uuid>	<uuid>	hookwise.process_webhook	{"config_id":"cfg-alpha-0000000000000000000000000000000000000000000000000001","data":{"monitor":{"name":"Test Monitor for Alpha uptime"},"status":"0","msg":"Common test message for webhook verification","heartbeat":{"status":"0"},"title":"Manual Test Trigger","message":"This is a simulated webhook payload."},"request_id":"test_1796074289_cdbfa8f3","source_ip":"system","headers":null,"log_id":"<uuid>"}	dispatched	1	\N	<ts>	<ts>
  <uuid>	<uuid>	hookwise.process_webhook	{"config_id":"cfg-bravo-0000000000000000000000000000000000000000000000000002","data":{"monitor":{"name":"Test Monitor for Bravo backups"},"status":"0","msg":"Common test message for webhook verification","heartbeat":{"status":"0"},"title":"Manual Test Trigger","message":"This is a simulated webhook payload."},"request_id":"test_1796074289_e2c1976f","source_ip":"system","headers":null,"log_id":"<uuid>"}	dispatched	1	\N	<ts>	<ts>
  ## table endpoint_tag
  ⋮
  cfg-alpha-0000000000000000000000000000000000000000000000000001	Alpha uptime	fernet(alpha-bearer-token-0001)	ACME	Service Board	New	\N	\N	\N	Priority 3	heartbeat.status	0	1	\N	\N	\N	\N	\N	\N	<ts>	\N	True	False	\N	\N	False	1	\N	False	True	False	OK	\N	\N	\N	\N	False	24	\N	\N	\N	60	True	5	1	300	False	\N	\N	60	\N	False	\N	\N	\N	True	True
  cfg-bravo-0000000000000000000000000000000000000000000000000002	Bravo backups	fernet(bravo-bearer-token-0002)	\N	\N	\N	\N	\N	\N	\N	heartbeat.status	0	1	\N	\N	[{"path": "$.monitor.name", "regex": "^db-(?=prod)", "overrides": {"priority": "Priority 1"}, "stop_processing": true}]	\N	10.0.0.0/8	\N	<ts>	\N	True	False	\N	\N	False	2	\N	False	True	False	OK	\N	\N	\N	\N	False	24	\N	\N	\N	60	True	5	1	300	False	\N	\N	60	\N	False	\N	\N	\N	True	True
  ## table webhook_log
- <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}	queued	\N	\N	<ts>	\N	{"Host": "127.0.0.1:[..]", "Connection": "close", "Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Content-Length": "58"}	\N	\N	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
- <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"rejected_body_sha256": "cb755fc252d5f15a58e660e781a8099fa5e0f3d84fba9d0f0356f6020a2cdf99", "rejected_body_bytes": 28, "preview": "{\"heartbeat\": {\"status\": 0}}", "preview_truncated": false}	failed	Missing Bearer Token	\N	<ts>	\N	{"Host": "127.0.0.1:[..]", "Connection": "close", "Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Content-Length": "28"}	\N	0.0	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	<ts>	\N	request_rejected	\N	\N	\N	\N	\N
+ <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}	queued	\N	\N	<ts>	\N	{"Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Accept": "*/*", "Host": "127.0.0.1:43639", "Content-Length": "58"}	\N	\N	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
+ <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"rejected_body_sha256": "cb755fc252d5f15a58e660e781a8099fa5e0f3d84fba9d0f0356f6020a2cdf99", "rejected_body_bytes": 28, "preview": "{\"heartbeat\": {\"status\": 0}}", "preview_truncated": false}	failed	Missing Bearer Token	\N	<ts>	\N	{"Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Accept": "*/*", "Host": "127.0.0.1:43639", "Content-Length": "28"}	\N	0.0	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	<ts>	\N	request_rejected	\N	\N	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	req-0000	{"heartbeat": {"status": 0}, "monitor": {"name": "web-0"}, "msg": "\u00dcn\u00efc\u00f8d\u00e9 \u2713"}	processed	\N	1000	<ts>	create	{"Content-Type": "application/json"}	\N	\N	203.0.113.7	0	\N	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	req-0001	{"heartbeat": {"status": 1}, "monitor": {"name": "web-1"}, "msg": "\u00dcn\u00efc\u00f8d\u00e9 \u2713"}	failed	\N	\N	<ts>	\N	{"Content-Type": "application/json"}	\N	\N	203.0.113.7	0	\N	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	req-0002	{"heartbeat": {"status": 0}, "monitor": {"name": "web-2"}, "msg": "\u00dcn\u00efc\u00f8d\u00e9 \u2713"}	dlq	\N	\N	<ts>	\N	{"Content-Type": "application/json"}	\N	\N	203.0.113.7	0	\N	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
  ⋮
  hookwise_cw_items_2 string expiring "[{\"id\": 31, \"name\": \"Item A\"}, {\"id\": 32, \"name\": \"Item B\", \"inactiveFlag\": false}]"
  hookwise_cw_statuses_1 string expiring "[{\"id\": 11, \"name\": \"New\"}, {\"id\": 12, \"name\": \"Closed\", \"closedStatus\": true}]"
  ## queued jobs
- {"args": ["cfg-alpha-0000000000000000000000000000000000000000000000000001", {"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}, "[..]"], "kwargs": {"headers": {"Connection": "close", "Content-Length": "58", "Content-Type": "application/json", "Host": "127.0.0.1:[..]", "User-Agent": "hookwise-harness/1"}, "log_id": "[..]", "source_ip": "127.0.0.1"}, "task": "hookwise.process_webhook"}
  {"args": ["cfg-alpha-0000000000000000000000000000000000000000000000000001", {"heartbeat": {"status": 0}, "monitor": {"name": "web-1 #CW-ACME2"}, "msg": "down"}, null], "kwargs": {}, "task": "hookwise.run_llm_rca"}
  {"args": ["cfg-bravo-0000000000000000000000000000000000000000000000000002", {}, null], "kwargs": {}, "task": "hookwise.run_llm_rca"}
  {"args": ["cfg-alpha-0000000000000000000000000000000000000000000000000001", {"heartbeat": {"status": "0"}, "message": "This is a simulated webhook payload.", "monitor": {"name": "Test Monitor for Alpha uptime"}, "msg": "Common test message for webhook verification", "status": "0", "title": "Manual Test Trigger"}, "test_1796074289_cdbfa8f3"], "kwargs": {"log_id": "[..]", "source_ip": "system"}, "task": "hookwise.process_webhook"}
  {"args": ["cfg-bravo-0000000000000000000000000000000000000000000000000002", {"heartbeat": {"status": "0"}, "message": "This is a simulated webhook payload.", "monitor": {"name": "Test Monitor for Bravo backups"}, "msg": "Common test message for webhook verification", "status": "0", "title": "Manual Test Trigger"}, "test_1796074289_e2c1976f"], "kwargs": {"log_id": "[..]", "source_ip": "system"}, "task": "hookwise.process_webhook"}
+ {"args": ["cfg-alpha-0000000000000000000000000000000000000000000000000001", {"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}, "[..]"], "kwargs": {"headers": {"Accept": "*/*", "Content-Length": "58", "Content-Type": "application/json", "Host": "127.0.0.1:43639", "User-Agent": "hookwise-harness/1"}, "log_id": "[..]", "source_ip": "127.0.0.1"}, "task": "hookwise.process_webhook"}
```
