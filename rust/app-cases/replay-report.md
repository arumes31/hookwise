# App replay

Build: `rust/app/target/debug/run-original`

Passed: 10/13

Fallback rate: 100.0% (13/13 cases answered by the original)

## Distinct differences

| Cases | Id | Where | Kind |
| ---: | --- | --- | --- |
| 3 | `6d7a78c6` | `effects` | text |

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
+ <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"rejected_body_sha256": "cb755fc252d5f15a58e660e781a8099fa5e0f3d84fba9d0f0356f6020a2cdf99", "rejected_body_bytes": 28, "preview": "{\"heartbeat\": {\"status\": 0}}", "preview_truncated": false}	failed	Missing Bearer Token	\N	<ts>	\N	{"Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Accept": "*/*", "Host": "127.0.0.1:37959", "Content-Length": "28"}	\N	0.0	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	<ts>	\N	request_rejected	\N	\N	\N	\N	\N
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
+ <uuid>	<uuid>	hookwise.process_webhook	{"config_id":"cfg-alpha-0000000000000000000000000000000000000000000000000001","data":{"heartbeat":{"status":0},"monitor":{"name":"web-1"}},"request_id":"<uuid>","source_ip":"127.0.0.1","headers":{"Content-Type":"application/json","User-Agent":"hookwise-harness/1","Accept":"*/*","Host":"127.0.0.1:37959","Content-Length":"58"},"log_id":"<uuid>"}	dispatched	1	\N	<ts>	<ts>
  ## table endpoint_tag
  ## table endpoint_tag_association
  ## table event_annotation
  ⋮
  cfg-alpha-0000000000000000000000000000000000000000000000000001	Alpha uptime	fernet(alpha-bearer-token-0001)	ACME	Service Board	New	\N	\N	\N	Priority 3	heartbeat.status	0	1	\N	\N	\N	\N	\N	\N	<ts>	\N	True	False	\N	\N	False	1	\N	False	True	False	OK	\N	\N	\N	\N	False	24	\N	\N	\N	60	True	5	1	300	False	\N	\N	60	\N	False	\N	\N	\N	True	True
  cfg-bravo-0000000000000000000000000000000000000000000000000002	Bravo backups	fernet(bravo-bearer-token-0002)	\N	\N	\N	\N	\N	\N	\N	heartbeat.status	0	1	\N	\N	[{"path": "$.monitor.name", "regex": "^db-(?=prod)", "overrides": {"priority": "Priority 1"}, "stop_processing": true}]	\N	10.0.0.0/8	\N	<ts>	\N	True	False	\N	\N	False	2	\N	False	True	False	OK	\N	\N	\N	\N	False	24	\N	\N	\N	60	True	5	1	300	False	\N	\N	60	\N	False	\N	\N	\N	True	True
  ## table webhook_log
- <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}	queued	\N	\N	<ts>	\N	{"Host": "127.0.0.1:[..]", "Connection": "close", "Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Content-Length": "58"}	\N	\N	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
- <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"rejected_body_sha256": "cb755fc252d5f15a58e660e781a8099fa5e0f3d84fba9d0f0356f6020a2cdf99", "rejected_body_bytes": 28, "preview": "{\"heartbeat\": {\"status\": 0}}", "preview_truncated": false}	failed	Missing Bearer Token	\N	<ts>	\N	{"Host": "127.0.0.1:[..]", "Connection": "close", "Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Content-Length": "28"}	\N	0.0	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	<ts>	\N	request_rejected	\N	\N	\N	\N	\N
+ <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}	queued	\N	\N	<ts>	\N	{"Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Accept": "*/*", "Host": "127.0.0.1:37959", "Content-Length": "58"}	\N	\N	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
+ <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"rejected_body_sha256": "cb755fc252d5f15a58e660e781a8099fa5e0f3d84fba9d0f0356f6020a2cdf99", "rejected_body_bytes": 28, "preview": "{\"heartbeat\": {\"status\": 0}}", "preview_truncated": false}	failed	Missing Bearer Token	\N	<ts>	\N	{"Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Accept": "*/*", "Host": "127.0.0.1:37959", "Content-Length": "28"}	\N	0.0	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	<ts>	\N	request_rejected	\N	\N	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	req-0000	{"heartbeat": {"status": 0}, "monitor": {"name": "web-0"}, "msg": "\u00dcn\u00efc\u00f8d\u00e9 \u2713"}	processed	\N	1000	<ts>	create	{"Content-Type": "application/json"}	\N	\N	203.0.113.7	0	\N	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	req-0001	{"heartbeat": {"status": 1}, "monitor": {"name": "web-1"}, "msg": "\u00dcn\u00efc\u00f8d\u00e9 \u2713"}	failed	\N	\N	<ts>	\N	{"Content-Type": "application/json"}	\N	\N	203.0.113.7	0	\N	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	req-0002	{"heartbeat": {"status": 0}, "monitor": {"name": "web-2"}, "msg": "\u00dcn\u00efc\u00f8d\u00e9 \u2713"}	dlq	\N	\N	<ts>	\N	{"Content-Type": "application/json"}	\N	\N	203.0.113.7	0	\N	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
  ⋮
  hookwise:user-sessions:[..] set expiring ["OtdNAWpi-F7j5s_H35QU_FZwG6oNmIHgMxy_rDzGcBI"]
  hookwise:user-sessions:[..] set expiring ["CJXsxLF6sVcPr2RdGhIop5813jV1pH0ykW_4gLG5BXs"]
  ## queued jobs
- {"args": ["cfg-alpha-0000000000000000000000000000000000000000000000000001", {"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}, "[..]"], "kwargs": {"headers": {"Connection": "close", "Content-Length": "58", "Content-Type": "application/json", "Host": "127.0.0.1:[..]", "User-Agent": "hookwise-harness/1"}, "log_id": "[..]", "source_ip": "127.0.0.1"}, "task": "hookwise.process_webhook"}
+ {"args": ["cfg-alpha-0000000000000000000000000000000000000000000000000001", {"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}, "[..]"], "kwargs": {"headers": {"Accept": "*/*", "Content-Length": "58", "Content-Type": "application/json", "Host": "127.0.0.1:37959", "User-Agent": "hookwise-harness/1"}, "log_id": "[..]", "source_ip": "127.0.0.1"}, "task": "hookwise.process_webhook"}
```

### 999-unknown-route

Arguments: `GET /does-not-exist`

at effects, line 14, column 237, char 763: expected "….1\",\"headers\":{\"⟨H⟩ost\":\"127.0.0.1:", got "….1\",\"headers\":{\"⟨C⟩ontent-Type\":\"ap…"

effects:

```diff
  ⋮
  ## table customer_webhook
  ## table customer_webhook_delivery
  ## table delivery_outbox
- <uuid>	<uuid>	hookwise.process_webhook	{"config_id":"cfg-alpha-0000000000000000000000000000000000000000000000000001","data":{"heartbeat":{"status":0},"monitor":{"name":"web-1"}},"request_id":"<uuid>","source_ip":"127.0.0.1","headers":{"Host":"127.0.0.1:[..]","Connection":"close","Content-Type":"application/json","User-Agent":"hookwise-harness/1","Content-Length":"58"},"log_id":"<uuid>"}	dispatched	1	\N	<ts>	<ts>
+ <uuid>	<uuid>	hookwise.process_webhook	{"config_id":"cfg-alpha-0000000000000000000000000000000000000000000000000001","data":{"heartbeat":{"status":0},"monitor":{"name":"web-1"}},"request_id":"<uuid>","source_ip":"127.0.0.1","headers":{"Content-Type":"application/json","User-Agent":"hookwise-harness/1","Accept":"*/*","Host":"127.0.0.1:37959","Content-Length":"58"},"log_id":"<uuid>"}	dispatched	1	\N	<ts>	<ts>
  ## table endpoint_tag
  ## table endpoint_tag_association
  ## table event_annotation
  ⋮
  cfg-alpha-0000000000000000000000000000000000000000000000000001	Alpha uptime	fernet(alpha-bearer-token-0001)	ACME	Service Board	New	\N	\N	\N	Priority 3	heartbeat.status	0	1	\N	\N	\N	\N	\N	\N	<ts>	\N	True	False	\N	\N	False	1	\N	False	True	False	OK	\N	\N	\N	\N	False	24	\N	\N	\N	60	True	5	1	300	False	\N	\N	60	\N	False	\N	\N	\N	True	True
  cfg-bravo-0000000000000000000000000000000000000000000000000002	Bravo backups	fernet(bravo-bearer-token-0002)	\N	\N	\N	\N	\N	\N	\N	heartbeat.status	0	1	\N	\N	[{"path": "$.monitor.name", "regex": "^db-(?=prod)", "overrides": {"priority": "Priority 1"}, "stop_processing": true}]	\N	10.0.0.0/8	\N	<ts>	\N	True	False	\N	\N	False	2	\N	False	True	False	OK	\N	\N	\N	\N	False	24	\N	\N	\N	60	True	5	1	300	False	\N	\N	60	\N	False	\N	\N	\N	True	True
  ## table webhook_log
- <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}	queued	\N	\N	<ts>	\N	{"Host": "127.0.0.1:[..]", "Connection": "close", "Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Content-Length": "58"}	\N	\N	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
- <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"rejected_body_sha256": "cb755fc252d5f15a58e660e781a8099fa5e0f3d84fba9d0f0356f6020a2cdf99", "rejected_body_bytes": 28, "preview": "{\"heartbeat\": {\"status\": 0}}", "preview_truncated": false}	failed	Missing Bearer Token	\N	<ts>	\N	{"Host": "127.0.0.1:[..]", "Connection": "close", "Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Content-Length": "28"}	\N	0.0	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	<ts>	\N	request_rejected	\N	\N	\N	\N	\N
+ <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}	queued	\N	\N	<ts>	\N	{"Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Accept": "*/*", "Host": "127.0.0.1:37959", "Content-Length": "58"}	\N	\N	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
+ <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"rejected_body_sha256": "cb755fc252d5f15a58e660e781a8099fa5e0f3d84fba9d0f0356f6020a2cdf99", "rejected_body_bytes": 28, "preview": "{\"heartbeat\": {\"status\": 0}}", "preview_truncated": false}	failed	Missing Bearer Token	\N	<ts>	\N	{"Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Accept": "*/*", "Host": "127.0.0.1:37959", "Content-Length": "28"}	\N	0.0	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	<ts>	\N	request_rejected	\N	\N	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	req-0000	{"heartbeat": {"status": 0}, "monitor": {"name": "web-0"}, "msg": "\u00dcn\u00efc\u00f8d\u00e9 \u2713"}	processed	\N	1000	<ts>	create	{"Content-Type": "application/json"}	\N	\N	203.0.113.7	0	\N	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	req-0001	{"heartbeat": {"status": 1}, "monitor": {"name": "web-1"}, "msg": "\u00dcn\u00efc\u00f8d\u00e9 \u2713"}	failed	\N	\N	<ts>	\N	{"Content-Type": "application/json"}	\N	\N	203.0.113.7	0	\N	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	req-0002	{"heartbeat": {"status": 0}, "monitor": {"name": "web-2"}, "msg": "\u00dcn\u00efc\u00f8d\u00e9 \u2713"}	dlq	\N	\N	<ts>	\N	{"Content-Type": "application/json"}	\N	\N	203.0.113.7	0	\N	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
  ⋮
  hookwise:user-sessions:[..] set expiring ["OtdNAWpi-F7j5s_H35QU_FZwG6oNmIHgMxy_rDzGcBI"]
  hookwise:user-sessions:[..] set expiring ["CJXsxLF6sVcPr2RdGhIop5813jV1pH0ykW_4gLG5BXs"]
  ## queued jobs
- {"args": ["cfg-alpha-0000000000000000000000000000000000000000000000000001", {"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}, "[..]"], "kwargs": {"headers": {"Connection": "close", "Content-Length": "58", "Content-Type": "application/json", "Host": "127.0.0.1:[..]", "User-Agent": "hookwise-harness/1"}, "log_id": "[..]", "source_ip": "127.0.0.1"}, "task": "hookwise.process_webhook"}
+ {"args": ["cfg-alpha-0000000000000000000000000000000000000000000000000001", {"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}, "[..]"], "kwargs": {"headers": {"Accept": "*/*", "Content-Length": "58", "Content-Type": "application/json", "Host": "127.0.0.1:37959", "User-Agent": "hookwise-harness/1"}, "log_id": "[..]", "source_ip": "127.0.0.1"}, "task": "hookwise.process_webhook"}
```
