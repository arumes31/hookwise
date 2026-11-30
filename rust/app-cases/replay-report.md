# App replay

Build: `rust/app/target/debug/run-original`

Passed: 10/112

Fallback rate: 8.0% (9/112 cases answered by the original)

## Distinct differences

| Cases | Id | Where | Kind |
| ---: | --- | --- | --- |
| 102 | `6d7a78c6` | `effects` | text |

## Failing cases

### 030-ingest-no-auth

Arguments: `POST /w/cfg-alpha-0000000000000000000000000000000000000000000000000001`

at effects, line 83, column 314, char 5204: expected "…en\t\\N\t<ts>\t\\N\t{\"⟨H⟩ost\": \"127.0.0.1…", got "…en\t\\N\t<ts>\t\\N\t{\"⟨C⟩ontent-Type\": \"a…"

effects:

```diff
  ⋮
  cfg-delta-000000000000000000000000000000000000000000000000000004	Delta archived	fernet(delta-bearer-token-0004)	\N	\N	\N	\N	\N	\N	\N	heartbeat.status	0	1	\N	\N	\N	\N	\N	\N	<ts>	\N	False	False	\N	\N	False	4	\N	False	True	False	OK	\N	\N	\N	\N	False	24	\N	\N	\N	60	True	5	1	300	False	<ts>	\N	60	\N	False	\N	\N	\N	True	True
  cfg-echo-0000000000000000000000000000000000000000000000000000005	Echo rotate	fernet(echo-bearer-token-0005)	\N	\N	\N	\N	\N	\N	\N	heartbeat.status	0	1	\N	\N	\N	\N	\N	\N	<ts>	\N	True	False	\N	\N	False	5	\N	False	True	False	OK	\N	\N	\N	\N	False	24	\N	\N	\N	60	True	5	1	300	False	\N	\N	60	\N	False	\N	\N	\N	True	True
  ## table webhook_log
- <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"rejected_body_sha256": "cb755fc252d5f15a58e660e781a8099fa5e0f3d84fba9d0f0356f6020a2cdf99", "rejected_body_bytes": 28, "preview": "{\"heartbeat\": {\"status\": 0}}", "preview_truncated": false}	failed	Missing Bearer Token	\N	<ts>	\N	{"Host": "127.0.0.1:[..]", "Connection": "close", "Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Content-Length": "28"}	\N	0.0	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	<ts>	\N	request_rejected	\N	\N	\N	\N	\N
+ <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"rejected_body_sha256": "cb755fc252d5f15a58e660e781a8099fa5e0f3d84fba9d0f0356f6020a2cdf99", "rejected_body_bytes": 28, "preview": "{\"heartbeat\": {\"status\": 0}}", "preview_truncated": false}	failed	Missing Bearer Token	\N	<ts>	\N	{"Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Accept": "*/*", "Host": "127.0.0.1:38773", "Content-Length": "28"}	\N	0.0	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	<ts>	\N	request_rejected	\N	\N	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	req-0000	{"heartbeat": {"status": 0}, "monitor": {"name": "web-0"}, "msg": "\u00dcn\u00efc\u00f8d\u00e9 \u2713"}	processed	\N	1000	<ts>	create	{"Content-Type": "application/json"}	\N	\N	203.0.113.7	0	\N	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	req-0001	{"heartbeat": {"status": 1}, "monitor": {"name": "web-1"}, "msg": "\u00dcn\u00efc\u00f8d\u00e9 \u2713"}	failed	\N	\N	<ts>	\N	{"Content-Type": "application/json"}	\N	\N	203.0.113.7	0	\N	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	req-0002	{"heartbeat": {"status": 0}, "monitor": {"name": "web-2"}, "msg": "\u00dcn\u00efc\u00f8d\u00e9 \u2713"}	dlq	\N	\N	<ts>	\N	{"Content-Type": "application/json"}	\N	\N	203.0.113.7	0	\N	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
  ⋮
```

### 031-ingest-bearer

Arguments: `POST /w/cfg-alpha-0000000000000000000000000000000000000000000000000001`

at effects, line 15, column 237, char 954: expected "….1\",\"headers\":{\"⟨H⟩ost\":\"127.0.0.1:", got "….1\",\"headers\":{\"⟨C⟩ontent-Type\":\"ap…"

effects:

```diff
  ⋮
  <uuid>	Charlie SOC	\N	cfg-charlie-0000000000000000000000000000000000000000000000000003	ACME	fernet(https://soc.example.com/hook)	$.score	5.0	\N	\N	True	<ts>	1	\N	hookwise	\N	$.severity	high	
  ## table customer_webhook_delivery
  ## table delivery_outbox
- <uuid>	<uuid>	hookwise.process_webhook	{"config_id":"cfg-alpha-0000000000000000000000000000000000000000000000000001","data":{"heartbeat":{"status":0},"monitor":{"name":"web-1"}},"request_id":"<uuid>","source_ip":"127.0.0.1","headers":{"Host":"127.0.0.1:[..]","Connection":"close","Content-Type":"application/json","User-Agent":"hookwise-harness/1","Content-Length":"58"},"log_id":"<uuid>"}	dispatched	1	\N	<ts>	<ts>
+ <uuid>	<uuid>	hookwise.process_webhook	{"config_id":"cfg-alpha-0000000000000000000000000000000000000000000000000001","data":{"heartbeat":{"status":0},"monitor":{"name":"web-1"}},"request_id":"<uuid>","source_ip":"127.0.0.1","headers":{"Content-Type":"application/json","User-Agent":"hookwise-harness/1","Accept":"*/*","Host":"127.0.0.1:38773","Content-Length":"58"},"log_id":"<uuid>"}	dispatched	1	\N	<ts>	<ts>
  ## table endpoint_tag
  <uuid>	db	<ts>
  <uuid>	prod	<ts>
  ⋮
  cfg-delta-000000000000000000000000000000000000000000000000000004	Delta archived	fernet(delta-bearer-token-0004)	\N	\N	\N	\N	\N	\N	\N	heartbeat.status	0	1	\N	\N	\N	\N	\N	\N	<ts>	\N	False	False	\N	\N	False	4	\N	False	True	False	OK	\N	\N	\N	\N	False	24	\N	\N	\N	60	True	5	1	300	False	<ts>	\N	60	\N	False	\N	\N	\N	True	True
  cfg-echo-0000000000000000000000000000000000000000000000000000005	Echo rotate	fernet(echo-bearer-token-0005)	\N	\N	\N	\N	\N	\N	\N	heartbeat.status	0	1	\N	\N	\N	\N	\N	\N	<ts>	\N	True	False	\N	\N	False	5	\N	False	True	False	OK	\N	\N	\N	\N	False	24	\N	\N	\N	60	True	5	1	300	False	\N	\N	60	\N	False	\N	\N	\N	True	True
  ## table webhook_log
- <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}	queued	\N	\N	<ts>	\N	{"Host": "127.0.0.1:[..]", "Connection": "close", "Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Content-Length": "58"}	\N	\N	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
- <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"rejected_body_sha256": "cb755fc252d5f15a58e660e781a8099fa5e0f3d84fba9d0f0356f6020a2cdf99", "rejected_body_bytes": 28, "preview": "{\"heartbeat\": {\"status\": 0}}", "preview_truncated": false}	failed	Missing Bearer Token	\N	<ts>	\N	{"Host": "127.0.0.1:[..]", "Connection": "close", "Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Content-Length": "28"}	\N	0.0	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	<ts>	\N	request_rejected	\N	\N	\N	\N	\N
+ <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}	queued	\N	\N	<ts>	\N	{"Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Accept": "*/*", "Host": "127.0.0.1:38773", "Content-Length": "58"}	\N	\N	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
+ <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"rejected_body_sha256": "cb755fc252d5f15a58e660e781a8099fa5e0f3d84fba9d0f0356f6020a2cdf99", "rejected_body_bytes": 28, "preview": "{\"heartbeat\": {\"status\": 0}}", "preview_truncated": false}	failed	Missing Bearer Token	\N	<ts>	\N	{"Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Accept": "*/*", "Host": "127.0.0.1:38773", "Content-Length": "28"}	\N	0.0	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	<ts>	\N	request_rejected	\N	\N	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	req-0000	{"heartbeat": {"status": 0}, "monitor": {"name": "web-0"}, "msg": "\u00dcn\u00efc\u00f8d\u00e9 \u2713"}	processed	\N	1000	<ts>	create	{"Content-Type": "application/json"}	\N	\N	203.0.113.7	0	\N	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	req-0001	{"heartbeat": {"status": 1}, "monitor": {"name": "web-1"}, "msg": "\u00dcn\u00efc\u00f8d\u00e9 \u2713"}	failed	\N	\N	<ts>	\N	{"Content-Type": "application/json"}	\N	\N	203.0.113.7	0	\N	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	req-0002	{"heartbeat": {"status": 0}, "monitor": {"name": "web-2"}, "msg": "\u00dcn\u00efc\u00f8d\u00e9 \u2713"}	dlq	\N	\N	<ts>	\N	{"Content-Type": "application/json"}	\N	\N	203.0.113.7	0	\N	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
  ⋮
  hookwise:user-sessions:[..] set expiring ["OhC8y2r430-aMBrUptIIh8vPavtwh3oxprczk6MAsCw"]
  hookwise:user-sessions:[..] set expiring ["MWhvYLqcs91atC1oyuaEJ46XxnwGJktwiuxtdjZf5BM"]
  ## queued jobs
- {"args": ["cfg-alpha-0000000000000000000000000000000000000000000000000001", {"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}, "[..]"], "kwargs": {"headers": {"Connection": "close", "Content-Length": "58", "Content-Type": "application/json", "Host": "127.0.0.1:[..]", "User-Agent": "hookwise-harness/1"}, "log_id": "[..]", "source_ip": "127.0.0.1"}, "task": "hookwise.process_webhook"}
+ {"args": ["cfg-alpha-0000000000000000000000000000000000000000000000000001", {"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}, "[..]"], "kwargs": {"headers": {"Accept": "*/*", "Content-Length": "58", "Content-Type": "application/json", "Host": "127.0.0.1:38773", "User-Agent": "hookwise-harness/1"}, "log_id": "[..]", "source_ip": "127.0.0.1"}, "task": "hookwise.process_webhook"}
```

### 200-new-form-admin

Arguments: `GET /endpoint/new`

at effects, line 15, column 237, char 954: expected "….1\",\"headers\":{\"⟨H⟩ost\":\"127.0.0.1:", got "….1\",\"headers\":{\"⟨C⟩ontent-Type\":\"ap…"

effects:

```diff
  ⋮
  <uuid>	Charlie SOC	\N	cfg-charlie-0000000000000000000000000000000000000000000000000003	ACME	fernet(https://soc.example.com/hook)	$.score	5.0	\N	\N	True	<ts>	1	\N	hookwise	\N	$.severity	high	
  ## table customer_webhook_delivery
  ## table delivery_outbox
- <uuid>	<uuid>	hookwise.process_webhook	{"config_id":"cfg-alpha-0000000000000000000000000000000000000000000000000001","data":{"heartbeat":{"status":0},"monitor":{"name":"web-1"}},"request_id":"<uuid>","source_ip":"127.0.0.1","headers":{"Host":"127.0.0.1:[..]","Connection":"close","Content-Type":"application/json","User-Agent":"hookwise-harness/1","Content-Length":"58"},"log_id":"<uuid>"}	dispatched	1	\N	<ts>	<ts>
+ <uuid>	<uuid>	hookwise.process_webhook	{"config_id":"cfg-alpha-0000000000000000000000000000000000000000000000000001","data":{"heartbeat":{"status":0},"monitor":{"name":"web-1"}},"request_id":"<uuid>","source_ip":"127.0.0.1","headers":{"Content-Type":"application/json","User-Agent":"hookwise-harness/1","Accept":"*/*","Host":"127.0.0.1:38773","Content-Length":"58"},"log_id":"<uuid>"}	dispatched	1	\N	<ts>	<ts>
  ## table endpoint_tag
  <uuid>	db	<ts>
  <uuid>	prod	<ts>
  ⋮
  cfg-delta-000000000000000000000000000000000000000000000000000004	Delta archived	fernet(delta-bearer-token-0004)	\N	\N	\N	\N	\N	\N	\N	heartbeat.status	0	1	\N	\N	\N	\N	\N	\N	<ts>	\N	False	False	\N	\N	False	4	\N	False	True	False	OK	\N	\N	\N	\N	False	24	\N	\N	\N	60	True	5	1	300	False	<ts>	\N	60	\N	False	\N	\N	\N	True	True
  cfg-echo-0000000000000000000000000000000000000000000000000000005	Echo rotate	fernet(echo-bearer-token-0005)	\N	\N	\N	\N	\N	\N	\N	heartbeat.status	0	1	\N	\N	\N	\N	\N	\N	<ts>	\N	True	False	\N	\N	False	5	\N	False	True	False	OK	\N	\N	\N	\N	False	24	\N	\N	\N	60	True	5	1	300	False	\N	\N	60	\N	False	\N	\N	\N	True	True
  ## table webhook_log
- <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}	queued	\N	\N	<ts>	\N	{"Host": "127.0.0.1:[..]", "Connection": "close", "Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Content-Length": "58"}	\N	\N	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
- <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"rejected_body_sha256": "cb755fc252d5f15a58e660e781a8099fa5e0f3d84fba9d0f0356f6020a2cdf99", "rejected_body_bytes": 28, "preview": "{\"heartbeat\": {\"status\": 0}}", "preview_truncated": false}	failed	Missing Bearer Token	\N	<ts>	\N	{"Host": "127.0.0.1:[..]", "Connection": "close", "Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Content-Length": "28"}	\N	0.0	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	<ts>	\N	request_rejected	\N	\N	\N	\N	\N
+ <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}	queued	\N	\N	<ts>	\N	{"Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Accept": "*/*", "Host": "127.0.0.1:38773", "Content-Length": "58"}	\N	\N	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
+ <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"rejected_body_sha256": "cb755fc252d5f15a58e660e781a8099fa5e0f3d84fba9d0f0356f6020a2cdf99", "rejected_body_bytes": 28, "preview": "{\"heartbeat\": {\"status\": 0}}", "preview_truncated": false}	failed	Missing Bearer Token	\N	<ts>	\N	{"Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Accept": "*/*", "Host": "127.0.0.1:38773", "Content-Length": "28"}	\N	0.0	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	<ts>	\N	request_rejected	\N	\N	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	req-0000	{"heartbeat": {"status": 0}, "monitor": {"name": "web-0"}, "msg": "\u00dcn\u00efc\u00f8d\u00e9 \u2713"}	processed	\N	1000	<ts>	create	{"Content-Type": "application/json"}	\N	\N	203.0.113.7	0	\N	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	req-0001	{"heartbeat": {"status": 1}, "monitor": {"name": "web-1"}, "msg": "\u00dcn\u00efc\u00f8d\u00e9 \u2713"}	failed	\N	\N	<ts>	\N	{"Content-Type": "application/json"}	\N	\N	203.0.113.7	0	\N	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	req-0002	{"heartbeat": {"status": 0}, "monitor": {"name": "web-2"}, "msg": "\u00dcn\u00efc\u00f8d\u00e9 \u2713"}	dlq	\N	\N	<ts>	\N	{"Content-Type": "application/json"}	\N	\N	203.0.113.7	0	\N	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
  ⋮
  hookwise:user-sessions:[..] set expiring ["OhC8y2r430-aMBrUptIIh8vPavtwh3oxprczk6MAsCw"]
  hookwise:user-sessions:[..] set expiring ["MWhvYLqcs91atC1oyuaEJ46XxnwGJktwiuxtdjZf5BM"]
  ## queued jobs
- {"args": ["cfg-alpha-0000000000000000000000000000000000000000000000000001", {"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}, "[..]"], "kwargs": {"headers": {"Connection": "close", "Content-Length": "58", "Content-Type": "application/json", "Host": "127.0.0.1:[..]", "User-Agent": "hookwise-harness/1"}, "log_id": "[..]", "source_ip": "127.0.0.1"}, "task": "hookwise.process_webhook"}
+ {"args": ["cfg-alpha-0000000000000000000000000000000000000000000000000001", {"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}, "[..]"], "kwargs": {"headers": {"Accept": "*/*", "Content-Length": "58", "Content-Type": "application/json", "Host": "127.0.0.1:38773", "User-Agent": "hookwise-harness/1"}, "log_id": "[..]", "source_ip": "127.0.0.1"}, "task": "hookwise.process_webhook"}
```

### 201-new-form-viewer

Arguments: `GET /endpoint/new`

at effects, line 16, column 237, char 1034: expected "….1\",\"headers\":{\"⟨H⟩ost\":\"127.0.0.1:", got "….1\",\"headers\":{\"⟨C⟩ontent-Type\":\"ap…"

effects:

```diff
  ⋮
  <uuid>	Charlie SOC	\N	cfg-charlie-0000000000000000000000000000000000000000000000000003	ACME	fernet(https://soc.example.com/hook)	$.score	5.0	\N	\N	True	<ts>	1	\N	hookwise	\N	$.severity	high	
  ## table customer_webhook_delivery
  ## table delivery_outbox
- <uuid>	<uuid>	hookwise.process_webhook	{"config_id":"cfg-alpha-0000000000000000000000000000000000000000000000000001","data":{"heartbeat":{"status":0},"monitor":{"name":"web-1"}},"request_id":"<uuid>","source_ip":"127.0.0.1","headers":{"Host":"127.0.0.1:[..]","Connection":"close","Content-Type":"application/json","User-Agent":"hookwise-harness/1","Content-Length":"58"},"log_id":"<uuid>"}	dispatched	1	\N	<ts>	<ts>
+ <uuid>	<uuid>	hookwise.process_webhook	{"config_id":"cfg-alpha-0000000000000000000000000000000000000000000000000001","data":{"heartbeat":{"status":0},"monitor":{"name":"web-1"}},"request_id":"<uuid>","source_ip":"127.0.0.1","headers":{"Content-Type":"application/json","User-Agent":"hookwise-harness/1","Accept":"*/*","Host":"127.0.0.1:38773","Content-Length":"58"},"log_id":"<uuid>"}	dispatched	1	\N	<ts>	<ts>
  ## table endpoint_tag
  <uuid>	db	<ts>
  <uuid>	prod	<ts>
  ⋮
  cfg-delta-000000000000000000000000000000000000000000000000000004	Delta archived	fernet(delta-bearer-token-0004)	\N	\N	\N	\N	\N	\N	\N	heartbeat.status	0	1	\N	\N	\N	\N	\N	\N	<ts>	\N	False	False	\N	\N	False	4	\N	False	True	False	OK	\N	\N	\N	\N	False	24	\N	\N	\N	60	True	5	1	300	False	<ts>	\N	60	\N	False	\N	\N	\N	True	True
  cfg-echo-0000000000000000000000000000000000000000000000000000005	Echo rotate	fernet(echo-bearer-token-0005)	\N	\N	\N	\N	\N	\N	\N	heartbeat.status	0	1	\N	\N	\N	\N	\N	\N	<ts>	\N	True	False	\N	\N	False	5	\N	False	True	False	OK	\N	\N	\N	\N	False	24	\N	\N	\N	60	True	5	1	300	False	\N	\N	60	\N	False	\N	\N	\N	True	True
  ## table webhook_log
- <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}	queued	\N	\N	<ts>	\N	{"Host": "127.0.0.1:[..]", "Connection": "close", "Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Content-Length": "58"}	\N	\N	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
- <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"rejected_body_sha256": "cb755fc252d5f15a58e660e781a8099fa5e0f3d84fba9d0f0356f6020a2cdf99", "rejected_body_bytes": 28, "preview": "{\"heartbeat\": {\"status\": 0}}", "preview_truncated": false}	failed	Missing Bearer Token	\N	<ts>	\N	{"Host": "127.0.0.1:[..]", "Connection": "close", "Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Content-Length": "28"}	\N	0.0	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	<ts>	\N	request_rejected	\N	\N	\N	\N	\N
+ <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}	queued	\N	\N	<ts>	\N	{"Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Accept": "*/*", "Host": "127.0.0.1:38773", "Content-Length": "58"}	\N	\N	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
+ <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"rejected_body_sha256": "cb755fc252d5f15a58e660e781a8099fa5e0f3d84fba9d0f0356f6020a2cdf99", "rejected_body_bytes": 28, "preview": "{\"heartbeat\": {\"status\": 0}}", "preview_truncated": false}	failed	Missing Bearer Token	\N	<ts>	\N	{"Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Accept": "*/*", "Host": "127.0.0.1:38773", "Content-Length": "28"}	\N	0.0	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	<ts>	\N	request_rejected	\N	\N	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	req-0000	{"heartbeat": {"status": 0}, "monitor": {"name": "web-0"}, "msg": "\u00dcn\u00efc\u00f8d\u00e9 \u2713"}	processed	\N	1000	<ts>	create	{"Content-Type": "application/json"}	\N	\N	203.0.113.7	0	\N	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	req-0001	{"heartbeat": {"status": 1}, "monitor": {"name": "web-1"}, "msg": "\u00dcn\u00efc\u00f8d\u00e9 \u2713"}	failed	\N	\N	<ts>	\N	{"Content-Type": "application/json"}	\N	\N	203.0.113.7	0	\N	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	req-0002	{"heartbeat": {"status": 0}, "monitor": {"name": "web-2"}, "msg": "\u00dcn\u00efc\u00f8d\u00e9 \u2713"}	dlq	\N	\N	<ts>	\N	{"Content-Type": "application/json"}	\N	\N	203.0.113.7	0	\N	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
  ⋮
  hookwise:user-sessions:[..] set expiring ["OhC8y2r430-aMBrUptIIh8vPavtwh3oxprczk6MAsCw"]
  hookwise:user-sessions:[..] set expiring ["MWhvYLqcs91atC1oyuaEJ46XxnwGJktwiuxtdjZf5BM"]
  ## queued jobs
- {"args": ["cfg-alpha-0000000000000000000000000000000000000000000000000001", {"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}, "[..]"], "kwargs": {"headers": {"Connection": "close", "Content-Length": "58", "Content-Type": "application/json", "Host": "127.0.0.1:[..]", "User-Agent": "hookwise-harness/1"}, "log_id": "[..]", "source_ip": "127.0.0.1"}, "task": "hookwise.process_webhook"}
+ {"args": ["cfg-alpha-0000000000000000000000000000000000000000000000000001", {"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}, "[..]"], "kwargs": {"headers": {"Accept": "*/*", "Content-Length": "58", "Content-Type": "application/json", "Host": "127.0.0.1:38773", "User-Agent": "hookwise-harness/1"}, "log_id": "[..]", "source_ip": "127.0.0.1"}, "task": "hookwise.process_webhook"}
```

### 202-new-form-anon

Arguments: `GET /endpoint/new`

at effects, line 16, column 237, char 1034: expected "….1\",\"headers\":{\"⟨H⟩ost\":\"127.0.0.1:", got "….1\",\"headers\":{\"⟨C⟩ontent-Type\":\"ap…"

effects:

```diff
  ⋮
  <uuid>	Charlie SOC	\N	cfg-charlie-0000000000000000000000000000000000000000000000000003	ACME	fernet(https://soc.example.com/hook)	$.score	5.0	\N	\N	True	<ts>	1	\N	hookwise	\N	$.severity	high	
  ## table customer_webhook_delivery
  ## table delivery_outbox
- <uuid>	<uuid>	hookwise.process_webhook	{"config_id":"cfg-alpha-0000000000000000000000000000000000000000000000000001","data":{"heartbeat":{"status":0},"monitor":{"name":"web-1"}},"request_id":"<uuid>","source_ip":"127.0.0.1","headers":{"Host":"127.0.0.1:[..]","Connection":"close","Content-Type":"application/json","User-Agent":"hookwise-harness/1","Content-Length":"58"},"log_id":"<uuid>"}	dispatched	1	\N	<ts>	<ts>
+ <uuid>	<uuid>	hookwise.process_webhook	{"config_id":"cfg-alpha-0000000000000000000000000000000000000000000000000001","data":{"heartbeat":{"status":0},"monitor":{"name":"web-1"}},"request_id":"<uuid>","source_ip":"127.0.0.1","headers":{"Content-Type":"application/json","User-Agent":"hookwise-harness/1","Accept":"*/*","Host":"127.0.0.1:38773","Content-Length":"58"},"log_id":"<uuid>"}	dispatched	1	\N	<ts>	<ts>
  ## table endpoint_tag
  <uuid>	db	<ts>
  <uuid>	prod	<ts>
  ⋮
  cfg-delta-000000000000000000000000000000000000000000000000000004	Delta archived	fernet(delta-bearer-token-0004)	\N	\N	\N	\N	\N	\N	\N	heartbeat.status	0	1	\N	\N	\N	\N	\N	\N	<ts>	\N	False	False	\N	\N	False	4	\N	False	True	False	OK	\N	\N	\N	\N	False	24	\N	\N	\N	60	True	5	1	300	False	<ts>	\N	60	\N	False	\N	\N	\N	True	True
  cfg-echo-0000000000000000000000000000000000000000000000000000005	Echo rotate	fernet(echo-bearer-token-0005)	\N	\N	\N	\N	\N	\N	\N	heartbeat.status	0	1	\N	\N	\N	\N	\N	\N	<ts>	\N	True	False	\N	\N	False	5	\N	False	True	False	OK	\N	\N	\N	\N	False	24	\N	\N	\N	60	True	5	1	300	False	\N	\N	60	\N	False	\N	\N	\N	True	True
  ## table webhook_log
- <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}	queued	\N	\N	<ts>	\N	{"Host": "127.0.0.1:[..]", "Connection": "close", "Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Content-Length": "58"}	\N	\N	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
- <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"rejected_body_sha256": "cb755fc252d5f15a58e660e781a8099fa5e0f3d84fba9d0f0356f6020a2cdf99", "rejected_body_bytes": 28, "preview": "{\"heartbeat\": {\"status\": 0}}", "preview_truncated": false}	failed	Missing Bearer Token	\N	<ts>	\N	{"Host": "127.0.0.1:[..]", "Connection": "close", "Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Content-Length": "28"}	\N	0.0	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	<ts>	\N	request_rejected	\N	\N	\N	\N	\N
+ <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}	queued	\N	\N	<ts>	\N	{"Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Accept": "*/*", "Host": "127.0.0.1:38773", "Content-Length": "58"}	\N	\N	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
+ <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"rejected_body_sha256": "cb755fc252d5f15a58e660e781a8099fa5e0f3d84fba9d0f0356f6020a2cdf99", "rejected_body_bytes": 28, "preview": "{\"heartbeat\": {\"status\": 0}}", "preview_truncated": false}	failed	Missing Bearer Token	\N	<ts>	\N	{"Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Accept": "*/*", "Host": "127.0.0.1:38773", "Content-Length": "28"}	\N	0.0	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	<ts>	\N	request_rejected	\N	\N	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	req-0000	{"heartbeat": {"status": 0}, "monitor": {"name": "web-0"}, "msg": "\u00dcn\u00efc\u00f8d\u00e9 \u2713"}	processed	\N	1000	<ts>	create	{"Content-Type": "application/json"}	\N	\N	203.0.113.7	0	\N	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	req-0001	{"heartbeat": {"status": 1}, "monitor": {"name": "web-1"}, "msg": "\u00dcn\u00efc\u00f8d\u00e9 \u2713"}	failed	\N	\N	<ts>	\N	{"Content-Type": "application/json"}	\N	\N	203.0.113.7	0	\N	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	req-0002	{"heartbeat": {"status": 0}, "monitor": {"name": "web-2"}, "msg": "\u00dcn\u00efc\u00f8d\u00e9 \u2713"}	dlq	\N	\N	<ts>	\N	{"Content-Type": "application/json"}	\N	\N	203.0.113.7	0	\N	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
  ⋮
  hookwise:user-sessions:[..] set expiring ["OhC8y2r430-aMBrUptIIh8vPavtwh3oxprczk6MAsCw"]
  hookwise:user-sessions:[..] set expiring ["MWhvYLqcs91atC1oyuaEJ46XxnwGJktwiuxtdjZf5BM"]
  ## queued jobs
- {"args": ["cfg-alpha-0000000000000000000000000000000000000000000000000001", {"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}, "[..]"], "kwargs": {"headers": {"Connection": "close", "Content-Length": "58", "Content-Type": "application/json", "Host": "127.0.0.1:[..]", "User-Agent": "hookwise-harness/1"}, "log_id": "[..]", "source_ip": "127.0.0.1"}, "task": "hookwise.process_webhook"}
+ {"args": ["cfg-alpha-0000000000000000000000000000000000000000000000000001", {"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}, "[..]"], "kwargs": {"headers": {"Accept": "*/*", "Content-Length": "58", "Content-Type": "application/json", "Host": "127.0.0.1:38773", "User-Agent": "hookwise-harness/1"}, "log_id": "[..]", "source_ip": "127.0.0.1"}, "task": "hookwise.process_webhook"}
```

### 203-edit-form-tags-connector

Arguments: `GET /endpoint/edit/cfg-charlie-0000000000000000000000000000000000000000000000000003`

at effects, line 16, column 237, char 1034: expected "….1\",\"headers\":{\"⟨H⟩ost\":\"127.0.0.1:", got "….1\",\"headers\":{\"⟨C⟩ontent-Type\":\"ap…"

effects:

```diff
  ⋮
  <uuid>	Charlie SOC	\N	cfg-charlie-0000000000000000000000000000000000000000000000000003	ACME	fernet(https://soc.example.com/hook)	$.score	5.0	\N	\N	True	<ts>	1	\N	hookwise	\N	$.severity	high	
  ## table customer_webhook_delivery
  ## table delivery_outbox
- <uuid>	<uuid>	hookwise.process_webhook	{"config_id":"cfg-alpha-0000000000000000000000000000000000000000000000000001","data":{"heartbeat":{"status":0},"monitor":{"name":"web-1"}},"request_id":"<uuid>","source_ip":"127.0.0.1","headers":{"Host":"127.0.0.1:[..]","Connection":"close","Content-Type":"application/json","User-Agent":"hookwise-harness/1","Content-Length":"58"},"log_id":"<uuid>"}	dispatched	1	\N	<ts>	<ts>
+ <uuid>	<uuid>	hookwise.process_webhook	{"config_id":"cfg-alpha-0000000000000000000000000000000000000000000000000001","data":{"heartbeat":{"status":0},"monitor":{"name":"web-1"}},"request_id":"<uuid>","source_ip":"127.0.0.1","headers":{"Content-Type":"application/json","User-Agent":"hookwise-harness/1","Accept":"*/*","Host":"127.0.0.1:38773","Content-Length":"58"},"log_id":"<uuid>"}	dispatched	1	\N	<ts>	<ts>
  ## table endpoint_tag
  <uuid>	db	<ts>
  <uuid>	prod	<ts>
  ⋮
  cfg-delta-000000000000000000000000000000000000000000000000000004	Delta archived	fernet(delta-bearer-token-0004)	\N	\N	\N	\N	\N	\N	\N	heartbeat.status	0	1	\N	\N	\N	\N	\N	\N	<ts>	\N	False	False	\N	\N	False	4	\N	False	True	False	OK	\N	\N	\N	\N	False	24	\N	\N	\N	60	True	5	1	300	False	<ts>	\N	60	\N	False	\N	\N	\N	True	True
  cfg-echo-0000000000000000000000000000000000000000000000000000005	Echo rotate	fernet(echo-bearer-token-0005)	\N	\N	\N	\N	\N	\N	\N	heartbeat.status	0	1	\N	\N	\N	\N	\N	\N	<ts>	\N	True	False	\N	\N	False	5	\N	False	True	False	OK	\N	\N	\N	\N	False	24	\N	\N	\N	60	True	5	1	300	False	\N	\N	60	\N	False	\N	\N	\N	True	True
  ## table webhook_log
- <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}	queued	\N	\N	<ts>	\N	{"Host": "127.0.0.1:[..]", "Connection": "close", "Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Content-Length": "58"}	\N	\N	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
- <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"rejected_body_sha256": "cb755fc252d5f15a58e660e781a8099fa5e0f3d84fba9d0f0356f6020a2cdf99", "rejected_body_bytes": 28, "preview": "{\"heartbeat\": {\"status\": 0}}", "preview_truncated": false}	failed	Missing Bearer Token	\N	<ts>	\N	{"Host": "127.0.0.1:[..]", "Connection": "close", "Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Content-Length": "28"}	\N	0.0	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	<ts>	\N	request_rejected	\N	\N	\N	\N	\N
+ <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}	queued	\N	\N	<ts>	\N	{"Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Accept": "*/*", "Host": "127.0.0.1:38773", "Content-Length": "58"}	\N	\N	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
+ <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"rejected_body_sha256": "cb755fc252d5f15a58e660e781a8099fa5e0f3d84fba9d0f0356f6020a2cdf99", "rejected_body_bytes": 28, "preview": "{\"heartbeat\": {\"status\": 0}}", "preview_truncated": false}	failed	Missing Bearer Token	\N	<ts>	\N	{"Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Accept": "*/*", "Host": "127.0.0.1:38773", "Content-Length": "28"}	\N	0.0	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	<ts>	\N	request_rejected	\N	\N	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	req-0000	{"heartbeat": {"status": 0}, "monitor": {"name": "web-0"}, "msg": "\u00dcn\u00efc\u00f8d\u00e9 \u2713"}	processed	\N	1000	<ts>	create	{"Content-Type": "application/json"}	\N	\N	203.0.113.7	0	\N	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	req-0001	{"heartbeat": {"status": 1}, "monitor": {"name": "web-1"}, "msg": "\u00dcn\u00efc\u00f8d\u00e9 \u2713"}	failed	\N	\N	<ts>	\N	{"Content-Type": "application/json"}	\N	\N	203.0.113.7	0	\N	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	req-0002	{"heartbeat": {"status": 0}, "monitor": {"name": "web-2"}, "msg": "\u00dcn\u00efc\u00f8d\u00e9 \u2713"}	dlq	\N	\N	<ts>	\N	{"Content-Type": "application/json"}	\N	\N	203.0.113.7	0	\N	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
  ⋮
  hookwise:user-sessions:[..] set expiring ["OhC8y2r430-aMBrUptIIh8vPavtwh3oxprczk6MAsCw"]
  hookwise:user-sessions:[..] set expiring ["MWhvYLqcs91atC1oyuaEJ46XxnwGJktwiuxtdjZf5BM"]
  ## queued jobs
- {"args": ["cfg-alpha-0000000000000000000000000000000000000000000000000001", {"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}, "[..]"], "kwargs": {"headers": {"Connection": "close", "Content-Length": "58", "Content-Type": "application/json", "Host": "127.0.0.1:[..]", "User-Agent": "hookwise-harness/1"}, "log_id": "[..]", "source_ip": "127.0.0.1"}, "task": "hookwise.process_webhook"}
+ {"args": ["cfg-alpha-0000000000000000000000000000000000000000000000000001", {"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}, "[..]"], "kwargs": {"headers": {"Accept": "*/*", "Content-Length": "58", "Content-Type": "application/json", "Host": "127.0.0.1:38773", "User-Agent": "hookwise-harness/1"}, "log_id": "[..]", "source_ip": "127.0.0.1"}, "task": "hookwise.process_webhook"}
```

### 204-edit-form-missing

Arguments: `GET /endpoint/edit/cfg-missing`

at effects, line 16, column 237, char 1034: expected "….1\",\"headers\":{\"⟨H⟩ost\":\"127.0.0.1:", got "….1\",\"headers\":{\"⟨C⟩ontent-Type\":\"ap…"

effects:

```diff
  ⋮
  <uuid>	Charlie SOC	\N	cfg-charlie-0000000000000000000000000000000000000000000000000003	ACME	fernet(https://soc.example.com/hook)	$.score	5.0	\N	\N	True	<ts>	1	\N	hookwise	\N	$.severity	high	
  ## table customer_webhook_delivery
  ## table delivery_outbox
- <uuid>	<uuid>	hookwise.process_webhook	{"config_id":"cfg-alpha-0000000000000000000000000000000000000000000000000001","data":{"heartbeat":{"status":0},"monitor":{"name":"web-1"}},"request_id":"<uuid>","source_ip":"127.0.0.1","headers":{"Host":"127.0.0.1:[..]","Connection":"close","Content-Type":"application/json","User-Agent":"hookwise-harness/1","Content-Length":"58"},"log_id":"<uuid>"}	dispatched	1	\N	<ts>	<ts>
+ <uuid>	<uuid>	hookwise.process_webhook	{"config_id":"cfg-alpha-0000000000000000000000000000000000000000000000000001","data":{"heartbeat":{"status":0},"monitor":{"name":"web-1"}},"request_id":"<uuid>","source_ip":"127.0.0.1","headers":{"Content-Type":"application/json","User-Agent":"hookwise-harness/1","Accept":"*/*","Host":"127.0.0.1:38773","Content-Length":"58"},"log_id":"<uuid>"}	dispatched	1	\N	<ts>	<ts>
  ## table endpoint_tag
  <uuid>	db	<ts>
  <uuid>	prod	<ts>
  ⋮
  cfg-delta-000000000000000000000000000000000000000000000000000004	Delta archived	fernet(delta-bearer-token-0004)	\N	\N	\N	\N	\N	\N	\N	heartbeat.status	0	1	\N	\N	\N	\N	\N	\N	<ts>	\N	False	False	\N	\N	False	4	\N	False	True	False	OK	\N	\N	\N	\N	False	24	\N	\N	\N	60	True	5	1	300	False	<ts>	\N	60	\N	False	\N	\N	\N	True	True
  cfg-echo-0000000000000000000000000000000000000000000000000000005	Echo rotate	fernet(echo-bearer-token-0005)	\N	\N	\N	\N	\N	\N	\N	heartbeat.status	0	1	\N	\N	\N	\N	\N	\N	<ts>	\N	True	False	\N	\N	False	5	\N	False	True	False	OK	\N	\N	\N	\N	False	24	\N	\N	\N	60	True	5	1	300	False	\N	\N	60	\N	False	\N	\N	\N	True	True
  ## table webhook_log
- <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}	queued	\N	\N	<ts>	\N	{"Host": "127.0.0.1:[..]", "Connection": "close", "Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Content-Length": "58"}	\N	\N	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
- <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"rejected_body_sha256": "cb755fc252d5f15a58e660e781a8099fa5e0f3d84fba9d0f0356f6020a2cdf99", "rejected_body_bytes": 28, "preview": "{\"heartbeat\": {\"status\": 0}}", "preview_truncated": false}	failed	Missing Bearer Token	\N	<ts>	\N	{"Host": "127.0.0.1:[..]", "Connection": "close", "Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Content-Length": "28"}	\N	0.0	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	<ts>	\N	request_rejected	\N	\N	\N	\N	\N
+ <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}	queued	\N	\N	<ts>	\N	{"Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Accept": "*/*", "Host": "127.0.0.1:38773", "Content-Length": "58"}	\N	\N	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
+ <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"rejected_body_sha256": "cb755fc252d5f15a58e660e781a8099fa5e0f3d84fba9d0f0356f6020a2cdf99", "rejected_body_bytes": 28, "preview": "{\"heartbeat\": {\"status\": 0}}", "preview_truncated": false}	failed	Missing Bearer Token	\N	<ts>	\N	{"Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Accept": "*/*", "Host": "127.0.0.1:38773", "Content-Length": "28"}	\N	0.0	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	<ts>	\N	request_rejected	\N	\N	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	req-0000	{"heartbeat": {"status": 0}, "monitor": {"name": "web-0"}, "msg": "\u00dcn\u00efc\u00f8d\u00e9 \u2713"}	processed	\N	1000	<ts>	create	{"Content-Type": "application/json"}	\N	\N	203.0.113.7	0	\N	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	req-0001	{"heartbeat": {"status": 1}, "monitor": {"name": "web-1"}, "msg": "\u00dcn\u00efc\u00f8d\u00e9 \u2713"}	failed	\N	\N	<ts>	\N	{"Content-Type": "application/json"}	\N	\N	203.0.113.7	0	\N	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	req-0002	{"heartbeat": {"status": 0}, "monitor": {"name": "web-2"}, "msg": "\u00dcn\u00efc\u00f8d\u00e9 \u2713"}	dlq	\N	\N	<ts>	\N	{"Content-Type": "application/json"}	\N	\N	203.0.113.7	0	\N	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
  ⋮
  hookwise:user-sessions:[..] set expiring ["OhC8y2r430-aMBrUptIIh8vPavtwh3oxprczk6MAsCw"]
  hookwise:user-sessions:[..] set expiring ["MWhvYLqcs91atC1oyuaEJ46XxnwGJktwiuxtdjZf5BM"]
  ## queued jobs
- {"args": ["cfg-alpha-0000000000000000000000000000000000000000000000000001", {"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}, "[..]"], "kwargs": {"headers": {"Connection": "close", "Content-Length": "58", "Content-Type": "application/json", "Host": "127.0.0.1:[..]", "User-Agent": "hookwise-harness/1"}, "log_id": "[..]", "source_ip": "127.0.0.1"}, "task": "hookwise.process_webhook"}
+ {"args": ["cfg-alpha-0000000000000000000000000000000000000000000000000001", {"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}, "[..]"], "kwargs": {"headers": {"Accept": "*/*", "Content-Length": "58", "Content-Type": "application/json", "Host": "127.0.0.1:38773", "User-Agent": "hookwise-harness/1"}, "log_id": "[..]", "source_ip": "127.0.0.1"}, "task": "hookwise.process_webhook"}
```

### 205-edit-form-operator

Arguments: `GET /endpoint/edit/cfg-alpha-0000000000000000000000000000000000000000000000000001`

at effects, line 16, column 237, char 1034: expected "….1\",\"headers\":{\"⟨H⟩ost\":\"127.0.0.1:", got "….1\",\"headers\":{\"⟨C⟩ontent-Type\":\"ap…"

effects:

```diff
  ⋮
  <uuid>	Charlie SOC	\N	cfg-charlie-0000000000000000000000000000000000000000000000000003	ACME	fernet(https://soc.example.com/hook)	$.score	5.0	\N	\N	True	<ts>	1	\N	hookwise	\N	$.severity	high	
  ## table customer_webhook_delivery
  ## table delivery_outbox
- <uuid>	<uuid>	hookwise.process_webhook	{"config_id":"cfg-alpha-0000000000000000000000000000000000000000000000000001","data":{"heartbeat":{"status":0},"monitor":{"name":"web-1"}},"request_id":"<uuid>","source_ip":"127.0.0.1","headers":{"Host":"127.0.0.1:[..]","Connection":"close","Content-Type":"application/json","User-Agent":"hookwise-harness/1","Content-Length":"58"},"log_id":"<uuid>"}	dispatched	1	\N	<ts>	<ts>
+ <uuid>	<uuid>	hookwise.process_webhook	{"config_id":"cfg-alpha-0000000000000000000000000000000000000000000000000001","data":{"heartbeat":{"status":0},"monitor":{"name":"web-1"}},"request_id":"<uuid>","source_ip":"127.0.0.1","headers":{"Content-Type":"application/json","User-Agent":"hookwise-harness/1","Accept":"*/*","Host":"127.0.0.1:38773","Content-Length":"58"},"log_id":"<uuid>"}	dispatched	1	\N	<ts>	<ts>
  ## table endpoint_tag
  <uuid>	db	<ts>
  <uuid>	prod	<ts>
  ⋮
  cfg-delta-000000000000000000000000000000000000000000000000000004	Delta archived	fernet(delta-bearer-token-0004)	\N	\N	\N	\N	\N	\N	\N	heartbeat.status	0	1	\N	\N	\N	\N	\N	\N	<ts>	\N	False	False	\N	\N	False	4	\N	False	True	False	OK	\N	\N	\N	\N	False	24	\N	\N	\N	60	True	5	1	300	False	<ts>	\N	60	\N	False	\N	\N	\N	True	True
  cfg-echo-0000000000000000000000000000000000000000000000000000005	Echo rotate	fernet(echo-bearer-token-0005)	\N	\N	\N	\N	\N	\N	\N	heartbeat.status	0	1	\N	\N	\N	\N	\N	\N	<ts>	\N	True	False	\N	\N	False	5	\N	False	True	False	OK	\N	\N	\N	\N	False	24	\N	\N	\N	60	True	5	1	300	False	\N	\N	60	\N	False	\N	\N	\N	True	True
  ## table webhook_log
- <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}	queued	\N	\N	<ts>	\N	{"Host": "127.0.0.1:[..]", "Connection": "close", "Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Content-Length": "58"}	\N	\N	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
- <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"rejected_body_sha256": "cb755fc252d5f15a58e660e781a8099fa5e0f3d84fba9d0f0356f6020a2cdf99", "rejected_body_bytes": 28, "preview": "{\"heartbeat\": {\"status\": 0}}", "preview_truncated": false}	failed	Missing Bearer Token	\N	<ts>	\N	{"Host": "127.0.0.1:[..]", "Connection": "close", "Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Content-Length": "28"}	\N	0.0	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	<ts>	\N	request_rejected	\N	\N	\N	\N	\N
+ <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}	queued	\N	\N	<ts>	\N	{"Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Accept": "*/*", "Host": "127.0.0.1:38773", "Content-Length": "58"}	\N	\N	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
+ <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"rejected_body_sha256": "cb755fc252d5f15a58e660e781a8099fa5e0f3d84fba9d0f0356f6020a2cdf99", "rejected_body_bytes": 28, "preview": "{\"heartbeat\": {\"status\": 0}}", "preview_truncated": false}	failed	Missing Bearer Token	\N	<ts>	\N	{"Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Accept": "*/*", "Host": "127.0.0.1:38773", "Content-Length": "28"}	\N	0.0	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	<ts>	\N	request_rejected	\N	\N	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	req-0000	{"heartbeat": {"status": 0}, "monitor": {"name": "web-0"}, "msg": "\u00dcn\u00efc\u00f8d\u00e9 \u2713"}	processed	\N	1000	<ts>	create	{"Content-Type": "application/json"}	\N	\N	203.0.113.7	0	\N	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	req-0001	{"heartbeat": {"status": 1}, "monitor": {"name": "web-1"}, "msg": "\u00dcn\u00efc\u00f8d\u00e9 \u2713"}	failed	\N	\N	<ts>	\N	{"Content-Type": "application/json"}	\N	\N	203.0.113.7	0	\N	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	req-0002	{"heartbeat": {"status": 0}, "monitor": {"name": "web-2"}, "msg": "\u00dcn\u00efc\u00f8d\u00e9 \u2713"}	dlq	\N	\N	<ts>	\N	{"Content-Type": "application/json"}	\N	\N	203.0.113.7	0	\N	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
  ⋮
  hookwise:user-sessions:[..] set expiring ["OhC8y2r430-aMBrUptIIh8vPavtwh3oxprczk6MAsCw"]
  hookwise:user-sessions:[..] set expiring ["MWhvYLqcs91atC1oyuaEJ46XxnwGJktwiuxtdjZf5BM"]
  ## queued jobs
- {"args": ["cfg-alpha-0000000000000000000000000000000000000000000000000001", {"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}, "[..]"], "kwargs": {"headers": {"Connection": "close", "Content-Length": "58", "Content-Type": "application/json", "Host": "127.0.0.1:[..]", "User-Agent": "hookwise-harness/1"}, "log_id": "[..]", "source_ip": "127.0.0.1"}, "task": "hookwise.process_webhook"}
+ {"args": ["cfg-alpha-0000000000000000000000000000000000000000000000000001", {"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}, "[..]"], "kwargs": {"headers": {"Accept": "*/*", "Content-Length": "58", "Content-Type": "application/json", "Host": "127.0.0.1:38773", "User-Agent": "hookwise-harness/1"}, "log_id": "[..]", "source_ip": "127.0.0.1"}, "task": "hookwise.process_webhook"}
```

### 206-new-no-auth

Arguments: `POST /endpoint/new`

at effects, line 16, column 237, char 1034: expected "….1\",\"headers\":{\"⟨H⟩ost\":\"127.0.0.1:", got "….1\",\"headers\":{\"⟨C⟩ontent-Type\":\"ap…"

effects:

```diff
  ⋮
  <uuid>	Charlie SOC	\N	cfg-charlie-0000000000000000000000000000000000000000000000000003	ACME	fernet(https://soc.example.com/hook)	$.score	5.0	\N	\N	True	<ts>	1	\N	hookwise	\N	$.severity	high	
  ## table customer_webhook_delivery
  ## table delivery_outbox
- <uuid>	<uuid>	hookwise.process_webhook	{"config_id":"cfg-alpha-0000000000000000000000000000000000000000000000000001","data":{"heartbeat":{"status":0},"monitor":{"name":"web-1"}},"request_id":"<uuid>","source_ip":"127.0.0.1","headers":{"Host":"127.0.0.1:[..]","Connection":"close","Content-Type":"application/json","User-Agent":"hookwise-harness/1","Content-Length":"58"},"log_id":"<uuid>"}	dispatched	1	\N	<ts>	<ts>
+ <uuid>	<uuid>	hookwise.process_webhook	{"config_id":"cfg-alpha-0000000000000000000000000000000000000000000000000001","data":{"heartbeat":{"status":0},"monitor":{"name":"web-1"}},"request_id":"<uuid>","source_ip":"127.0.0.1","headers":{"Content-Type":"application/json","User-Agent":"hookwise-harness/1","Accept":"*/*","Host":"127.0.0.1:38773","Content-Length":"58"},"log_id":"<uuid>"}	dispatched	1	\N	<ts>	<ts>
  ## table endpoint_tag
  <uuid>	db	<ts>
  <uuid>	prod	<ts>
  ⋮
  cfg-delta-000000000000000000000000000000000000000000000000000004	Delta archived	fernet(delta-bearer-token-0004)	\N	\N	\N	\N	\N	\N	\N	heartbeat.status	0	1	\N	\N	\N	\N	\N	\N	<ts>	\N	False	False	\N	\N	False	4	\N	False	True	False	OK	\N	\N	\N	\N	False	24	\N	\N	\N	60	True	5	1	300	False	<ts>	\N	60	\N	False	\N	\N	\N	True	True
  cfg-echo-0000000000000000000000000000000000000000000000000000005	Echo rotate	fernet(echo-bearer-token-0005)	\N	\N	\N	\N	\N	\N	\N	heartbeat.status	0	1	\N	\N	\N	\N	\N	\N	<ts>	\N	True	False	\N	\N	False	5	\N	False	True	False	OK	\N	\N	\N	\N	False	24	\N	\N	\N	60	True	5	1	300	False	\N	\N	60	\N	False	\N	\N	\N	True	True
  ## table webhook_log
- <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}	queued	\N	\N	<ts>	\N	{"Host": "127.0.0.1:[..]", "Connection": "close", "Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Content-Length": "58"}	\N	\N	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
- <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"rejected_body_sha256": "cb755fc252d5f15a58e660e781a8099fa5e0f3d84fba9d0f0356f6020a2cdf99", "rejected_body_bytes": 28, "preview": "{\"heartbeat\": {\"status\": 0}}", "preview_truncated": false}	failed	Missing Bearer Token	\N	<ts>	\N	{"Host": "127.0.0.1:[..]", "Connection": "close", "Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Content-Length": "28"}	\N	0.0	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	<ts>	\N	request_rejected	\N	\N	\N	\N	\N
+ <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}	queued	\N	\N	<ts>	\N	{"Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Accept": "*/*", "Host": "127.0.0.1:38773", "Content-Length": "58"}	\N	\N	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
+ <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"rejected_body_sha256": "cb755fc252d5f15a58e660e781a8099fa5e0f3d84fba9d0f0356f6020a2cdf99", "rejected_body_bytes": 28, "preview": "{\"heartbeat\": {\"status\": 0}}", "preview_truncated": false}	failed	Missing Bearer Token	\N	<ts>	\N	{"Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Accept": "*/*", "Host": "127.0.0.1:38773", "Content-Length": "28"}	\N	0.0	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	<ts>	\N	request_rejected	\N	\N	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	req-0000	{"heartbeat": {"status": 0}, "monitor": {"name": "web-0"}, "msg": "\u00dcn\u00efc\u00f8d\u00e9 \u2713"}	processed	\N	1000	<ts>	create	{"Content-Type": "application/json"}	\N	\N	203.0.113.7	0	\N	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	req-0001	{"heartbeat": {"status": 1}, "monitor": {"name": "web-1"}, "msg": "\u00dcn\u00efc\u00f8d\u00e9 \u2713"}	failed	\N	\N	<ts>	\N	{"Content-Type": "application/json"}	\N	\N	203.0.113.7	0	\N	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	req-0002	{"heartbeat": {"status": 0}, "monitor": {"name": "web-2"}, "msg": "\u00dcn\u00efc\u00f8d\u00e9 \u2713"}	dlq	\N	\N	<ts>	\N	{"Content-Type": "application/json"}	\N	\N	203.0.113.7	0	\N	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
  ⋮
  hookwise:user-sessions:[..] set expiring ["OhC8y2r430-aMBrUptIIh8vPavtwh3oxprczk6MAsCw"]
  hookwise:user-sessions:[..] set expiring ["MWhvYLqcs91atC1oyuaEJ46XxnwGJktwiuxtdjZf5BM"]
  ## queued jobs
- {"args": ["cfg-alpha-0000000000000000000000000000000000000000000000000001", {"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}, "[..]"], "kwargs": {"headers": {"Connection": "close", "Content-Length": "58", "Content-Type": "application/json", "Host": "127.0.0.1:[..]", "User-Agent": "hookwise-harness/1"}, "log_id": "[..]", "source_ip": "127.0.0.1"}, "task": "hookwise.process_webhook"}
+ {"args": ["cfg-alpha-0000000000000000000000000000000000000000000000000001", {"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}, "[..]"], "kwargs": {"headers": {"Accept": "*/*", "Content-Length": "58", "Content-Type": "application/json", "Host": "127.0.0.1:38773", "User-Agent": "hookwise-harness/1"}, "log_id": "[..]", "source_ip": "127.0.0.1"}, "task": "hookwise.process_webhook"}
```

### 207-new-stale-no-company

Arguments: `POST /endpoint/new`

at effects, line 16, column 237, char 1034: expected "….1\",\"headers\":{\"⟨H⟩ost\":\"127.0.0.1:", got "….1\",\"headers\":{\"⟨C⟩ontent-Type\":\"ap…"

effects:

```diff
  ⋮
  <uuid>	Charlie SOC	\N	cfg-charlie-0000000000000000000000000000000000000000000000000003	ACME	fernet(https://soc.example.com/hook)	$.score	5.0	\N	\N	True	<ts>	1	\N	hookwise	\N	$.severity	high	
  ## table customer_webhook_delivery
  ## table delivery_outbox
- <uuid>	<uuid>	hookwise.process_webhook	{"config_id":"cfg-alpha-0000000000000000000000000000000000000000000000000001","data":{"heartbeat":{"status":0},"monitor":{"name":"web-1"}},"request_id":"<uuid>","source_ip":"127.0.0.1","headers":{"Host":"127.0.0.1:[..]","Connection":"close","Content-Type":"application/json","User-Agent":"hookwise-harness/1","Content-Length":"58"},"log_id":"<uuid>"}	dispatched	1	\N	<ts>	<ts>
+ <uuid>	<uuid>	hookwise.process_webhook	{"config_id":"cfg-alpha-0000000000000000000000000000000000000000000000000001","data":{"heartbeat":{"status":0},"monitor":{"name":"web-1"}},"request_id":"<uuid>","source_ip":"127.0.0.1","headers":{"Content-Type":"application/json","User-Agent":"hookwise-harness/1","Accept":"*/*","Host":"127.0.0.1:38773","Content-Length":"58"},"log_id":"<uuid>"}	dispatched	1	\N	<ts>	<ts>
  ## table endpoint_tag
  <uuid>	db	<ts>
  <uuid>	prod	<ts>
  ⋮
  cfg-delta-000000000000000000000000000000000000000000000000000004	Delta archived	fernet(delta-bearer-token-0004)	\N	\N	\N	\N	\N	\N	\N	heartbeat.status	0	1	\N	\N	\N	\N	\N	\N	<ts>	\N	False	False	\N	\N	False	4	\N	False	True	False	OK	\N	\N	\N	\N	False	24	\N	\N	\N	60	True	5	1	300	False	<ts>	\N	60	\N	False	\N	\N	\N	True	True
  cfg-echo-0000000000000000000000000000000000000000000000000000005	Echo rotate	fernet(echo-bearer-token-0005)	\N	\N	\N	\N	\N	\N	\N	heartbeat.status	0	1	\N	\N	\N	\N	\N	\N	<ts>	\N	True	False	\N	\N	False	5	\N	False	True	False	OK	\N	\N	\N	\N	False	24	\N	\N	\N	60	True	5	1	300	False	\N	\N	60	\N	False	\N	\N	\N	True	True
  ## table webhook_log
- <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}	queued	\N	\N	<ts>	\N	{"Host": "127.0.0.1:[..]", "Connection": "close", "Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Content-Length": "58"}	\N	\N	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
- <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"rejected_body_sha256": "cb755fc252d5f15a58e660e781a8099fa5e0f3d84fba9d0f0356f6020a2cdf99", "rejected_body_bytes": 28, "preview": "{\"heartbeat\": {\"status\": 0}}", "preview_truncated": false}	failed	Missing Bearer Token	\N	<ts>	\N	{"Host": "127.0.0.1:[..]", "Connection": "close", "Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Content-Length": "28"}	\N	0.0	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	<ts>	\N	request_rejected	\N	\N	\N	\N	\N
+ <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}	queued	\N	\N	<ts>	\N	{"Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Accept": "*/*", "Host": "127.0.0.1:38773", "Content-Length": "58"}	\N	\N	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
+ <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"rejected_body_sha256": "cb755fc252d5f15a58e660e781a8099fa5e0f3d84fba9d0f0356f6020a2cdf99", "rejected_body_bytes": 28, "preview": "{\"heartbeat\": {\"status\": 0}}", "preview_truncated": false}	failed	Missing Bearer Token	\N	<ts>	\N	{"Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Accept": "*/*", "Host": "127.0.0.1:38773", "Content-Length": "28"}	\N	0.0	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	<ts>	\N	request_rejected	\N	\N	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	req-0000	{"heartbeat": {"status": 0}, "monitor": {"name": "web-0"}, "msg": "\u00dcn\u00efc\u00f8d\u00e9 \u2713"}	processed	\N	1000	<ts>	create	{"Content-Type": "application/json"}	\N	\N	203.0.113.7	0	\N	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	req-0001	{"heartbeat": {"status": 1}, "monitor": {"name": "web-1"}, "msg": "\u00dcn\u00efc\u00f8d\u00e9 \u2713"}	failed	\N	\N	<ts>	\N	{"Content-Type": "application/json"}	\N	\N	203.0.113.7	0	\N	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	req-0002	{"heartbeat": {"status": 0}, "monitor": {"name": "web-2"}, "msg": "\u00dcn\u00efc\u00f8d\u00e9 \u2713"}	dlq	\N	\N	<ts>	\N	{"Content-Type": "application/json"}	\N	\N	203.0.113.7	0	\N	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
  ⋮
  hookwise:user-sessions:[..] set expiring ["OhC8y2r430-aMBrUptIIh8vPavtwh3oxprczk6MAsCw"]
  hookwise:user-sessions:[..] set expiring ["MWhvYLqcs91atC1oyuaEJ46XxnwGJktwiuxtdjZf5BM"]
  ## queued jobs
- {"args": ["cfg-alpha-0000000000000000000000000000000000000000000000000001", {"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}, "[..]"], "kwargs": {"headers": {"Connection": "close", "Content-Length": "58", "Content-Type": "application/json", "Host": "127.0.0.1:[..]", "User-Agent": "hookwise-harness/1"}, "log_id": "[..]", "source_ip": "127.0.0.1"}, "task": "hookwise.process_webhook"}
+ {"args": ["cfg-alpha-0000000000000000000000000000000000000000000000000001", {"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}, "[..]"], "kwargs": {"headers": {"Accept": "*/*", "Content-Length": "58", "Content-Type": "application/json", "Host": "127.0.0.1:38773", "User-Agent": "hookwise-harness/1"}, "log_id": "[..]", "source_ip": "127.0.0.1"}, "task": "hookwise.process_webhook"}
```

### 208-new-stale-placeholder

Arguments: `POST /endpoint/new`

at effects, line 16, column 237, char 1034: expected "….1\",\"headers\":{\"⟨H⟩ost\":\"127.0.0.1:", got "….1\",\"headers\":{\"⟨C⟩ontent-Type\":\"ap…"

effects:

```diff
  ⋮
  <uuid>	Charlie SOC	\N	cfg-charlie-0000000000000000000000000000000000000000000000000003	ACME	fernet(https://soc.example.com/hook)	$.score	5.0	\N	\N	True	<ts>	1	\N	hookwise	\N	$.severity	high	
  ## table customer_webhook_delivery
  ## table delivery_outbox
- <uuid>	<uuid>	hookwise.process_webhook	{"config_id":"cfg-alpha-0000000000000000000000000000000000000000000000000001","data":{"heartbeat":{"status":0},"monitor":{"name":"web-1"}},"request_id":"<uuid>","source_ip":"127.0.0.1","headers":{"Host":"127.0.0.1:[..]","Connection":"close","Content-Type":"application/json","User-Agent":"hookwise-harness/1","Content-Length":"58"},"log_id":"<uuid>"}	dispatched	1	\N	<ts>	<ts>
+ <uuid>	<uuid>	hookwise.process_webhook	{"config_id":"cfg-alpha-0000000000000000000000000000000000000000000000000001","data":{"heartbeat":{"status":0},"monitor":{"name":"web-1"}},"request_id":"<uuid>","source_ip":"127.0.0.1","headers":{"Content-Type":"application/json","User-Agent":"hookwise-harness/1","Accept":"*/*","Host":"127.0.0.1:38773","Content-Length":"58"},"log_id":"<uuid>"}	dispatched	1	\N	<ts>	<ts>
  ## table endpoint_tag
  <uuid>	db	<ts>
  <uuid>	prod	<ts>
  ⋮
  cfg-delta-000000000000000000000000000000000000000000000000000004	Delta archived	fernet(delta-bearer-token-0004)	\N	\N	\N	\N	\N	\N	\N	heartbeat.status	0	1	\N	\N	\N	\N	\N	\N	<ts>	\N	False	False	\N	\N	False	4	\N	False	True	False	OK	\N	\N	\N	\N	False	24	\N	\N	\N	60	True	5	1	300	False	<ts>	\N	60	\N	False	\N	\N	\N	True	True
  cfg-echo-0000000000000000000000000000000000000000000000000000005	Echo rotate	fernet(echo-bearer-token-0005)	\N	\N	\N	\N	\N	\N	\N	heartbeat.status	0	1	\N	\N	\N	\N	\N	\N	<ts>	\N	True	False	\N	\N	False	5	\N	False	True	False	OK	\N	\N	\N	\N	False	24	\N	\N	\N	60	True	5	1	300	False	\N	\N	60	\N	False	\N	\N	\N	True	True
  ## table webhook_log
- <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}	queued	\N	\N	<ts>	\N	{"Host": "127.0.0.1:[..]", "Connection": "close", "Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Content-Length": "58"}	\N	\N	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
- <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"rejected_body_sha256": "cb755fc252d5f15a58e660e781a8099fa5e0f3d84fba9d0f0356f6020a2cdf99", "rejected_body_bytes": 28, "preview": "{\"heartbeat\": {\"status\": 0}}", "preview_truncated": false}	failed	Missing Bearer Token	\N	<ts>	\N	{"Host": "127.0.0.1:[..]", "Connection": "close", "Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Content-Length": "28"}	\N	0.0	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	<ts>	\N	request_rejected	\N	\N	\N	\N	\N
+ <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}	queued	\N	\N	<ts>	\N	{"Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Accept": "*/*", "Host": "127.0.0.1:38773", "Content-Length": "58"}	\N	\N	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
+ <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"rejected_body_sha256": "cb755fc252d5f15a58e660e781a8099fa5e0f3d84fba9d0f0356f6020a2cdf99", "rejected_body_bytes": 28, "preview": "{\"heartbeat\": {\"status\": 0}}", "preview_truncated": false}	failed	Missing Bearer Token	\N	<ts>	\N	{"Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Accept": "*/*", "Host": "127.0.0.1:38773", "Content-Length": "28"}	\N	0.0	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	<ts>	\N	request_rejected	\N	\N	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	req-0000	{"heartbeat": {"status": 0}, "monitor": {"name": "web-0"}, "msg": "\u00dcn\u00efc\u00f8d\u00e9 \u2713"}	processed	\N	1000	<ts>	create	{"Content-Type": "application/json"}	\N	\N	203.0.113.7	0	\N	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	req-0001	{"heartbeat": {"status": 1}, "monitor": {"name": "web-1"}, "msg": "\u00dcn\u00efc\u00f8d\u00e9 \u2713"}	failed	\N	\N	<ts>	\N	{"Content-Type": "application/json"}	\N	\N	203.0.113.7	0	\N	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	req-0002	{"heartbeat": {"status": 0}, "monitor": {"name": "web-2"}, "msg": "\u00dcn\u00efc\u00f8d\u00e9 \u2713"}	dlq	\N	\N	<ts>	\N	{"Content-Type": "application/json"}	\N	\N	203.0.113.7	0	\N	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
  ⋮
  hookwise:user-sessions:[..] set expiring ["OhC8y2r430-aMBrUptIIh8vPavtwh3oxprczk6MAsCw"]
  hookwise:user-sessions:[..] set expiring ["MWhvYLqcs91atC1oyuaEJ46XxnwGJktwiuxtdjZf5BM"]
  ## queued jobs
- {"args": ["cfg-alpha-0000000000000000000000000000000000000000000000000001", {"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}, "[..]"], "kwargs": {"headers": {"Connection": "close", "Content-Length": "58", "Content-Type": "application/json", "Host": "127.0.0.1:[..]", "User-Agent": "hookwise-harness/1"}, "log_id": "[..]", "source_ip": "127.0.0.1"}, "task": "hookwise.process_webhook"}
+ {"args": ["cfg-alpha-0000000000000000000000000000000000000000000000000001", {"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}, "[..]"], "kwargs": {"headers": {"Accept": "*/*", "Content-Length": "58", "Content-Type": "application/json", "Host": "127.0.0.1:38773", "User-Agent": "hookwise-harness/1"}, "log_id": "[..]", "source_ip": "127.0.0.1"}, "task": "hookwise.process_webhook"}
```

### 209-new-bad-tags

Arguments: `POST /endpoint/new`

at effects, line 16, column 237, char 1034: expected "….1\",\"headers\":{\"⟨H⟩ost\":\"127.0.0.1:", got "….1\",\"headers\":{\"⟨C⟩ontent-Type\":\"ap…"

effects:

```diff
  ⋮
  <uuid>	Charlie SOC	\N	cfg-charlie-0000000000000000000000000000000000000000000000000003	ACME	fernet(https://soc.example.com/hook)	$.score	5.0	\N	\N	True	<ts>	1	\N	hookwise	\N	$.severity	high	
  ## table customer_webhook_delivery
  ## table delivery_outbox
- <uuid>	<uuid>	hookwise.process_webhook	{"config_id":"cfg-alpha-0000000000000000000000000000000000000000000000000001","data":{"heartbeat":{"status":0},"monitor":{"name":"web-1"}},"request_id":"<uuid>","source_ip":"127.0.0.1","headers":{"Host":"127.0.0.1:[..]","Connection":"close","Content-Type":"application/json","User-Agent":"hookwise-harness/1","Content-Length":"58"},"log_id":"<uuid>"}	dispatched	1	\N	<ts>	<ts>
+ <uuid>	<uuid>	hookwise.process_webhook	{"config_id":"cfg-alpha-0000000000000000000000000000000000000000000000000001","data":{"heartbeat":{"status":0},"monitor":{"name":"web-1"}},"request_id":"<uuid>","source_ip":"127.0.0.1","headers":{"Content-Type":"application/json","User-Agent":"hookwise-harness/1","Accept":"*/*","Host":"127.0.0.1:38773","Content-Length":"58"},"log_id":"<uuid>"}	dispatched	1	\N	<ts>	<ts>
  ## table endpoint_tag
  <uuid>	db	<ts>
  <uuid>	prod	<ts>
  ⋮
  cfg-delta-000000000000000000000000000000000000000000000000000004	Delta archived	fernet(delta-bearer-token-0004)	\N	\N	\N	\N	\N	\N	\N	heartbeat.status	0	1	\N	\N	\N	\N	\N	\N	<ts>	\N	False	False	\N	\N	False	4	\N	False	True	False	OK	\N	\N	\N	\N	False	24	\N	\N	\N	60	True	5	1	300	False	<ts>	\N	60	\N	False	\N	\N	\N	True	True
  cfg-echo-0000000000000000000000000000000000000000000000000000005	Echo rotate	fernet(echo-bearer-token-0005)	\N	\N	\N	\N	\N	\N	\N	heartbeat.status	0	1	\N	\N	\N	\N	\N	\N	<ts>	\N	True	False	\N	\N	False	5	\N	False	True	False	OK	\N	\N	\N	\N	False	24	\N	\N	\N	60	True	5	1	300	False	\N	\N	60	\N	False	\N	\N	\N	True	True
  ## table webhook_log
- <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}	queued	\N	\N	<ts>	\N	{"Host": "127.0.0.1:[..]", "Connection": "close", "Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Content-Length": "58"}	\N	\N	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
- <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"rejected_body_sha256": "cb755fc252d5f15a58e660e781a8099fa5e0f3d84fba9d0f0356f6020a2cdf99", "rejected_body_bytes": 28, "preview": "{\"heartbeat\": {\"status\": 0}}", "preview_truncated": false}	failed	Missing Bearer Token	\N	<ts>	\N	{"Host": "127.0.0.1:[..]", "Connection": "close", "Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Content-Length": "28"}	\N	0.0	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	<ts>	\N	request_rejected	\N	\N	\N	\N	\N
+ <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}	queued	\N	\N	<ts>	\N	{"Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Accept": "*/*", "Host": "127.0.0.1:38773", "Content-Length": "58"}	\N	\N	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
+ <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"rejected_body_sha256": "cb755fc252d5f15a58e660e781a8099fa5e0f3d84fba9d0f0356f6020a2cdf99", "rejected_body_bytes": 28, "preview": "{\"heartbeat\": {\"status\": 0}}", "preview_truncated": false}	failed	Missing Bearer Token	\N	<ts>	\N	{"Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Accept": "*/*", "Host": "127.0.0.1:38773", "Content-Length": "28"}	\N	0.0	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	<ts>	\N	request_rejected	\N	\N	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	req-0000	{"heartbeat": {"status": 0}, "monitor": {"name": "web-0"}, "msg": "\u00dcn\u00efc\u00f8d\u00e9 \u2713"}	processed	\N	1000	<ts>	create	{"Content-Type": "application/json"}	\N	\N	203.0.113.7	0	\N	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	req-0001	{"heartbeat": {"status": 1}, "monitor": {"name": "web-1"}, "msg": "\u00dcn\u00efc\u00f8d\u00e9 \u2713"}	failed	\N	\N	<ts>	\N	{"Content-Type": "application/json"}	\N	\N	203.0.113.7	0	\N	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	req-0002	{"heartbeat": {"status": 0}, "monitor": {"name": "web-2"}, "msg": "\u00dcn\u00efc\u00f8d\u00e9 \u2713"}	dlq	\N	\N	<ts>	\N	{"Content-Type": "application/json"}	\N	\N	203.0.113.7	0	\N	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
  ⋮
  hookwise:user-sessions:[..] set expiring ["OhC8y2r430-aMBrUptIIh8vPavtwh3oxprczk6MAsCw"]
  hookwise:user-sessions:[..] set expiring ["MWhvYLqcs91atC1oyuaEJ46XxnwGJktwiuxtdjZf5BM"]
  ## queued jobs
- {"args": ["cfg-alpha-0000000000000000000000000000000000000000000000000001", {"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}, "[..]"], "kwargs": {"headers": {"Connection": "close", "Content-Length": "58", "Content-Type": "application/json", "Host": "127.0.0.1:[..]", "User-Agent": "hookwise-harness/1"}, "log_id": "[..]", "source_ip": "127.0.0.1"}, "task": "hookwise.process_webhook"}
+ {"args": ["cfg-alpha-0000000000000000000000000000000000000000000000000001", {"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}, "[..]"], "kwargs": {"headers": {"Accept": "*/*", "Content-Length": "58", "Content-Type": "application/json", "Host": "127.0.0.1:38773", "User-Agent": "hookwise-harness/1"}, "log_id": "[..]", "source_ip": "127.0.0.1"}, "task": "hookwise.process_webhook"}
```

### 210-new-happy

Arguments: `POST /endpoint/new`

at effects, line 17, column 237, char 1102: expected "….1\",\"headers\":{\"⟨H⟩ost\":\"127.0.0.1:", got "….1\",\"headers\":{\"⟨C⟩ontent-Type\":\"ap…"

effects:

```diff
  ⋮
  <uuid>	Charlie SOC	\N	cfg-charlie-0000000000000000000000000000000000000000000000000003	ACME	fernet(https://soc.example.com/hook)	$.score	5.0	\N	\N	True	<ts>	1	\N	hookwise	\N	$.severity	high	
  ## table customer_webhook_delivery
  ## table delivery_outbox
- <uuid>	<uuid>	hookwise.process_webhook	{"config_id":"cfg-alpha-0000000000000000000000000000000000000000000000000001","data":{"heartbeat":{"status":0},"monitor":{"name":"web-1"}},"request_id":"<uuid>","source_ip":"127.0.0.1","headers":{"Host":"127.0.0.1:[..]","Connection":"close","Content-Type":"application/json","User-Agent":"hookwise-harness/1","Content-Length":"58"},"log_id":"<uuid>"}	dispatched	1	\N	<ts>	<ts>
+ <uuid>	<uuid>	hookwise.process_webhook	{"config_id":"cfg-alpha-0000000000000000000000000000000000000000000000000001","data":{"heartbeat":{"status":0},"monitor":{"name":"web-1"}},"request_id":"<uuid>","source_ip":"127.0.0.1","headers":{"Content-Type":"application/json","User-Agent":"hookwise-harness/1","Accept":"*/*","Host":"127.0.0.1:38773","Content-Length":"58"},"log_id":"<uuid>"}	dispatched	1	\N	<ts>	<ts>
  ## table endpoint_tag
  <uuid>	db	<ts>
  <uuid>	newtag	<ts>
  ⋮
  cfg-delta-000000000000000000000000000000000000000000000000000004	Delta archived	fernet(delta-bearer-token-0004)	\N	\N	\N	\N	\N	\N	\N	heartbeat.status	0	1	\N	\N	\N	\N	\N	\N	<ts>	\N	False	False	\N	\N	False	4	\N	False	True	False	OK	\N	\N	\N	\N	False	24	\N	\N	\N	60	True	5	1	300	False	<ts>	\N	60	\N	False	\N	\N	\N	True	True
  cfg-echo-0000000000000000000000000000000000000000000000000000005	Echo rotate	fernet(echo-bearer-token-0005)	\N	\N	\N	\N	\N	\N	\N	heartbeat.status	0	1	\N	\N	\N	\N	\N	\N	<ts>	\N	True	False	\N	\N	False	5	\N	False	True	False	OK	\N	\N	\N	\N	False	24	\N	\N	\N	60	True	5	1	300	False	\N	\N	60	\N	False	\N	\N	\N	True	True
  ## table webhook_log
- <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}	queued	\N	\N	<ts>	\N	{"Host": "127.0.0.1:[..]", "Connection": "close", "Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Content-Length": "58"}	\N	\N	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
- <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"rejected_body_sha256": "cb755fc252d5f15a58e660e781a8099fa5e0f3d84fba9d0f0356f6020a2cdf99", "rejected_body_bytes": 28, "preview": "{\"heartbeat\": {\"status\": 0}}", "preview_truncated": false}	failed	Missing Bearer Token	\N	<ts>	\N	{"Host": "127.0.0.1:[..]", "Connection": "close", "Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Content-Length": "28"}	\N	0.0	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	<ts>	\N	request_rejected	\N	\N	\N	\N	\N
+ <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}	queued	\N	\N	<ts>	\N	{"Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Accept": "*/*", "Host": "127.0.0.1:38773", "Content-Length": "58"}	\N	\N	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
+ <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"rejected_body_sha256": "cb755fc252d5f15a58e660e781a8099fa5e0f3d84fba9d0f0356f6020a2cdf99", "rejected_body_bytes": 28, "preview": "{\"heartbeat\": {\"status\": 0}}", "preview_truncated": false}	failed	Missing Bearer Token	\N	<ts>	\N	{"Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Accept": "*/*", "Host": "127.0.0.1:38773", "Content-Length": "28"}	\N	0.0	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	<ts>	\N	request_rejected	\N	\N	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	req-0000	{"heartbeat": {"status": 0}, "monitor": {"name": "web-0"}, "msg": "\u00dcn\u00efc\u00f8d\u00e9 \u2713"}	processed	\N	1000	<ts>	create	{"Content-Type": "application/json"}	\N	\N	203.0.113.7	0	\N	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	req-0001	{"heartbeat": {"status": 1}, "monitor": {"name": "web-1"}, "msg": "\u00dcn\u00efc\u00f8d\u00e9 \u2713"}	failed	\N	\N	<ts>	\N	{"Content-Type": "application/json"}	\N	\N	203.0.113.7	0	\N	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	req-0002	{"heartbeat": {"status": 0}, "monitor": {"name": "web-2"}, "msg": "\u00dcn\u00efc\u00f8d\u00e9 \u2713"}	dlq	\N	\N	<ts>	\N	{"Content-Type": "application/json"}	\N	\N	203.0.113.7	0	\N	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
  ⋮
  hookwise:user-sessions:[..] set expiring ["OhC8y2r430-aMBrUptIIh8vPavtwh3oxprczk6MAsCw"]
  hookwise:user-sessions:[..] set expiring ["MWhvYLqcs91atC1oyuaEJ46XxnwGJktwiuxtdjZf5BM"]
  ## queued jobs
- {"args": ["cfg-alpha-0000000000000000000000000000000000000000000000000001", {"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}, "[..]"], "kwargs": {"headers": {"Connection": "close", "Content-Length": "58", "Content-Type": "application/json", "Host": "127.0.0.1:[..]", "User-Agent": "hookwise-harness/1"}, "log_id": "[..]", "source_ip": "127.0.0.1"}, "task": "hookwise.process_webhook"}
+ {"args": ["cfg-alpha-0000000000000000000000000000000000000000000000000001", {"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}, "[..]"], "kwargs": {"headers": {"Accept": "*/*", "Content-Length": "58", "Content-Type": "application/json", "Host": "127.0.0.1:38773", "User-Agent": "hookwise-harness/1"}, "log_id": "[..]", "source_ip": "127.0.0.1"}, "task": "hookwise.process_webhook"}
```

### 211-new-draft-another

Arguments: `POST /endpoint/new`

at effects, line 18, column 237, char 1172: expected "….1\",\"headers\":{\"⟨H⟩ost\":\"127.0.0.1:", got "….1\",\"headers\":{\"⟨C⟩ontent-Type\":\"ap…"

effects:

```diff
  ⋮
  <uuid>	Charlie SOC	\N	cfg-charlie-0000000000000000000000000000000000000000000000000003	ACME	fernet(https://soc.example.com/hook)	$.score	5.0	\N	\N	True	<ts>	1	\N	hookwise	\N	$.severity	high	
  ## table customer_webhook_delivery
  ## table delivery_outbox
- <uuid>	<uuid>	hookwise.process_webhook	{"config_id":"cfg-alpha-0000000000000000000000000000000000000000000000000001","data":{"heartbeat":{"status":0},"monitor":{"name":"web-1"}},"request_id":"<uuid>","source_ip":"127.0.0.1","headers":{"Host":"127.0.0.1:[..]","Connection":"close","Content-Type":"application/json","User-Agent":"hookwise-harness/1","Content-Length":"58"},"log_id":"<uuid>"}	dispatched	1	\N	<ts>	<ts>
+ <uuid>	<uuid>	hookwise.process_webhook	{"config_id":"cfg-alpha-0000000000000000000000000000000000000000000000000001","data":{"heartbeat":{"status":0},"monitor":{"name":"web-1"}},"request_id":"<uuid>","source_ip":"127.0.0.1","headers":{"Content-Type":"application/json","User-Agent":"hookwise-harness/1","Accept":"*/*","Host":"127.0.0.1:38773","Content-Length":"58"},"log_id":"<uuid>"}	dispatched	1	\N	<ts>	<ts>
  ## table endpoint_tag
  <uuid>	db	<ts>
  <uuid>	newtag	<ts>
  ⋮
  cfg-delta-000000000000000000000000000000000000000000000000000004	Delta archived	fernet(delta-bearer-token-0004)	\N	\N	\N	\N	\N	\N	\N	heartbeat.status	0	1	\N	\N	\N	\N	\N	\N	<ts>	\N	False	False	\N	\N	False	4	\N	False	True	False	OK	\N	\N	\N	\N	False	24	\N	\N	\N	60	True	5	1	300	False	<ts>	\N	60	\N	False	\N	\N	\N	True	True
  cfg-echo-0000000000000000000000000000000000000000000000000000005	Echo rotate	fernet(echo-bearer-token-0005)	\N	\N	\N	\N	\N	\N	\N	heartbeat.status	0	1	\N	\N	\N	\N	\N	\N	<ts>	\N	True	False	\N	\N	False	5	\N	False	True	False	OK	\N	\N	\N	\N	False	24	\N	\N	\N	60	True	5	1	300	False	\N	\N	60	\N	False	\N	\N	\N	True	True
  ## table webhook_log
- <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}	queued	\N	\N	<ts>	\N	{"Host": "127.0.0.1:[..]", "Connection": "close", "Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Content-Length": "58"}	\N	\N	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
- <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"rejected_body_sha256": "cb755fc252d5f15a58e660e781a8099fa5e0f3d84fba9d0f0356f6020a2cdf99", "rejected_body_bytes": 28, "preview": "{\"heartbeat\": {\"status\": 0}}", "preview_truncated": false}	failed	Missing Bearer Token	\N	<ts>	\N	{"Host": "127.0.0.1:[..]", "Connection": "close", "Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Content-Length": "28"}	\N	0.0	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	<ts>	\N	request_rejected	\N	\N	\N	\N	\N
+ <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}	queued	\N	\N	<ts>	\N	{"Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Accept": "*/*", "Host": "127.0.0.1:38773", "Content-Length": "58"}	\N	\N	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
+ <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"rejected_body_sha256": "cb755fc252d5f15a58e660e781a8099fa5e0f3d84fba9d0f0356f6020a2cdf99", "rejected_body_bytes": 28, "preview": "{\"heartbeat\": {\"status\": 0}}", "preview_truncated": false}	failed	Missing Bearer Token	\N	<ts>	\N	{"Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Accept": "*/*", "Host": "127.0.0.1:38773", "Content-Length": "28"}	\N	0.0	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	<ts>	\N	request_rejected	\N	\N	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	req-0000	{"heartbeat": {"status": 0}, "monitor": {"name": "web-0"}, "msg": "\u00dcn\u00efc\u00f8d\u00e9 \u2713"}	processed	\N	1000	<ts>	create	{"Content-Type": "application/json"}	\N	\N	203.0.113.7	0	\N	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	req-0001	{"heartbeat": {"status": 1}, "monitor": {"name": "web-1"}, "msg": "\u00dcn\u00efc\u00f8d\u00e9 \u2713"}	failed	\N	\N	<ts>	\N	{"Content-Type": "application/json"}	\N	\N	203.0.113.7	0	\N	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	req-0002	{"heartbeat": {"status": 0}, "monitor": {"name": "web-2"}, "msg": "\u00dcn\u00efc\u00f8d\u00e9 \u2713"}	dlq	\N	\N	<ts>	\N	{"Content-Type": "application/json"}	\N	\N	203.0.113.7	0	\N	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
  ⋮
  hookwise:user-sessions:[..] set expiring ["OhC8y2r430-aMBrUptIIh8vPavtwh3oxprczk6MAsCw"]
  hookwise:user-sessions:[..] set expiring ["MWhvYLqcs91atC1oyuaEJ46XxnwGJktwiuxtdjZf5BM"]
  ## queued jobs
- {"args": ["cfg-alpha-0000000000000000000000000000000000000000000000000001", {"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}, "[..]"], "kwargs": {"headers": {"Connection": "close", "Content-Length": "58", "Content-Type": "application/json", "Host": "127.0.0.1:[..]", "User-Agent": "hookwise-harness/1"}, "log_id": "[..]", "source_ip": "127.0.0.1"}, "task": "hookwise.process_webhook"}
+ {"args": ["cfg-alpha-0000000000000000000000000000000000000000000000000001", {"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}, "[..]"], "kwargs": {"headers": {"Accept": "*/*", "Content-Length": "58", "Content-Type": "application/json", "Host": "127.0.0.1:38773", "User-Agent": "hookwise-harness/1"}, "log_id": "[..]", "source_ip": "127.0.0.1"}, "task": "hookwise.process_webhook"}
```

### 212-new-viewer

Arguments: `POST /endpoint/new`

at effects, line 19, column 237, char 1252: expected "….1\",\"headers\":{\"⟨H⟩ost\":\"127.0.0.1:", got "….1\",\"headers\":{\"⟨C⟩ontent-Type\":\"ap…"

effects:

```diff
  ⋮
  <uuid>	Charlie SOC	\N	cfg-charlie-0000000000000000000000000000000000000000000000000003	ACME	fernet(https://soc.example.com/hook)	$.score	5.0	\N	\N	True	<ts>	1	\N	hookwise	\N	$.severity	high	
  ## table customer_webhook_delivery
  ## table delivery_outbox
- <uuid>	<uuid>	hookwise.process_webhook	{"config_id":"cfg-alpha-0000000000000000000000000000000000000000000000000001","data":{"heartbeat":{"status":0},"monitor":{"name":"web-1"}},"request_id":"<uuid>","source_ip":"127.0.0.1","headers":{"Host":"127.0.0.1:[..]","Connection":"close","Content-Type":"application/json","User-Agent":"hookwise-harness/1","Content-Length":"58"},"log_id":"<uuid>"}	dispatched	1	\N	<ts>	<ts>
+ <uuid>	<uuid>	hookwise.process_webhook	{"config_id":"cfg-alpha-0000000000000000000000000000000000000000000000000001","data":{"heartbeat":{"status":0},"monitor":{"name":"web-1"}},"request_id":"<uuid>","source_ip":"127.0.0.1","headers":{"Content-Type":"application/json","User-Agent":"hookwise-harness/1","Accept":"*/*","Host":"127.0.0.1:38773","Content-Length":"58"},"log_id":"<uuid>"}	dispatched	1	\N	<ts>	<ts>
  ## table endpoint_tag
  <uuid>	db	<ts>
  <uuid>	newtag	<ts>
  ⋮
  cfg-delta-000000000000000000000000000000000000000000000000000004	Delta archived	fernet(delta-bearer-token-0004)	\N	\N	\N	\N	\N	\N	\N	heartbeat.status	0	1	\N	\N	\N	\N	\N	\N	<ts>	\N	False	False	\N	\N	False	4	\N	False	True	False	OK	\N	\N	\N	\N	False	24	\N	\N	\N	60	True	5	1	300	False	<ts>	\N	60	\N	False	\N	\N	\N	True	True
  cfg-echo-0000000000000000000000000000000000000000000000000000005	Echo rotate	fernet(echo-bearer-token-0005)	\N	\N	\N	\N	\N	\N	\N	heartbeat.status	0	1	\N	\N	\N	\N	\N	\N	<ts>	\N	True	False	\N	\N	False	5	\N	False	True	False	OK	\N	\N	\N	\N	False	24	\N	\N	\N	60	True	5	1	300	False	\N	\N	60	\N	False	\N	\N	\N	True	True
  ## table webhook_log
- <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}	queued	\N	\N	<ts>	\N	{"Host": "127.0.0.1:[..]", "Connection": "close", "Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Content-Length": "58"}	\N	\N	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
- <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"rejected_body_sha256": "cb755fc252d5f15a58e660e781a8099fa5e0f3d84fba9d0f0356f6020a2cdf99", "rejected_body_bytes": 28, "preview": "{\"heartbeat\": {\"status\": 0}}", "preview_truncated": false}	failed	Missing Bearer Token	\N	<ts>	\N	{"Host": "127.0.0.1:[..]", "Connection": "close", "Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Content-Length": "28"}	\N	0.0	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	<ts>	\N	request_rejected	\N	\N	\N	\N	\N
+ <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}	queued	\N	\N	<ts>	\N	{"Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Accept": "*/*", "Host": "127.0.0.1:38773", "Content-Length": "58"}	\N	\N	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
+ <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"rejected_body_sha256": "cb755fc252d5f15a58e660e781a8099fa5e0f3d84fba9d0f0356f6020a2cdf99", "rejected_body_bytes": 28, "preview": "{\"heartbeat\": {\"status\": 0}}", "preview_truncated": false}	failed	Missing Bearer Token	\N	<ts>	\N	{"Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Accept": "*/*", "Host": "127.0.0.1:38773", "Content-Length": "28"}	\N	0.0	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	<ts>	\N	request_rejected	\N	\N	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	req-0000	{"heartbeat": {"status": 0}, "monitor": {"name": "web-0"}, "msg": "\u00dcn\u00efc\u00f8d\u00e9 \u2713"}	processed	\N	1000	<ts>	create	{"Content-Type": "application/json"}	\N	\N	203.0.113.7	0	\N	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	req-0001	{"heartbeat": {"status": 1}, "monitor": {"name": "web-1"}, "msg": "\u00dcn\u00efc\u00f8d\u00e9 \u2713"}	failed	\N	\N	<ts>	\N	{"Content-Type": "application/json"}	\N	\N	203.0.113.7	0	\N	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	req-0002	{"heartbeat": {"status": 0}, "monitor": {"name": "web-2"}, "msg": "\u00dcn\u00efc\u00f8d\u00e9 \u2713"}	dlq	\N	\N	<ts>	\N	{"Content-Type": "application/json"}	\N	\N	203.0.113.7	0	\N	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
  ⋮
  hookwise:user-sessions:[..] set expiring ["OhC8y2r430-aMBrUptIIh8vPavtwh3oxprczk6MAsCw"]
  hookwise:user-sessions:[..] set expiring ["MWhvYLqcs91atC1oyuaEJ46XxnwGJktwiuxtdjZf5BM"]
  ## queued jobs
- {"args": ["cfg-alpha-0000000000000000000000000000000000000000000000000001", {"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}, "[..]"], "kwargs": {"headers": {"Connection": "close", "Content-Length": "58", "Content-Type": "application/json", "Host": "127.0.0.1:[..]", "User-Agent": "hookwise-harness/1"}, "log_id": "[..]", "source_ip": "127.0.0.1"}, "task": "hookwise.process_webhook"}
+ {"args": ["cfg-alpha-0000000000000000000000000000000000000000000000000001", {"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}, "[..]"], "kwargs": {"headers": {"Accept": "*/*", "Content-Length": "58", "Content-Type": "application/json", "Host": "127.0.0.1:38773", "User-Agent": "hookwise-harness/1"}, "log_id": "[..]", "source_ip": "127.0.0.1"}, "task": "hookwise.process_webhook"}
```

### 213-new-anon

Arguments: `POST /endpoint/new`

at effects, line 19, column 237, char 1252: expected "….1\",\"headers\":{\"⟨H⟩ost\":\"127.0.0.1:", got "….1\",\"headers\":{\"⟨C⟩ontent-Type\":\"ap…"

effects:

```diff
  ⋮
  <uuid>	Charlie SOC	\N	cfg-charlie-0000000000000000000000000000000000000000000000000003	ACME	fernet(https://soc.example.com/hook)	$.score	5.0	\N	\N	True	<ts>	1	\N	hookwise	\N	$.severity	high	
  ## table customer_webhook_delivery
  ## table delivery_outbox
- <uuid>	<uuid>	hookwise.process_webhook	{"config_id":"cfg-alpha-0000000000000000000000000000000000000000000000000001","data":{"heartbeat":{"status":0},"monitor":{"name":"web-1"}},"request_id":"<uuid>","source_ip":"127.0.0.1","headers":{"Host":"127.0.0.1:[..]","Connection":"close","Content-Type":"application/json","User-Agent":"hookwise-harness/1","Content-Length":"58"},"log_id":"<uuid>"}	dispatched	1	\N	<ts>	<ts>
+ <uuid>	<uuid>	hookwise.process_webhook	{"config_id":"cfg-alpha-0000000000000000000000000000000000000000000000000001","data":{"heartbeat":{"status":0},"monitor":{"name":"web-1"}},"request_id":"<uuid>","source_ip":"127.0.0.1","headers":{"Content-Type":"application/json","User-Agent":"hookwise-harness/1","Accept":"*/*","Host":"127.0.0.1:38773","Content-Length":"58"},"log_id":"<uuid>"}	dispatched	1	\N	<ts>	<ts>
  ## table endpoint_tag
  <uuid>	db	<ts>
  <uuid>	newtag	<ts>
  ⋮
  cfg-delta-000000000000000000000000000000000000000000000000000004	Delta archived	fernet(delta-bearer-token-0004)	\N	\N	\N	\N	\N	\N	\N	heartbeat.status	0	1	\N	\N	\N	\N	\N	\N	<ts>	\N	False	False	\N	\N	False	4	\N	False	True	False	OK	\N	\N	\N	\N	False	24	\N	\N	\N	60	True	5	1	300	False	<ts>	\N	60	\N	False	\N	\N	\N	True	True
  cfg-echo-0000000000000000000000000000000000000000000000000000005	Echo rotate	fernet(echo-bearer-token-0005)	\N	\N	\N	\N	\N	\N	\N	heartbeat.status	0	1	\N	\N	\N	\N	\N	\N	<ts>	\N	True	False	\N	\N	False	5	\N	False	True	False	OK	\N	\N	\N	\N	False	24	\N	\N	\N	60	True	5	1	300	False	\N	\N	60	\N	False	\N	\N	\N	True	True
  ## table webhook_log
- <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}	queued	\N	\N	<ts>	\N	{"Host": "127.0.0.1:[..]", "Connection": "close", "Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Content-Length": "58"}	\N	\N	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
- <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"rejected_body_sha256": "cb755fc252d5f15a58e660e781a8099fa5e0f3d84fba9d0f0356f6020a2cdf99", "rejected_body_bytes": 28, "preview": "{\"heartbeat\": {\"status\": 0}}", "preview_truncated": false}	failed	Missing Bearer Token	\N	<ts>	\N	{"Host": "127.0.0.1:[..]", "Connection": "close", "Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Content-Length": "28"}	\N	0.0	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	<ts>	\N	request_rejected	\N	\N	\N	\N	\N
+ <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}	queued	\N	\N	<ts>	\N	{"Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Accept": "*/*", "Host": "127.0.0.1:38773", "Content-Length": "58"}	\N	\N	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
+ <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"rejected_body_sha256": "cb755fc252d5f15a58e660e781a8099fa5e0f3d84fba9d0f0356f6020a2cdf99", "rejected_body_bytes": 28, "preview": "{\"heartbeat\": {\"status\": 0}}", "preview_truncated": false}	failed	Missing Bearer Token	\N	<ts>	\N	{"Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Accept": "*/*", "Host": "127.0.0.1:38773", "Content-Length": "28"}	\N	0.0	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	<ts>	\N	request_rejected	\N	\N	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	req-0000	{"heartbeat": {"status": 0}, "monitor": {"name": "web-0"}, "msg": "\u00dcn\u00efc\u00f8d\u00e9 \u2713"}	processed	\N	1000	<ts>	create	{"Content-Type": "application/json"}	\N	\N	203.0.113.7	0	\N	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	req-0001	{"heartbeat": {"status": 1}, "monitor": {"name": "web-1"}, "msg": "\u00dcn\u00efc\u00f8d\u00e9 \u2713"}	failed	\N	\N	<ts>	\N	{"Content-Type": "application/json"}	\N	\N	203.0.113.7	0	\N	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	req-0002	{"heartbeat": {"status": 0}, "monitor": {"name": "web-2"}, "msg": "\u00dcn\u00efc\u00f8d\u00e9 \u2713"}	dlq	\N	\N	<ts>	\N	{"Content-Type": "application/json"}	\N	\N	203.0.113.7	0	\N	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
  ⋮
  hookwise:user-sessions:[..] set expiring ["OhC8y2r430-aMBrUptIIh8vPavtwh3oxprczk6MAsCw"]
  hookwise:user-sessions:[..] set expiring ["MWhvYLqcs91atC1oyuaEJ46XxnwGJktwiuxtdjZf5BM"]
  ## queued jobs
- {"args": ["cfg-alpha-0000000000000000000000000000000000000000000000000001", {"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}, "[..]"], "kwargs": {"headers": {"Connection": "close", "Content-Length": "58", "Content-Type": "application/json", "Host": "127.0.0.1:[..]", "User-Agent": "hookwise-harness/1"}, "log_id": "[..]", "source_ip": "127.0.0.1"}, "task": "hookwise.process_webhook"}
+ {"args": ["cfg-alpha-0000000000000000000000000000000000000000000000000001", {"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}, "[..]"], "kwargs": {"headers": {"Accept": "*/*", "Content-Length": "58", "Content-Type": "application/json", "Host": "127.0.0.1:38773", "User-Agent": "hookwise-harness/1"}, "log_id": "[..]", "source_ip": "127.0.0.1"}, "task": "hookwise.process_webhook"}
```

### 214-edit-no-auth

Arguments: `POST /endpoint/edit/cfg-echo-0000000000000000000000000000000000000000000000000000005`

at effects, line 19, column 237, char 1252: expected "….1\",\"headers\":{\"⟨H⟩ost\":\"127.0.0.1:", got "….1\",\"headers\":{\"⟨C⟩ontent-Type\":\"ap…"

effects:

```diff
  ⋮
  <uuid>	Charlie SOC	\N	cfg-charlie-0000000000000000000000000000000000000000000000000003	ACME	fernet(https://soc.example.com/hook)	$.score	5.0	\N	\N	True	<ts>	1	\N	hookwise	\N	$.severity	high	
  ## table customer_webhook_delivery
  ## table delivery_outbox
- <uuid>	<uuid>	hookwise.process_webhook	{"config_id":"cfg-alpha-0000000000000000000000000000000000000000000000000001","data":{"heartbeat":{"status":0},"monitor":{"name":"web-1"}},"request_id":"<uuid>","source_ip":"127.0.0.1","headers":{"Host":"127.0.0.1:[..]","Connection":"close","Content-Type":"application/json","User-Agent":"hookwise-harness/1","Content-Length":"58"},"log_id":"<uuid>"}	dispatched	1	\N	<ts>	<ts>
+ <uuid>	<uuid>	hookwise.process_webhook	{"config_id":"cfg-alpha-0000000000000000000000000000000000000000000000000001","data":{"heartbeat":{"status":0},"monitor":{"name":"web-1"}},"request_id":"<uuid>","source_ip":"127.0.0.1","headers":{"Content-Type":"application/json","User-Agent":"hookwise-harness/1","Accept":"*/*","Host":"127.0.0.1:38773","Content-Length":"58"},"log_id":"<uuid>"}	dispatched	1	\N	<ts>	<ts>
  ## table endpoint_tag
  <uuid>	db	<ts>
  <uuid>	newtag	<ts>
  ⋮
  cfg-delta-000000000000000000000000000000000000000000000000000004	Delta archived	fernet(delta-bearer-token-0004)	\N	\N	\N	\N	\N	\N	\N	heartbeat.status	0	1	\N	\N	\N	\N	\N	\N	<ts>	\N	False	False	\N	\N	False	4	\N	False	True	False	OK	\N	\N	\N	\N	False	24	\N	\N	\N	60	True	5	1	300	False	<ts>	\N	60	\N	False	\N	\N	\N	True	True
  cfg-echo-0000000000000000000000000000000000000000000000000000005	Echo rotate	fernet(echo-bearer-token-0005)	\N	\N	\N	\N	\N	\N	\N	heartbeat.status	0	1	\N	\N	\N	\N	\N	\N	<ts>	\N	True	False	\N	\N	False	5	\N	False	True	False	OK	\N	\N	\N	\N	False	24	\N	\N	\N	60	True	5	1	300	False	\N	\N	60	\N	False	\N	\N	\N	True	True
  ## table webhook_log
- <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}	queued	\N	\N	<ts>	\N	{"Host": "127.0.0.1:[..]", "Connection": "close", "Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Content-Length": "58"}	\N	\N	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
- <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"rejected_body_sha256": "cb755fc252d5f15a58e660e781a8099fa5e0f3d84fba9d0f0356f6020a2cdf99", "rejected_body_bytes": 28, "preview": "{\"heartbeat\": {\"status\": 0}}", "preview_truncated": false}	failed	Missing Bearer Token	\N	<ts>	\N	{"Host": "127.0.0.1:[..]", "Connection": "close", "Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Content-Length": "28"}	\N	0.0	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	<ts>	\N	request_rejected	\N	\N	\N	\N	\N
+ <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}	queued	\N	\N	<ts>	\N	{"Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Accept": "*/*", "Host": "127.0.0.1:38773", "Content-Length": "58"}	\N	\N	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
+ <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"rejected_body_sha256": "cb755fc252d5f15a58e660e781a8099fa5e0f3d84fba9d0f0356f6020a2cdf99", "rejected_body_bytes": 28, "preview": "{\"heartbeat\": {\"status\": 0}}", "preview_truncated": false}	failed	Missing Bearer Token	\N	<ts>	\N	{"Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Accept": "*/*", "Host": "127.0.0.1:38773", "Content-Length": "28"}	\N	0.0	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	<ts>	\N	request_rejected	\N	\N	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	req-0000	{"heartbeat": {"status": 0}, "monitor": {"name": "web-0"}, "msg": "\u00dcn\u00efc\u00f8d\u00e9 \u2713"}	processed	\N	1000	<ts>	create	{"Content-Type": "application/json"}	\N	\N	203.0.113.7	0	\N	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	req-0001	{"heartbeat": {"status": 1}, "monitor": {"name": "web-1"}, "msg": "\u00dcn\u00efc\u00f8d\u00e9 \u2713"}	failed	\N	\N	<ts>	\N	{"Content-Type": "application/json"}	\N	\N	203.0.113.7	0	\N	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	req-0002	{"heartbeat": {"status": 0}, "monitor": {"name": "web-2"}, "msg": "\u00dcn\u00efc\u00f8d\u00e9 \u2713"}	dlq	\N	\N	<ts>	\N	{"Content-Type": "application/json"}	\N	\N	203.0.113.7	0	\N	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
  ⋮
  hookwise:user-sessions:[..] set expiring ["OhC8y2r430-aMBrUptIIh8vPavtwh3oxprczk6MAsCw"]
  hookwise:user-sessions:[..] set expiring ["MWhvYLqcs91atC1oyuaEJ46XxnwGJktwiuxtdjZf5BM"]
  ## queued jobs
- {"args": ["cfg-alpha-0000000000000000000000000000000000000000000000000001", {"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}, "[..]"], "kwargs": {"headers": {"Connection": "close", "Content-Length": "58", "Content-Type": "application/json", "Host": "127.0.0.1:[..]", "User-Agent": "hookwise-harness/1"}, "log_id": "[..]", "source_ip": "127.0.0.1"}, "task": "hookwise.process_webhook"}
+ {"args": ["cfg-alpha-0000000000000000000000000000000000000000000000000001", {"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}, "[..]"], "kwargs": {"headers": {"Accept": "*/*", "Content-Length": "58", "Content-Type": "application/json", "Host": "127.0.0.1:38773", "User-Agent": "hookwise-harness/1"}, "log_id": "[..]", "source_ip": "127.0.0.1"}, "task": "hookwise.process_webhook"}
```

### 215-edit-bad-tags

Arguments: `POST /endpoint/edit/cfg-charlie-0000000000000000000000000000000000000000000000000003`

at effects, line 19, column 237, char 1252: expected "….1\",\"headers\":{\"⟨H⟩ost\":\"127.0.0.1:", got "….1\",\"headers\":{\"⟨C⟩ontent-Type\":\"ap…"

effects:

```diff
  ⋮
  <uuid>	Charlie SOC	\N	cfg-charlie-0000000000000000000000000000000000000000000000000003	ACME	fernet(https://soc.example.com/hook)	$.score	5.0	\N	\N	True	<ts>	1	\N	hookwise	\N	$.severity	high	
  ## table customer_webhook_delivery
  ## table delivery_outbox
- <uuid>	<uuid>	hookwise.process_webhook	{"config_id":"cfg-alpha-0000000000000000000000000000000000000000000000000001","data":{"heartbeat":{"status":0},"monitor":{"name":"web-1"}},"request_id":"<uuid>","source_ip":"127.0.0.1","headers":{"Host":"127.0.0.1:[..]","Connection":"close","Content-Type":"application/json","User-Agent":"hookwise-harness/1","Content-Length":"58"},"log_id":"<uuid>"}	dispatched	1	\N	<ts>	<ts>
+ <uuid>	<uuid>	hookwise.process_webhook	{"config_id":"cfg-alpha-0000000000000000000000000000000000000000000000000001","data":{"heartbeat":{"status":0},"monitor":{"name":"web-1"}},"request_id":"<uuid>","source_ip":"127.0.0.1","headers":{"Content-Type":"application/json","User-Agent":"hookwise-harness/1","Accept":"*/*","Host":"127.0.0.1:38773","Content-Length":"58"},"log_id":"<uuid>"}	dispatched	1	\N	<ts>	<ts>
  ## table endpoint_tag
  <uuid>	db	<ts>
  <uuid>	newtag	<ts>
  ⋮
  cfg-delta-000000000000000000000000000000000000000000000000000004	Delta archived	fernet(delta-bearer-token-0004)	\N	\N	\N	\N	\N	\N	\N	heartbeat.status	0	1	\N	\N	\N	\N	\N	\N	<ts>	\N	False	False	\N	\N	False	4	\N	False	True	False	OK	\N	\N	\N	\N	False	24	\N	\N	\N	60	True	5	1	300	False	<ts>	\N	60	\N	False	\N	\N	\N	True	True
  cfg-echo-0000000000000000000000000000000000000000000000000000005	Echo rotate	fernet(echo-bearer-token-0005)	\N	\N	\N	\N	\N	\N	\N	heartbeat.status	0	1	\N	\N	\N	\N	\N	\N	<ts>	\N	True	False	\N	\N	False	5	\N	False	True	False	OK	\N	\N	\N	\N	False	24	\N	\N	\N	60	True	5	1	300	False	\N	\N	60	\N	False	\N	\N	\N	True	True
  ## table webhook_log
- <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}	queued	\N	\N	<ts>	\N	{"Host": "127.0.0.1:[..]", "Connection": "close", "Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Content-Length": "58"}	\N	\N	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
- <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"rejected_body_sha256": "cb755fc252d5f15a58e660e781a8099fa5e0f3d84fba9d0f0356f6020a2cdf99", "rejected_body_bytes": 28, "preview": "{\"heartbeat\": {\"status\": 0}}", "preview_truncated": false}	failed	Missing Bearer Token	\N	<ts>	\N	{"Host": "127.0.0.1:[..]", "Connection": "close", "Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Content-Length": "28"}	\N	0.0	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	<ts>	\N	request_rejected	\N	\N	\N	\N	\N
+ <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}	queued	\N	\N	<ts>	\N	{"Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Accept": "*/*", "Host": "127.0.0.1:38773", "Content-Length": "58"}	\N	\N	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
+ <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"rejected_body_sha256": "cb755fc252d5f15a58e660e781a8099fa5e0f3d84fba9d0f0356f6020a2cdf99", "rejected_body_bytes": 28, "preview": "{\"heartbeat\": {\"status\": 0}}", "preview_truncated": false}	failed	Missing Bearer Token	\N	<ts>	\N	{"Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Accept": "*/*", "Host": "127.0.0.1:38773", "Content-Length": "28"}	\N	0.0	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	<ts>	\N	request_rejected	\N	\N	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	req-0000	{"heartbeat": {"status": 0}, "monitor": {"name": "web-0"}, "msg": "\u00dcn\u00efc\u00f8d\u00e9 \u2713"}	processed	\N	1000	<ts>	create	{"Content-Type": "application/json"}	\N	\N	203.0.113.7	0	\N	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	req-0001	{"heartbeat": {"status": 1}, "monitor": {"name": "web-1"}, "msg": "\u00dcn\u00efc\u00f8d\u00e9 \u2713"}	failed	\N	\N	<ts>	\N	{"Content-Type": "application/json"}	\N	\N	203.0.113.7	0	\N	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	req-0002	{"heartbeat": {"status": 0}, "monitor": {"name": "web-2"}, "msg": "\u00dcn\u00efc\u00f8d\u00e9 \u2713"}	dlq	\N	\N	<ts>	\N	{"Content-Type": "application/json"}	\N	\N	203.0.113.7	0	\N	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
  ⋮
  hookwise:user-sessions:[..] set expiring ["OhC8y2r430-aMBrUptIIh8vPavtwh3oxprczk6MAsCw"]
  hookwise:user-sessions:[..] set expiring ["MWhvYLqcs91atC1oyuaEJ46XxnwGJktwiuxtdjZf5BM"]
  ## queued jobs
- {"args": ["cfg-alpha-0000000000000000000000000000000000000000000000000001", {"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}, "[..]"], "kwargs": {"headers": {"Connection": "close", "Content-Length": "58", "Content-Type": "application/json", "Host": "127.0.0.1:[..]", "User-Agent": "hookwise-harness/1"}, "log_id": "[..]", "source_ip": "127.0.0.1"}, "task": "hookwise.process_webhook"}
+ {"args": ["cfg-alpha-0000000000000000000000000000000000000000000000000001", {"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}, "[..]"], "kwargs": {"headers": {"Accept": "*/*", "Content-Length": "58", "Content-Type": "application/json", "Host": "127.0.0.1:38773", "User-Agent": "hookwise-harness/1"}, "log_id": "[..]", "source_ip": "127.0.0.1"}, "task": "hookwise.process_webhook"}
```

### 216-edit-happy

Arguments: `POST /endpoint/edit/cfg-charlie-0000000000000000000000000000000000000000000000000003`

at effects, line 20, column 237, char 1374: expected "….1\",\"headers\":{\"⟨H⟩ost\":\"127.0.0.1:", got "….1\",\"headers\":{\"⟨C⟩ontent-Type\":\"ap…"

effects:

```diff
  ⋮
  <uuid>	Charlie SOC	\N	cfg-charlie-0000000000000000000000000000000000000000000000000003	ACME	fernet(https://soc.example.com/hook)	$.score	5.0	\N	\N	True	<ts>	1	\N	hookwise	\N	$.severity	high	
  ## table customer_webhook_delivery
  ## table delivery_outbox
- <uuid>	<uuid>	hookwise.process_webhook	{"config_id":"cfg-alpha-0000000000000000000000000000000000000000000000000001","data":{"heartbeat":{"status":0},"monitor":{"name":"web-1"}},"request_id":"<uuid>","source_ip":"127.0.0.1","headers":{"Host":"127.0.0.1:[..]","Connection":"close","Content-Type":"application/json","User-Agent":"hookwise-harness/1","Content-Length":"58"},"log_id":"<uuid>"}	dispatched	1	\N	<ts>	<ts>
+ <uuid>	<uuid>	hookwise.process_webhook	{"config_id":"cfg-alpha-0000000000000000000000000000000000000000000000000001","data":{"heartbeat":{"status":0},"monitor":{"name":"web-1"}},"request_id":"<uuid>","source_ip":"127.0.0.1","headers":{"Content-Type":"application/json","User-Agent":"hookwise-harness/1","Accept":"*/*","Host":"127.0.0.1:38773","Content-Length":"58"},"log_id":"<uuid>"}	dispatched	1	\N	<ts>	<ts>
  ## table endpoint_tag
  <uuid>	db	<ts>
  <uuid>	newtag	<ts>
  ⋮
  cfg-delta-000000000000000000000000000000000000000000000000000004	Delta archived	fernet(delta-bearer-token-0004)	\N	\N	\N	\N	\N	\N	\N	heartbeat.status	0	1	\N	\N	\N	\N	\N	\N	<ts>	\N	False	False	\N	\N	False	4	\N	False	True	False	OK	\N	\N	\N	\N	False	24	\N	\N	\N	60	True	5	1	300	False	<ts>	\N	60	\N	False	\N	\N	\N	True	True
  cfg-echo-0000000000000000000000000000000000000000000000000000005	Echo rotate	fernet(echo-bearer-token-0005)	\N	\N	\N	\N	\N	\N	\N	heartbeat.status	0	1	\N	\N	\N	\N	\N	\N	<ts>	\N	True	False	\N	\N	False	5	\N	False	True	False	OK	\N	\N	\N	\N	False	24	\N	\N	\N	60	True	5	1	300	False	\N	\N	60	\N	False	\N	\N	\N	True	True
  ## table webhook_log
- <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}	queued	\N	\N	<ts>	\N	{"Host": "127.0.0.1:[..]", "Connection": "close", "Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Content-Length": "58"}	\N	\N	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
- <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"rejected_body_sha256": "cb755fc252d5f15a58e660e781a8099fa5e0f3d84fba9d0f0356f6020a2cdf99", "rejected_body_bytes": 28, "preview": "{\"heartbeat\": {\"status\": 0}}", "preview_truncated": false}	failed	Missing Bearer Token	\N	<ts>	\N	{"Host": "127.0.0.1:[..]", "Connection": "close", "Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Content-Length": "28"}	\N	0.0	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	<ts>	\N	request_rejected	\N	\N	\N	\N	\N
+ <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}	queued	\N	\N	<ts>	\N	{"Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Accept": "*/*", "Host": "127.0.0.1:38773", "Content-Length": "58"}	\N	\N	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
+ <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"rejected_body_sha256": "cb755fc252d5f15a58e660e781a8099fa5e0f3d84fba9d0f0356f6020a2cdf99", "rejected_body_bytes": 28, "preview": "{\"heartbeat\": {\"status\": 0}}", "preview_truncated": false}	failed	Missing Bearer Token	\N	<ts>	\N	{"Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Accept": "*/*", "Host": "127.0.0.1:38773", "Content-Length": "28"}	\N	0.0	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	<ts>	\N	request_rejected	\N	\N	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	req-0000	{"heartbeat": {"status": 0}, "monitor": {"name": "web-0"}, "msg": "\u00dcn\u00efc\u00f8d\u00e9 \u2713"}	processed	\N	1000	<ts>	create	{"Content-Type": "application/json"}	\N	\N	203.0.113.7	0	\N	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	req-0001	{"heartbeat": {"status": 1}, "monitor": {"name": "web-1"}, "msg": "\u00dcn\u00efc\u00f8d\u00e9 \u2713"}	failed	\N	\N	<ts>	\N	{"Content-Type": "application/json"}	\N	\N	203.0.113.7	0	\N	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	req-0002	{"heartbeat": {"status": 0}, "monitor": {"name": "web-2"}, "msg": "\u00dcn\u00efc\u00f8d\u00e9 \u2713"}	dlq	\N	\N	<ts>	\N	{"Content-Type": "application/json"}	\N	\N	203.0.113.7	0	\N	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
  ⋮
  hookwise:user-sessions:[..] set expiring ["OhC8y2r430-aMBrUptIIh8vPavtwh3oxprczk6MAsCw"]
  hookwise:user-sessions:[..] set expiring ["MWhvYLqcs91atC1oyuaEJ46XxnwGJktwiuxtdjZf5BM"]
  ## queued jobs
- {"args": ["cfg-alpha-0000000000000000000000000000000000000000000000000001", {"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}, "[..]"], "kwargs": {"headers": {"Connection": "close", "Content-Length": "58", "Content-Type": "application/json", "Host": "127.0.0.1:[..]", "User-Agent": "hookwise-harness/1"}, "log_id": "[..]", "source_ip": "127.0.0.1"}, "task": "hookwise.process_webhook"}
+ {"args": ["cfg-alpha-0000000000000000000000000000000000000000000000000001", {"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}, "[..]"], "kwargs": {"headers": {"Accept": "*/*", "Content-Length": "58", "Content-Type": "application/json", "Host": "127.0.0.1:38773", "User-Agent": "hookwise-harness/1"}, "log_id": "[..]", "source_ip": "127.0.0.1"}, "task": "hookwise.process_webhook"}
```

### 217-edit-missing

Arguments: `POST /endpoint/edit/cfg-missing`

at effects, line 20, column 237, char 1374: expected "….1\",\"headers\":{\"⟨H⟩ost\":\"127.0.0.1:", got "….1\",\"headers\":{\"⟨C⟩ontent-Type\":\"ap…"

effects:

```diff
  ⋮
  <uuid>	Charlie SOC	\N	cfg-charlie-0000000000000000000000000000000000000000000000000003	ACME	fernet(https://soc.example.com/hook)	$.score	5.0	\N	\N	True	<ts>	1	\N	hookwise	\N	$.severity	high	
  ## table customer_webhook_delivery
  ## table delivery_outbox
- <uuid>	<uuid>	hookwise.process_webhook	{"config_id":"cfg-alpha-0000000000000000000000000000000000000000000000000001","data":{"heartbeat":{"status":0},"monitor":{"name":"web-1"}},"request_id":"<uuid>","source_ip":"127.0.0.1","headers":{"Host":"127.0.0.1:[..]","Connection":"close","Content-Type":"application/json","User-Agent":"hookwise-harness/1","Content-Length":"58"},"log_id":"<uuid>"}	dispatched	1	\N	<ts>	<ts>
+ <uuid>	<uuid>	hookwise.process_webhook	{"config_id":"cfg-alpha-0000000000000000000000000000000000000000000000000001","data":{"heartbeat":{"status":0},"monitor":{"name":"web-1"}},"request_id":"<uuid>","source_ip":"127.0.0.1","headers":{"Content-Type":"application/json","User-Agent":"hookwise-harness/1","Accept":"*/*","Host":"127.0.0.1:38773","Content-Length":"58"},"log_id":"<uuid>"}	dispatched	1	\N	<ts>	<ts>
  ## table endpoint_tag
  <uuid>	db	<ts>
  <uuid>	newtag	<ts>
  ⋮
  cfg-delta-000000000000000000000000000000000000000000000000000004	Delta archived	fernet(delta-bearer-token-0004)	\N	\N	\N	\N	\N	\N	\N	heartbeat.status	0	1	\N	\N	\N	\N	\N	\N	<ts>	\N	False	False	\N	\N	False	4	\N	False	True	False	OK	\N	\N	\N	\N	False	24	\N	\N	\N	60	True	5	1	300	False	<ts>	\N	60	\N	False	\N	\N	\N	True	True
  cfg-echo-0000000000000000000000000000000000000000000000000000005	Echo rotate	fernet(echo-bearer-token-0005)	\N	\N	\N	\N	\N	\N	\N	heartbeat.status	0	1	\N	\N	\N	\N	\N	\N	<ts>	\N	True	False	\N	\N	False	5	\N	False	True	False	OK	\N	\N	\N	\N	False	24	\N	\N	\N	60	True	5	1	300	False	\N	\N	60	\N	False	\N	\N	\N	True	True
  ## table webhook_log
- <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}	queued	\N	\N	<ts>	\N	{"Host": "127.0.0.1:[..]", "Connection": "close", "Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Content-Length": "58"}	\N	\N	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
- <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"rejected_body_sha256": "cb755fc252d5f15a58e660e781a8099fa5e0f3d84fba9d0f0356f6020a2cdf99", "rejected_body_bytes": 28, "preview": "{\"heartbeat\": {\"status\": 0}}", "preview_truncated": false}	failed	Missing Bearer Token	\N	<ts>	\N	{"Host": "127.0.0.1:[..]", "Connection": "close", "Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Content-Length": "28"}	\N	0.0	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	<ts>	\N	request_rejected	\N	\N	\N	\N	\N
+ <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}	queued	\N	\N	<ts>	\N	{"Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Accept": "*/*", "Host": "127.0.0.1:38773", "Content-Length": "58"}	\N	\N	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
+ <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"rejected_body_sha256": "cb755fc252d5f15a58e660e781a8099fa5e0f3d84fba9d0f0356f6020a2cdf99", "rejected_body_bytes": 28, "preview": "{\"heartbeat\": {\"status\": 0}}", "preview_truncated": false}	failed	Missing Bearer Token	\N	<ts>	\N	{"Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Accept": "*/*", "Host": "127.0.0.1:38773", "Content-Length": "28"}	\N	0.0	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	<ts>	\N	request_rejected	\N	\N	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	req-0000	{"heartbeat": {"status": 0}, "monitor": {"name": "web-0"}, "msg": "\u00dcn\u00efc\u00f8d\u00e9 \u2713"}	processed	\N	1000	<ts>	create	{"Content-Type": "application/json"}	\N	\N	203.0.113.7	0	\N	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	req-0001	{"heartbeat": {"status": 1}, "monitor": {"name": "web-1"}, "msg": "\u00dcn\u00efc\u00f8d\u00e9 \u2713"}	failed	\N	\N	<ts>	\N	{"Content-Type": "application/json"}	\N	\N	203.0.113.7	0	\N	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	req-0002	{"heartbeat": {"status": 0}, "monitor": {"name": "web-2"}, "msg": "\u00dcn\u00efc\u00f8d\u00e9 \u2713"}	dlq	\N	\N	<ts>	\N	{"Content-Type": "application/json"}	\N	\N	203.0.113.7	0	\N	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
  ⋮
  hookwise:user-sessions:[..] set expiring ["OhC8y2r430-aMBrUptIIh8vPavtwh3oxprczk6MAsCw"]
  hookwise:user-sessions:[..] set expiring ["MWhvYLqcs91atC1oyuaEJ46XxnwGJktwiuxtdjZf5BM"]
  ## queued jobs
- {"args": ["cfg-alpha-0000000000000000000000000000000000000000000000000001", {"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}, "[..]"], "kwargs": {"headers": {"Connection": "close", "Content-Length": "58", "Content-Type": "application/json", "Host": "127.0.0.1:[..]", "User-Agent": "hookwise-harness/1"}, "log_id": "[..]", "source_ip": "127.0.0.1"}, "task": "hookwise.process_webhook"}
+ {"args": ["cfg-alpha-0000000000000000000000000000000000000000000000000001", {"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}, "[..]"], "kwargs": {"headers": {"Accept": "*/*", "Content-Length": "58", "Content-Type": "application/json", "Host": "127.0.0.1:38773", "User-Agent": "hookwise-harness/1"}, "log_id": "[..]", "source_ip": "127.0.0.1"}, "task": "hookwise.process_webhook"}
```

### 218-edit-viewer

Arguments: `POST /endpoint/edit/cfg-charlie-0000000000000000000000000000000000000000000000000003`

at effects, line 21, column 237, char 1520: expected "….1\",\"headers\":{\"⟨H⟩ost\":\"127.0.0.1:", got "….1\",\"headers\":{\"⟨C⟩ontent-Type\":\"ap…"

effects:

```diff
  ⋮
  <uuid>	Charlie SOC	\N	cfg-charlie-0000000000000000000000000000000000000000000000000003	ACME	fernet(https://soc.example.com/hook)	$.score	5.0	\N	\N	True	<ts>	1	\N	hookwise	\N	$.severity	high	
  ## table customer_webhook_delivery
  ## table delivery_outbox
- <uuid>	<uuid>	hookwise.process_webhook	{"config_id":"cfg-alpha-0000000000000000000000000000000000000000000000000001","data":{"heartbeat":{"status":0},"monitor":{"name":"web-1"}},"request_id":"<uuid>","source_ip":"127.0.0.1","headers":{"Host":"127.0.0.1:[..]","Connection":"close","Content-Type":"application/json","User-Agent":"hookwise-harness/1","Content-Length":"58"},"log_id":"<uuid>"}	dispatched	1	\N	<ts>	<ts>
+ <uuid>	<uuid>	hookwise.process_webhook	{"config_id":"cfg-alpha-0000000000000000000000000000000000000000000000000001","data":{"heartbeat":{"status":0},"monitor":{"name":"web-1"}},"request_id":"<uuid>","source_ip":"127.0.0.1","headers":{"Content-Type":"application/json","User-Agent":"hookwise-harness/1","Accept":"*/*","Host":"127.0.0.1:38773","Content-Length":"58"},"log_id":"<uuid>"}	dispatched	1	\N	<ts>	<ts>
  ## table endpoint_tag
  <uuid>	db	<ts>
  <uuid>	newtag	<ts>
  ⋮
  cfg-delta-000000000000000000000000000000000000000000000000000004	Delta archived	fernet(delta-bearer-token-0004)	\N	\N	\N	\N	\N	\N	\N	heartbeat.status	0	1	\N	\N	\N	\N	\N	\N	<ts>	\N	False	False	\N	\N	False	4	\N	False	True	False	OK	\N	\N	\N	\N	False	24	\N	\N	\N	60	True	5	1	300	False	<ts>	\N	60	\N	False	\N	\N	\N	True	True
  cfg-echo-0000000000000000000000000000000000000000000000000000005	Echo rotate	fernet(echo-bearer-token-0005)	\N	\N	\N	\N	\N	\N	\N	heartbeat.status	0	1	\N	\N	\N	\N	\N	\N	<ts>	\N	True	False	\N	\N	False	5	\N	False	True	False	OK	\N	\N	\N	\N	False	24	\N	\N	\N	60	True	5	1	300	False	\N	\N	60	\N	False	\N	\N	\N	True	True
  ## table webhook_log
- <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}	queued	\N	\N	<ts>	\N	{"Host": "127.0.0.1:[..]", "Connection": "close", "Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Content-Length": "58"}	\N	\N	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
- <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"rejected_body_sha256": "cb755fc252d5f15a58e660e781a8099fa5e0f3d84fba9d0f0356f6020a2cdf99", "rejected_body_bytes": 28, "preview": "{\"heartbeat\": {\"status\": 0}}", "preview_truncated": false}	failed	Missing Bearer Token	\N	<ts>	\N	{"Host": "127.0.0.1:[..]", "Connection": "close", "Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Content-Length": "28"}	\N	0.0	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	<ts>	\N	request_rejected	\N	\N	\N	\N	\N
+ <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}	queued	\N	\N	<ts>	\N	{"Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Accept": "*/*", "Host": "127.0.0.1:38773", "Content-Length": "58"}	\N	\N	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
+ <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"rejected_body_sha256": "cb755fc252d5f15a58e660e781a8099fa5e0f3d84fba9d0f0356f6020a2cdf99", "rejected_body_bytes": 28, "preview": "{\"heartbeat\": {\"status\": 0}}", "preview_truncated": false}	failed	Missing Bearer Token	\N	<ts>	\N	{"Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Accept": "*/*", "Host": "127.0.0.1:38773", "Content-Length": "28"}	\N	0.0	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	<ts>	\N	request_rejected	\N	\N	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	req-0000	{"heartbeat": {"status": 0}, "monitor": {"name": "web-0"}, "msg": "\u00dcn\u00efc\u00f8d\u00e9 \u2713"}	processed	\N	1000	<ts>	create	{"Content-Type": "application/json"}	\N	\N	203.0.113.7	0	\N	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	req-0001	{"heartbeat": {"status": 1}, "monitor": {"name": "web-1"}, "msg": "\u00dcn\u00efc\u00f8d\u00e9 \u2713"}	failed	\N	\N	<ts>	\N	{"Content-Type": "application/json"}	\N	\N	203.0.113.7	0	\N	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	req-0002	{"heartbeat": {"status": 0}, "monitor": {"name": "web-2"}, "msg": "\u00dcn\u00efc\u00f8d\u00e9 \u2713"}	dlq	\N	\N	<ts>	\N	{"Content-Type": "application/json"}	\N	\N	203.0.113.7	0	\N	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
  ⋮
  hookwise:user-sessions:[..] set expiring ["OhC8y2r430-aMBrUptIIh8vPavtwh3oxprczk6MAsCw"]
  hookwise:user-sessions:[..] set expiring ["MWhvYLqcs91atC1oyuaEJ46XxnwGJktwiuxtdjZf5BM"]
  ## queued jobs
- {"args": ["cfg-alpha-0000000000000000000000000000000000000000000000000001", {"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}, "[..]"], "kwargs": {"headers": {"Connection": "close", "Content-Length": "58", "Content-Type": "application/json", "Host": "127.0.0.1:[..]", "User-Agent": "hookwise-harness/1"}, "log_id": "[..]", "source_ip": "127.0.0.1"}, "task": "hookwise.process_webhook"}
+ {"args": ["cfg-alpha-0000000000000000000000000000000000000000000000000001", {"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}, "[..]"], "kwargs": {"headers": {"Accept": "*/*", "Content-Length": "58", "Content-Type": "application/json", "Host": "127.0.0.1:38773", "User-Agent": "hookwise-harness/1"}, "log_id": "[..]", "source_ip": "127.0.0.1"}, "task": "hookwise.process_webhook"}
```

### 219-edit-form-after-save

Arguments: `GET /endpoint/edit/cfg-charlie-0000000000000000000000000000000000000000000000000003`

at effects, line 21, column 237, char 1520: expected "….1\",\"headers\":{\"⟨H⟩ost\":\"127.0.0.1:", got "….1\",\"headers\":{\"⟨C⟩ontent-Type\":\"ap…"

effects:

```diff
  ⋮
  <uuid>	Charlie SOC	\N	cfg-charlie-0000000000000000000000000000000000000000000000000003	ACME	fernet(https://soc.example.com/hook)	$.score	5.0	\N	\N	True	<ts>	1	\N	hookwise	\N	$.severity	high	
  ## table customer_webhook_delivery
  ## table delivery_outbox
- <uuid>	<uuid>	hookwise.process_webhook	{"config_id":"cfg-alpha-0000000000000000000000000000000000000000000000000001","data":{"heartbeat":{"status":0},"monitor":{"name":"web-1"}},"request_id":"<uuid>","source_ip":"127.0.0.1","headers":{"Host":"127.0.0.1:[..]","Connection":"close","Content-Type":"application/json","User-Agent":"hookwise-harness/1","Content-Length":"58"},"log_id":"<uuid>"}	dispatched	1	\N	<ts>	<ts>
+ <uuid>	<uuid>	hookwise.process_webhook	{"config_id":"cfg-alpha-0000000000000000000000000000000000000000000000000001","data":{"heartbeat":{"status":0},"monitor":{"name":"web-1"}},"request_id":"<uuid>","source_ip":"127.0.0.1","headers":{"Content-Type":"application/json","User-Agent":"hookwise-harness/1","Accept":"*/*","Host":"127.0.0.1:38773","Content-Length":"58"},"log_id":"<uuid>"}	dispatched	1	\N	<ts>	<ts>
  ## table endpoint_tag
  <uuid>	db	<ts>
  <uuid>	newtag	<ts>
  ⋮
  cfg-delta-000000000000000000000000000000000000000000000000000004	Delta archived	fernet(delta-bearer-token-0004)	\N	\N	\N	\N	\N	\N	\N	heartbeat.status	0	1	\N	\N	\N	\N	\N	\N	<ts>	\N	False	False	\N	\N	False	4	\N	False	True	False	OK	\N	\N	\N	\N	False	24	\N	\N	\N	60	True	5	1	300	False	<ts>	\N	60	\N	False	\N	\N	\N	True	True
  cfg-echo-0000000000000000000000000000000000000000000000000000005	Echo rotate	fernet(echo-bearer-token-0005)	\N	\N	\N	\N	\N	\N	\N	heartbeat.status	0	1	\N	\N	\N	\N	\N	\N	<ts>	\N	True	False	\N	\N	False	5	\N	False	True	False	OK	\N	\N	\N	\N	False	24	\N	\N	\N	60	True	5	1	300	False	\N	\N	60	\N	False	\N	\N	\N	True	True
  ## table webhook_log
- <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}	queued	\N	\N	<ts>	\N	{"Host": "127.0.0.1:[..]", "Connection": "close", "Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Content-Length": "58"}	\N	\N	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
- <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"rejected_body_sha256": "cb755fc252d5f15a58e660e781a8099fa5e0f3d84fba9d0f0356f6020a2cdf99", "rejected_body_bytes": 28, "preview": "{\"heartbeat\": {\"status\": 0}}", "preview_truncated": false}	failed	Missing Bearer Token	\N	<ts>	\N	{"Host": "127.0.0.1:[..]", "Connection": "close", "Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Content-Length": "28"}	\N	0.0	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	<ts>	\N	request_rejected	\N	\N	\N	\N	\N
+ <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}	queued	\N	\N	<ts>	\N	{"Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Accept": "*/*", "Host": "127.0.0.1:38773", "Content-Length": "58"}	\N	\N	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
+ <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"rejected_body_sha256": "cb755fc252d5f15a58e660e781a8099fa5e0f3d84fba9d0f0356f6020a2cdf99", "rejected_body_bytes": 28, "preview": "{\"heartbeat\": {\"status\": 0}}", "preview_truncated": false}	failed	Missing Bearer Token	\N	<ts>	\N	{"Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Accept": "*/*", "Host": "127.0.0.1:38773", "Content-Length": "28"}	\N	0.0	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	<ts>	\N	request_rejected	\N	\N	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	req-0000	{"heartbeat": {"status": 0}, "monitor": {"name": "web-0"}, "msg": "\u00dcn\u00efc\u00f8d\u00e9 \u2713"}	processed	\N	1000	<ts>	create	{"Content-Type": "application/json"}	\N	\N	203.0.113.7	0	\N	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	req-0001	{"heartbeat": {"status": 1}, "monitor": {"name": "web-1"}, "msg": "\u00dcn\u00efc\u00f8d\u00e9 \u2713"}	failed	\N	\N	<ts>	\N	{"Content-Type": "application/json"}	\N	\N	203.0.113.7	0	\N	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	req-0002	{"heartbeat": {"status": 0}, "monitor": {"name": "web-2"}, "msg": "\u00dcn\u00efc\u00f8d\u00e9 \u2713"}	dlq	\N	\N	<ts>	\N	{"Content-Type": "application/json"}	\N	\N	203.0.113.7	0	\N	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
  ⋮
  hookwise:user-sessions:[..] set expiring ["OhC8y2r430-aMBrUptIIh8vPavtwh3oxprczk6MAsCw"]
  hookwise:user-sessions:[..] set expiring ["MWhvYLqcs91atC1oyuaEJ46XxnwGJktwiuxtdjZf5BM"]
  ## queued jobs
- {"args": ["cfg-alpha-0000000000000000000000000000000000000000000000000001", {"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}, "[..]"], "kwargs": {"headers": {"Connection": "close", "Content-Length": "58", "Content-Type": "application/json", "Host": "127.0.0.1:[..]", "User-Agent": "hookwise-harness/1"}, "log_id": "[..]", "source_ip": "127.0.0.1"}, "task": "hookwise.process_webhook"}
+ {"args": ["cfg-alpha-0000000000000000000000000000000000000000000000000001", {"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}, "[..]"], "kwargs": {"headers": {"Accept": "*/*", "Content-Length": "58", "Content-Type": "application/json", "Host": "127.0.0.1:38773", "User-Agent": "hookwise-harness/1"}, "log_id": "[..]", "source_ip": "127.0.0.1"}, "task": "hookwise.process_webhook"}
```

### 220-toggle-archived

Arguments: `POST /endpoint/toggle/cfg-delta-000000000000000000000000000000000000000000000000000004`

at effects, line 21, column 237, char 1520: expected "….1\",\"headers\":{\"⟨H⟩ost\":\"127.0.0.1:", got "….1\",\"headers\":{\"⟨C⟩ontent-Type\":\"ap…"

effects:

```diff
  ⋮
  <uuid>	Charlie SOC	\N	cfg-charlie-0000000000000000000000000000000000000000000000000003	ACME	fernet(https://soc.example.com/hook)	$.score	5.0	\N	\N	True	<ts>	1	\N	hookwise	\N	$.severity	high	
  ## table customer_webhook_delivery
  ## table delivery_outbox
- <uuid>	<uuid>	hookwise.process_webhook	{"config_id":"cfg-alpha-0000000000000000000000000000000000000000000000000001","data":{"heartbeat":{"status":0},"monitor":{"name":"web-1"}},"request_id":"<uuid>","source_ip":"127.0.0.1","headers":{"Host":"127.0.0.1:[..]","Connection":"close","Content-Type":"application/json","User-Agent":"hookwise-harness/1","Content-Length":"58"},"log_id":"<uuid>"}	dispatched	1	\N	<ts>	<ts>
+ <uuid>	<uuid>	hookwise.process_webhook	{"config_id":"cfg-alpha-0000000000000000000000000000000000000000000000000001","data":{"heartbeat":{"status":0},"monitor":{"name":"web-1"}},"request_id":"<uuid>","source_ip":"127.0.0.1","headers":{"Content-Type":"application/json","User-Agent":"hookwise-harness/1","Accept":"*/*","Host":"127.0.0.1:38773","Content-Length":"58"},"log_id":"<uuid>"}	dispatched	1	\N	<ts>	<ts>
  ## table endpoint_tag
  <uuid>	db	<ts>
  <uuid>	newtag	<ts>
  ⋮
  cfg-delta-000000000000000000000000000000000000000000000000000004	Delta archived	fernet(delta-bearer-token-0004)	\N	\N	\N	\N	\N	\N	\N	heartbeat.status	0	1	\N	\N	\N	\N	\N	\N	<ts>	\N	False	False	\N	\N	False	4	\N	False	True	False	OK	\N	\N	\N	\N	False	24	\N	\N	\N	60	True	5	1	300	False	<ts>	\N	60	\N	False	\N	\N	\N	True	True
  cfg-echo-0000000000000000000000000000000000000000000000000000005	Echo rotate	fernet(echo-bearer-token-0005)	\N	\N	\N	\N	\N	\N	\N	heartbeat.status	0	1	\N	\N	\N	\N	\N	\N	<ts>	\N	True	False	\N	\N	False	5	\N	False	True	False	OK	\N	\N	\N	\N	False	24	\N	\N	\N	60	True	5	1	300	False	\N	\N	60	\N	False	\N	\N	\N	True	True
  ## table webhook_log
- <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}	queued	\N	\N	<ts>	\N	{"Host": "127.0.0.1:[..]", "Connection": "close", "Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Content-Length": "58"}	\N	\N	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
- <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"rejected_body_sha256": "cb755fc252d5f15a58e660e781a8099fa5e0f3d84fba9d0f0356f6020a2cdf99", "rejected_body_bytes": 28, "preview": "{\"heartbeat\": {\"status\": 0}}", "preview_truncated": false}	failed	Missing Bearer Token	\N	<ts>	\N	{"Host": "127.0.0.1:[..]", "Connection": "close", "Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Content-Length": "28"}	\N	0.0	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	<ts>	\N	request_rejected	\N	\N	\N	\N	\N
+ <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}	queued	\N	\N	<ts>	\N	{"Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Accept": "*/*", "Host": "127.0.0.1:38773", "Content-Length": "58"}	\N	\N	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
+ <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"rejected_body_sha256": "cb755fc252d5f15a58e660e781a8099fa5e0f3d84fba9d0f0356f6020a2cdf99", "rejected_body_bytes": 28, "preview": "{\"heartbeat\": {\"status\": 0}}", "preview_truncated": false}	failed	Missing Bearer Token	\N	<ts>	\N	{"Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Accept": "*/*", "Host": "127.0.0.1:38773", "Content-Length": "28"}	\N	0.0	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	<ts>	\N	request_rejected	\N	\N	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	req-0000	{"heartbeat": {"status": 0}, "monitor": {"name": "web-0"}, "msg": "\u00dcn\u00efc\u00f8d\u00e9 \u2713"}	processed	\N	1000	<ts>	create	{"Content-Type": "application/json"}	\N	\N	203.0.113.7	0	\N	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	req-0001	{"heartbeat": {"status": 1}, "monitor": {"name": "web-1"}, "msg": "\u00dcn\u00efc\u00f8d\u00e9 \u2713"}	failed	\N	\N	<ts>	\N	{"Content-Type": "application/json"}	\N	\N	203.0.113.7	0	\N	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	req-0002	{"heartbeat": {"status": 0}, "monitor": {"name": "web-2"}, "msg": "\u00dcn\u00efc\u00f8d\u00e9 \u2713"}	dlq	\N	\N	<ts>	\N	{"Content-Type": "application/json"}	\N	\N	203.0.113.7	0	\N	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
  ⋮
  hookwise:user-sessions:[..] set expiring ["OhC8y2r430-aMBrUptIIh8vPavtwh3oxprczk6MAsCw"]
  hookwise:user-sessions:[..] set expiring ["MWhvYLqcs91atC1oyuaEJ46XxnwGJktwiuxtdjZf5BM"]
  ## queued jobs
- {"args": ["cfg-alpha-0000000000000000000000000000000000000000000000000001", {"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}, "[..]"], "kwargs": {"headers": {"Connection": "close", "Content-Length": "58", "Content-Type": "application/json", "Host": "127.0.0.1:[..]", "User-Agent": "hookwise-harness/1"}, "log_id": "[..]", "source_ip": "127.0.0.1"}, "task": "hookwise.process_webhook"}
+ {"args": ["cfg-alpha-0000000000000000000000000000000000000000000000000001", {"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}, "[..]"], "kwargs": {"headers": {"Accept": "*/*", "Content-Length": "58", "Content-Type": "application/json", "Host": "127.0.0.1:38773", "User-Agent": "hookwise-harness/1"}, "log_id": "[..]", "source_ip": "127.0.0.1"}, "task": "hookwise.process_webhook"}
```

### 221-toggle-missing

Arguments: `POST /endpoint/toggle/cfg-missing`

at effects, line 21, column 237, char 1520: expected "….1\",\"headers\":{\"⟨H⟩ost\":\"127.0.0.1:", got "….1\",\"headers\":{\"⟨C⟩ontent-Type\":\"ap…"

effects:

```diff
  ⋮
  <uuid>	Charlie SOC	\N	cfg-charlie-0000000000000000000000000000000000000000000000000003	ACME	fernet(https://soc.example.com/hook)	$.score	5.0	\N	\N	True	<ts>	1	\N	hookwise	\N	$.severity	high	
  ## table customer_webhook_delivery
  ## table delivery_outbox
- <uuid>	<uuid>	hookwise.process_webhook	{"config_id":"cfg-alpha-0000000000000000000000000000000000000000000000000001","data":{"heartbeat":{"status":0},"monitor":{"name":"web-1"}},"request_id":"<uuid>","source_ip":"127.0.0.1","headers":{"Host":"127.0.0.1:[..]","Connection":"close","Content-Type":"application/json","User-Agent":"hookwise-harness/1","Content-Length":"58"},"log_id":"<uuid>"}	dispatched	1	\N	<ts>	<ts>
+ <uuid>	<uuid>	hookwise.process_webhook	{"config_id":"cfg-alpha-0000000000000000000000000000000000000000000000000001","data":{"heartbeat":{"status":0},"monitor":{"name":"web-1"}},"request_id":"<uuid>","source_ip":"127.0.0.1","headers":{"Content-Type":"application/json","User-Agent":"hookwise-harness/1","Accept":"*/*","Host":"127.0.0.1:38773","Content-Length":"58"},"log_id":"<uuid>"}	dispatched	1	\N	<ts>	<ts>
  ## table endpoint_tag
  <uuid>	db	<ts>
  <uuid>	newtag	<ts>
  ⋮
  cfg-delta-000000000000000000000000000000000000000000000000000004	Delta archived	fernet(delta-bearer-token-0004)	\N	\N	\N	\N	\N	\N	\N	heartbeat.status	0	1	\N	\N	\N	\N	\N	\N	<ts>	\N	False	False	\N	\N	False	4	\N	False	True	False	OK	\N	\N	\N	\N	False	24	\N	\N	\N	60	True	5	1	300	False	<ts>	\N	60	\N	False	\N	\N	\N	True	True
  cfg-echo-0000000000000000000000000000000000000000000000000000005	Echo rotate	fernet(echo-bearer-token-0005)	\N	\N	\N	\N	\N	\N	\N	heartbeat.status	0	1	\N	\N	\N	\N	\N	\N	<ts>	\N	True	False	\N	\N	False	5	\N	False	True	False	OK	\N	\N	\N	\N	False	24	\N	\N	\N	60	True	5	1	300	False	\N	\N	60	\N	False	\N	\N	\N	True	True
  ## table webhook_log
- <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}	queued	\N	\N	<ts>	\N	{"Host": "127.0.0.1:[..]", "Connection": "close", "Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Content-Length": "58"}	\N	\N	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
- <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"rejected_body_sha256": "cb755fc252d5f15a58e660e781a8099fa5e0f3d84fba9d0f0356f6020a2cdf99", "rejected_body_bytes": 28, "preview": "{\"heartbeat\": {\"status\": 0}}", "preview_truncated": false}	failed	Missing Bearer Token	\N	<ts>	\N	{"Host": "127.0.0.1:[..]", "Connection": "close", "Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Content-Length": "28"}	\N	0.0	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	<ts>	\N	request_rejected	\N	\N	\N	\N	\N
+ <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}	queued	\N	\N	<ts>	\N	{"Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Accept": "*/*", "Host": "127.0.0.1:38773", "Content-Length": "58"}	\N	\N	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
+ <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"rejected_body_sha256": "cb755fc252d5f15a58e660e781a8099fa5e0f3d84fba9d0f0356f6020a2cdf99", "rejected_body_bytes": 28, "preview": "{\"heartbeat\": {\"status\": 0}}", "preview_truncated": false}	failed	Missing Bearer Token	\N	<ts>	\N	{"Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Accept": "*/*", "Host": "127.0.0.1:38773", "Content-Length": "28"}	\N	0.0	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	<ts>	\N	request_rejected	\N	\N	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	req-0000	{"heartbeat": {"status": 0}, "monitor": {"name": "web-0"}, "msg": "\u00dcn\u00efc\u00f8d\u00e9 \u2713"}	processed	\N	1000	<ts>	create	{"Content-Type": "application/json"}	\N	\N	203.0.113.7	0	\N	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	req-0001	{"heartbeat": {"status": 1}, "monitor": {"name": "web-1"}, "msg": "\u00dcn\u00efc\u00f8d\u00e9 \u2713"}	failed	\N	\N	<ts>	\N	{"Content-Type": "application/json"}	\N	\N	203.0.113.7	0	\N	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	req-0002	{"heartbeat": {"status": 0}, "monitor": {"name": "web-2"}, "msg": "\u00dcn\u00efc\u00f8d\u00e9 \u2713"}	dlq	\N	\N	<ts>	\N	{"Content-Type": "application/json"}	\N	\N	203.0.113.7	0	\N	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
  ⋮
  hookwise:user-sessions:[..] set expiring ["OhC8y2r430-aMBrUptIIh8vPavtwh3oxprczk6MAsCw"]
  hookwise:user-sessions:[..] set expiring ["MWhvYLqcs91atC1oyuaEJ46XxnwGJktwiuxtdjZf5BM"]
  ## queued jobs
- {"args": ["cfg-alpha-0000000000000000000000000000000000000000000000000001", {"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}, "[..]"], "kwargs": {"headers": {"Connection": "close", "Content-Length": "58", "Content-Type": "application/json", "Host": "127.0.0.1:[..]", "User-Agent": "hookwise-harness/1"}, "log_id": "[..]", "source_ip": "127.0.0.1"}, "task": "hookwise.process_webhook"}
+ {"args": ["cfg-alpha-0000000000000000000000000000000000000000000000000001", {"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}, "[..]"], "kwargs": {"headers": {"Accept": "*/*", "Content-Length": "58", "Content-Type": "application/json", "Host": "127.0.0.1:38773", "User-Agent": "hookwise-harness/1"}, "log_id": "[..]", "source_ip": "127.0.0.1"}, "task": "hookwise.process_webhook"}
```

### 222-toggle-viewer

Arguments: `POST /endpoint/toggle/cfg-echo-0000000000000000000000000000000000000000000000000000005`

at effects, line 22, column 237, char 1668: expected "….1\",\"headers\":{\"⟨H⟩ost\":\"127.0.0.1:", got "….1\",\"headers\":{\"⟨C⟩ontent-Type\":\"ap…"

effects:

```diff
  ⋮
  <uuid>	Charlie SOC	\N	cfg-charlie-0000000000000000000000000000000000000000000000000003	ACME	fernet(https://soc.example.com/hook)	$.score	5.0	\N	\N	True	<ts>	1	\N	hookwise	\N	$.severity	high	
  ## table customer_webhook_delivery
  ## table delivery_outbox
- <uuid>	<uuid>	hookwise.process_webhook	{"config_id":"cfg-alpha-0000000000000000000000000000000000000000000000000001","data":{"heartbeat":{"status":0},"monitor":{"name":"web-1"}},"request_id":"<uuid>","source_ip":"127.0.0.1","headers":{"Host":"127.0.0.1:[..]","Connection":"close","Content-Type":"application/json","User-Agent":"hookwise-harness/1","Content-Length":"58"},"log_id":"<uuid>"}	dispatched	1	\N	<ts>	<ts>
+ <uuid>	<uuid>	hookwise.process_webhook	{"config_id":"cfg-alpha-0000000000000000000000000000000000000000000000000001","data":{"heartbeat":{"status":0},"monitor":{"name":"web-1"}},"request_id":"<uuid>","source_ip":"127.0.0.1","headers":{"Content-Type":"application/json","User-Agent":"hookwise-harness/1","Accept":"*/*","Host":"127.0.0.1:38773","Content-Length":"58"},"log_id":"<uuid>"}	dispatched	1	\N	<ts>	<ts>
  ## table endpoint_tag
  <uuid>	db	<ts>
  <uuid>	newtag	<ts>
  ⋮
  cfg-delta-000000000000000000000000000000000000000000000000000004	Delta archived	fernet(delta-bearer-token-0004)	\N	\N	\N	\N	\N	\N	\N	heartbeat.status	0	1	\N	\N	\N	\N	\N	\N	<ts>	\N	False	False	\N	\N	False	4	\N	False	True	False	OK	\N	\N	\N	\N	False	24	\N	\N	\N	60	True	5	1	300	False	<ts>	\N	60	\N	False	\N	\N	\N	True	True
  cfg-echo-0000000000000000000000000000000000000000000000000000005	Echo rotate	fernet(echo-bearer-token-0005)	\N	\N	\N	\N	\N	\N	\N	heartbeat.status	0	1	\N	\N	\N	\N	\N	\N	<ts>	\N	True	False	\N	\N	False	5	\N	False	True	False	OK	\N	\N	\N	\N	False	24	\N	\N	\N	60	True	5	1	300	False	\N	\N	60	\N	False	\N	\N	\N	True	True
  ## table webhook_log
- <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}	queued	\N	\N	<ts>	\N	{"Host": "127.0.0.1:[..]", "Connection": "close", "Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Content-Length": "58"}	\N	\N	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
- <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"rejected_body_sha256": "cb755fc252d5f15a58e660e781a8099fa5e0f3d84fba9d0f0356f6020a2cdf99", "rejected_body_bytes": 28, "preview": "{\"heartbeat\": {\"status\": 0}}", "preview_truncated": false}	failed	Missing Bearer Token	\N	<ts>	\N	{"Host": "127.0.0.1:[..]", "Connection": "close", "Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Content-Length": "28"}	\N	0.0	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	<ts>	\N	request_rejected	\N	\N	\N	\N	\N
+ <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}	queued	\N	\N	<ts>	\N	{"Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Accept": "*/*", "Host": "127.0.0.1:38773", "Content-Length": "58"}	\N	\N	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
+ <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"rejected_body_sha256": "cb755fc252d5f15a58e660e781a8099fa5e0f3d84fba9d0f0356f6020a2cdf99", "rejected_body_bytes": 28, "preview": "{\"heartbeat\": {\"status\": 0}}", "preview_truncated": false}	failed	Missing Bearer Token	\N	<ts>	\N	{"Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Accept": "*/*", "Host": "127.0.0.1:38773", "Content-Length": "28"}	\N	0.0	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	<ts>	\N	request_rejected	\N	\N	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	req-0000	{"heartbeat": {"status": 0}, "monitor": {"name": "web-0"}, "msg": "\u00dcn\u00efc\u00f8d\u00e9 \u2713"}	processed	\N	1000	<ts>	create	{"Content-Type": "application/json"}	\N	\N	203.0.113.7	0	\N	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	req-0001	{"heartbeat": {"status": 1}, "monitor": {"name": "web-1"}, "msg": "\u00dcn\u00efc\u00f8d\u00e9 \u2713"}	failed	\N	\N	<ts>	\N	{"Content-Type": "application/json"}	\N	\N	203.0.113.7	0	\N	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	req-0002	{"heartbeat": {"status": 0}, "monitor": {"name": "web-2"}, "msg": "\u00dcn\u00efc\u00f8d\u00e9 \u2713"}	dlq	\N	\N	<ts>	\N	{"Content-Type": "application/json"}	\N	\N	203.0.113.7	0	\N	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
  ⋮
  hookwise:user-sessions:[..] set expiring ["OhC8y2r430-aMBrUptIIh8vPavtwh3oxprczk6MAsCw"]
  hookwise:user-sessions:[..] set expiring ["MWhvYLqcs91atC1oyuaEJ46XxnwGJktwiuxtdjZf5BM"]
  ## queued jobs
- {"args": ["cfg-alpha-0000000000000000000000000000000000000000000000000001", {"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}, "[..]"], "kwargs": {"headers": {"Connection": "close", "Content-Length": "58", "Content-Type": "application/json", "Host": "127.0.0.1:[..]", "User-Agent": "hookwise-harness/1"}, "log_id": "[..]", "source_ip": "127.0.0.1"}, "task": "hookwise.process_webhook"}
+ {"args": ["cfg-alpha-0000000000000000000000000000000000000000000000000001", {"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}, "[..]"], "kwargs": {"headers": {"Accept": "*/*", "Content-Length": "58", "Content-Type": "application/json", "Host": "127.0.0.1:38773", "User-Agent": "hookwise-harness/1"}, "log_id": "[..]", "source_ip": "127.0.0.1"}, "task": "hookwise.process_webhook"}
```

### 223-pin

Arguments: `POST /endpoint/toggle-pin/cfg-echo-0000000000000000000000000000000000000000000000000000005`

at effects, line 23, column 237, char 1786: expected "….1\",\"headers\":{\"⟨H⟩ost\":\"127.0.0.1:", got "….1\",\"headers\":{\"⟨C⟩ontent-Type\":\"ap…"

effects:

```diff
  ⋮
  <uuid>	Charlie SOC	\N	cfg-charlie-0000000000000000000000000000000000000000000000000003	ACME	fernet(https://soc.example.com/hook)	$.score	5.0	\N	\N	True	<ts>	1	\N	hookwise	\N	$.severity	high	
  ## table customer_webhook_delivery
  ## table delivery_outbox
- <uuid>	<uuid>	hookwise.process_webhook	{"config_id":"cfg-alpha-0000000000000000000000000000000000000000000000000001","data":{"heartbeat":{"status":0},"monitor":{"name":"web-1"}},"request_id":"<uuid>","source_ip":"127.0.0.1","headers":{"Host":"127.0.0.1:[..]","Connection":"close","Content-Type":"application/json","User-Agent":"hookwise-harness/1","Content-Length":"58"},"log_id":"<uuid>"}	dispatched	1	\N	<ts>	<ts>
+ <uuid>	<uuid>	hookwise.process_webhook	{"config_id":"cfg-alpha-0000000000000000000000000000000000000000000000000001","data":{"heartbeat":{"status":0},"monitor":{"name":"web-1"}},"request_id":"<uuid>","source_ip":"127.0.0.1","headers":{"Content-Type":"application/json","User-Agent":"hookwise-harness/1","Accept":"*/*","Host":"127.0.0.1:38773","Content-Length":"58"},"log_id":"<uuid>"}	dispatched	1	\N	<ts>	<ts>
  ## table endpoint_tag
  <uuid>	db	<ts>
  <uuid>	newtag	<ts>
  ⋮
  cfg-delta-000000000000000000000000000000000000000000000000000004	Delta archived	fernet(delta-bearer-token-0004)	\N	\N	\N	\N	\N	\N	\N	heartbeat.status	0	1	\N	\N	\N	\N	\N	\N	<ts>	\N	False	False	\N	\N	False	4	\N	False	True	False	OK	\N	\N	\N	\N	False	24	\N	\N	\N	60	True	5	1	300	False	<ts>	\N	60	\N	False	\N	\N	\N	True	True
  cfg-echo-0000000000000000000000000000000000000000000000000000005	Echo rotate	fernet(echo-bearer-token-0005)	\N	\N	\N	\N	\N	\N	\N	heartbeat.status	0	1	\N	\N	\N	\N	\N	\N	<ts>	\N	True	True	\N	\N	False	5	\N	False	True	False	OK	\N	\N	\N	\N	False	24	\N	\N	\N	60	True	5	1	300	False	\N	\N	60	\N	False	\N	\N	\N	True	True
  ## table webhook_log
- <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}	queued	\N	\N	<ts>	\N	{"Host": "127.0.0.1:[..]", "Connection": "close", "Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Content-Length": "58"}	\N	\N	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
- <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"rejected_body_sha256": "cb755fc252d5f15a58e660e781a8099fa5e0f3d84fba9d0f0356f6020a2cdf99", "rejected_body_bytes": 28, "preview": "{\"heartbeat\": {\"status\": 0}}", "preview_truncated": false}	failed	Missing Bearer Token	\N	<ts>	\N	{"Host": "127.0.0.1:[..]", "Connection": "close", "Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Content-Length": "28"}	\N	0.0	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	<ts>	\N	request_rejected	\N	\N	\N	\N	\N
+ <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}	queued	\N	\N	<ts>	\N	{"Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Accept": "*/*", "Host": "127.0.0.1:38773", "Content-Length": "58"}	\N	\N	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
+ <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"rejected_body_sha256": "cb755fc252d5f15a58e660e781a8099fa5e0f3d84fba9d0f0356f6020a2cdf99", "rejected_body_bytes": 28, "preview": "{\"heartbeat\": {\"status\": 0}}", "preview_truncated": false}	failed	Missing Bearer Token	\N	<ts>	\N	{"Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Accept": "*/*", "Host": "127.0.0.1:38773", "Content-Length": "28"}	\N	0.0	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	<ts>	\N	request_rejected	\N	\N	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	req-0000	{"heartbeat": {"status": 0}, "monitor": {"name": "web-0"}, "msg": "\u00dcn\u00efc\u00f8d\u00e9 \u2713"}	processed	\N	1000	<ts>	create	{"Content-Type": "application/json"}	\N	\N	203.0.113.7	0	\N	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	req-0001	{"heartbeat": {"status": 1}, "monitor": {"name": "web-1"}, "msg": "\u00dcn\u00efc\u00f8d\u00e9 \u2713"}	failed	\N	\N	<ts>	\N	{"Content-Type": "application/json"}	\N	\N	203.0.113.7	0	\N	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	req-0002	{"heartbeat": {"status": 0}, "monitor": {"name": "web-2"}, "msg": "\u00dcn\u00efc\u00f8d\u00e9 \u2713"}	dlq	\N	\N	<ts>	\N	{"Content-Type": "application/json"}	\N	\N	203.0.113.7	0	\N	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
  ⋮
  hookwise:user-sessions:[..] set expiring ["OhC8y2r430-aMBrUptIIh8vPavtwh3oxprczk6MAsCw"]
  hookwise:user-sessions:[..] set expiring ["MWhvYLqcs91atC1oyuaEJ46XxnwGJktwiuxtdjZf5BM"]
  ## queued jobs
- {"args": ["cfg-alpha-0000000000000000000000000000000000000000000000000001", {"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}, "[..]"], "kwargs": {"headers": {"Connection": "close", "Content-Length": "58", "Content-Type": "application/json", "Host": "127.0.0.1:[..]", "User-Agent": "hookwise-harness/1"}, "log_id": "[..]", "source_ip": "127.0.0.1"}, "task": "hookwise.process_webhook"}
+ {"args": ["cfg-alpha-0000000000000000000000000000000000000000000000000001", {"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}, "[..]"], "kwargs": {"headers": {"Accept": "*/*", "Content-Length": "58", "Content-Type": "application/json", "Host": "127.0.0.1:38773", "User-Agent": "hookwise-harness/1"}, "log_id": "[..]", "source_ip": "127.0.0.1"}, "task": "hookwise.process_webhook"}
```

### 224-unpin

Arguments: `POST /endpoint/toggle-pin/cfg-echo-0000000000000000000000000000000000000000000000000000005`

at effects, line 24, column 237, char 1905: expected "….1\",\"headers\":{\"⟨H⟩ost\":\"127.0.0.1:", got "….1\",\"headers\":{\"⟨C⟩ontent-Type\":\"ap…"

effects:

```diff
  ⋮
  <uuid>	Charlie SOC	\N	cfg-charlie-0000000000000000000000000000000000000000000000000003	ACME	fernet(https://soc.example.com/hook)	$.score	5.0	\N	\N	True	<ts>	1	\N	hookwise	\N	$.severity	high	
  ## table customer_webhook_delivery
  ## table delivery_outbox
- <uuid>	<uuid>	hookwise.process_webhook	{"config_id":"cfg-alpha-0000000000000000000000000000000000000000000000000001","data":{"heartbeat":{"status":0},"monitor":{"name":"web-1"}},"request_id":"<uuid>","source_ip":"127.0.0.1","headers":{"Host":"127.0.0.1:[..]","Connection":"close","Content-Type":"application/json","User-Agent":"hookwise-harness/1","Content-Length":"58"},"log_id":"<uuid>"}	dispatched	1	\N	<ts>	<ts>
+ <uuid>	<uuid>	hookwise.process_webhook	{"config_id":"cfg-alpha-0000000000000000000000000000000000000000000000000001","data":{"heartbeat":{"status":0},"monitor":{"name":"web-1"}},"request_id":"<uuid>","source_ip":"127.0.0.1","headers":{"Content-Type":"application/json","User-Agent":"hookwise-harness/1","Accept":"*/*","Host":"127.0.0.1:38773","Content-Length":"58"},"log_id":"<uuid>"}	dispatched	1	\N	<ts>	<ts>
  ## table endpoint_tag
  <uuid>	db	<ts>
  <uuid>	newtag	<ts>
  ⋮
  cfg-delta-000000000000000000000000000000000000000000000000000004	Delta archived	fernet(delta-bearer-token-0004)	\N	\N	\N	\N	\N	\N	\N	heartbeat.status	0	1	\N	\N	\N	\N	\N	\N	<ts>	\N	False	False	\N	\N	False	4	\N	False	True	False	OK	\N	\N	\N	\N	False	24	\N	\N	\N	60	True	5	1	300	False	<ts>	\N	60	\N	False	\N	\N	\N	True	True
  cfg-echo-0000000000000000000000000000000000000000000000000000005	Echo rotate	fernet(echo-bearer-token-0005)	\N	\N	\N	\N	\N	\N	\N	heartbeat.status	0	1	\N	\N	\N	\N	\N	\N	<ts>	\N	True	False	\N	\N	False	5	\N	False	True	False	OK	\N	\N	\N	\N	False	24	\N	\N	\N	60	True	5	1	300	False	\N	\N	60	\N	False	\N	\N	\N	True	True
  ## table webhook_log
- <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}	queued	\N	\N	<ts>	\N	{"Host": "127.0.0.1:[..]", "Connection": "close", "Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Content-Length": "58"}	\N	\N	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
- <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"rejected_body_sha256": "cb755fc252d5f15a58e660e781a8099fa5e0f3d84fba9d0f0356f6020a2cdf99", "rejected_body_bytes": 28, "preview": "{\"heartbeat\": {\"status\": 0}}", "preview_truncated": false}	failed	Missing Bearer Token	\N	<ts>	\N	{"Host": "127.0.0.1:[..]", "Connection": "close", "Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Content-Length": "28"}	\N	0.0	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	<ts>	\N	request_rejected	\N	\N	\N	\N	\N
+ <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}	queued	\N	\N	<ts>	\N	{"Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Accept": "*/*", "Host": "127.0.0.1:38773", "Content-Length": "58"}	\N	\N	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
+ <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"rejected_body_sha256": "cb755fc252d5f15a58e660e781a8099fa5e0f3d84fba9d0f0356f6020a2cdf99", "rejected_body_bytes": 28, "preview": "{\"heartbeat\": {\"status\": 0}}", "preview_truncated": false}	failed	Missing Bearer Token	\N	<ts>	\N	{"Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Accept": "*/*", "Host": "127.0.0.1:38773", "Content-Length": "28"}	\N	0.0	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	<ts>	\N	request_rejected	\N	\N	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	req-0000	{"heartbeat": {"status": 0}, "monitor": {"name": "web-0"}, "msg": "\u00dcn\u00efc\u00f8d\u00e9 \u2713"}	processed	\N	1000	<ts>	create	{"Content-Type": "application/json"}	\N	\N	203.0.113.7	0	\N	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	req-0001	{"heartbeat": {"status": 1}, "monitor": {"name": "web-1"}, "msg": "\u00dcn\u00efc\u00f8d\u00e9 \u2713"}	failed	\N	\N	<ts>	\N	{"Content-Type": "application/json"}	\N	\N	203.0.113.7	0	\N	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	req-0002	{"heartbeat": {"status": 0}, "monitor": {"name": "web-2"}, "msg": "\u00dcn\u00efc\u00f8d\u00e9 \u2713"}	dlq	\N	\N	<ts>	\N	{"Content-Type": "application/json"}	\N	\N	203.0.113.7	0	\N	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
  ⋮
  hookwise:user-sessions:[..] set expiring ["OhC8y2r430-aMBrUptIIh8vPavtwh3oxprczk6MAsCw"]
  hookwise:user-sessions:[..] set expiring ["MWhvYLqcs91atC1oyuaEJ46XxnwGJktwiuxtdjZf5BM"]
  ## queued jobs
- {"args": ["cfg-alpha-0000000000000000000000000000000000000000000000000001", {"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}, "[..]"], "kwargs": {"headers": {"Connection": "close", "Content-Length": "58", "Content-Type": "application/json", "Host": "127.0.0.1:[..]", "User-Agent": "hookwise-harness/1"}, "log_id": "[..]", "source_ip": "127.0.0.1"}, "task": "hookwise.process_webhook"}
+ {"args": ["cfg-alpha-0000000000000000000000000000000000000000000000000001", {"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}, "[..]"], "kwargs": {"headers": {"Accept": "*/*", "Content-Length": "58", "Content-Type": "application/json", "Host": "127.0.0.1:38773", "User-Agent": "hookwise-harness/1"}, "log_id": "[..]", "source_ip": "127.0.0.1"}, "task": "hookwise.process_webhook"}
```

### 225-pin-viewer

Arguments: `POST /endpoint/toggle-pin/cfg-echo-0000000000000000000000000000000000000000000000000000005`

at effects, line 25, column 237, char 2057: expected "….1\",\"headers\":{\"⟨H⟩ost\":\"127.0.0.1:", got "….1\",\"headers\":{\"⟨C⟩ontent-Type\":\"ap…"

effects:

```diff
  ⋮
  <uuid>	Charlie SOC	\N	cfg-charlie-0000000000000000000000000000000000000000000000000003	ACME	fernet(https://soc.example.com/hook)	$.score	5.0	\N	\N	True	<ts>	1	\N	hookwise	\N	$.severity	high	
  ## table customer_webhook_delivery
  ## table delivery_outbox
- <uuid>	<uuid>	hookwise.process_webhook	{"config_id":"cfg-alpha-0000000000000000000000000000000000000000000000000001","data":{"heartbeat":{"status":0},"monitor":{"name":"web-1"}},"request_id":"<uuid>","source_ip":"127.0.0.1","headers":{"Host":"127.0.0.1:[..]","Connection":"close","Content-Type":"application/json","User-Agent":"hookwise-harness/1","Content-Length":"58"},"log_id":"<uuid>"}	dispatched	1	\N	<ts>	<ts>
+ <uuid>	<uuid>	hookwise.process_webhook	{"config_id":"cfg-alpha-0000000000000000000000000000000000000000000000000001","data":{"heartbeat":{"status":0},"monitor":{"name":"web-1"}},"request_id":"<uuid>","source_ip":"127.0.0.1","headers":{"Content-Type":"application/json","User-Agent":"hookwise-harness/1","Accept":"*/*","Host":"127.0.0.1:38773","Content-Length":"58"},"log_id":"<uuid>"}	dispatched	1	\N	<ts>	<ts>
  ## table endpoint_tag
  <uuid>	db	<ts>
  <uuid>	newtag	<ts>
  ⋮
  cfg-delta-000000000000000000000000000000000000000000000000000004	Delta archived	fernet(delta-bearer-token-0004)	\N	\N	\N	\N	\N	\N	\N	heartbeat.status	0	1	\N	\N	\N	\N	\N	\N	<ts>	\N	False	False	\N	\N	False	4	\N	False	True	False	OK	\N	\N	\N	\N	False	24	\N	\N	\N	60	True	5	1	300	False	<ts>	\N	60	\N	False	\N	\N	\N	True	True
  cfg-echo-0000000000000000000000000000000000000000000000000000005	Echo rotate	fernet(echo-bearer-token-0005)	\N	\N	\N	\N	\N	\N	\N	heartbeat.status	0	1	\N	\N	\N	\N	\N	\N	<ts>	\N	True	False	\N	\N	False	5	\N	False	True	False	OK	\N	\N	\N	\N	False	24	\N	\N	\N	60	True	5	1	300	False	\N	\N	60	\N	False	\N	\N	\N	True	True
  ## table webhook_log
- <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}	queued	\N	\N	<ts>	\N	{"Host": "127.0.0.1:[..]", "Connection": "close", "Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Content-Length": "58"}	\N	\N	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
- <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"rejected_body_sha256": "cb755fc252d5f15a58e660e781a8099fa5e0f3d84fba9d0f0356f6020a2cdf99", "rejected_body_bytes": 28, "preview": "{\"heartbeat\": {\"status\": 0}}", "preview_truncated": false}	failed	Missing Bearer Token	\N	<ts>	\N	{"Host": "127.0.0.1:[..]", "Connection": "close", "Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Content-Length": "28"}	\N	0.0	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	<ts>	\N	request_rejected	\N	\N	\N	\N	\N
+ <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}	queued	\N	\N	<ts>	\N	{"Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Accept": "*/*", "Host": "127.0.0.1:38773", "Content-Length": "58"}	\N	\N	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
+ <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"rejected_body_sha256": "cb755fc252d5f15a58e660e781a8099fa5e0f3d84fba9d0f0356f6020a2cdf99", "rejected_body_bytes": 28, "preview": "{\"heartbeat\": {\"status\": 0}}", "preview_truncated": false}	failed	Missing Bearer Token	\N	<ts>	\N	{"Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Accept": "*/*", "Host": "127.0.0.1:38773", "Content-Length": "28"}	\N	0.0	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	<ts>	\N	request_rejected	\N	\N	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	req-0000	{"heartbeat": {"status": 0}, "monitor": {"name": "web-0"}, "msg": "\u00dcn\u00efc\u00f8d\u00e9 \u2713"}	processed	\N	1000	<ts>	create	{"Content-Type": "application/json"}	\N	\N	203.0.113.7	0	\N	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	req-0001	{"heartbeat": {"status": 1}, "monitor": {"name": "web-1"}, "msg": "\u00dcn\u00efc\u00f8d\u00e9 \u2713"}	failed	\N	\N	<ts>	\N	{"Content-Type": "application/json"}	\N	\N	203.0.113.7	0	\N	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	req-0002	{"heartbeat": {"status": 0}, "monitor": {"name": "web-2"}, "msg": "\u00dcn\u00efc\u00f8d\u00e9 \u2713"}	dlq	\N	\N	<ts>	\N	{"Content-Type": "application/json"}	\N	\N	203.0.113.7	0	\N	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
  ⋮
  hookwise:user-sessions:[..] set expiring ["OhC8y2r430-aMBrUptIIh8vPavtwh3oxprczk6MAsCw"]
  hookwise:user-sessions:[..] set expiring ["MWhvYLqcs91atC1oyuaEJ46XxnwGJktwiuxtdjZf5BM"]
  ## queued jobs
- {"args": ["cfg-alpha-0000000000000000000000000000000000000000000000000001", {"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}, "[..]"], "kwargs": {"headers": {"Connection": "close", "Content-Length": "58", "Content-Type": "application/json", "Host": "127.0.0.1:[..]", "User-Agent": "hookwise-harness/1"}, "log_id": "[..]", "source_ip": "127.0.0.1"}, "task": "hookwise.process_webhook"}
+ {"args": ["cfg-alpha-0000000000000000000000000000000000000000000000000001", {"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}, "[..]"], "kwargs": {"headers": {"Accept": "*/*", "Content-Length": "58", "Content-Type": "application/json", "Host": "127.0.0.1:38773", "User-Agent": "hookwise-harness/1"}, "log_id": "[..]", "source_ip": "127.0.0.1"}, "task": "hookwise.process_webhook"}
```

### 226-pin-missing

Arguments: `POST /endpoint/toggle-pin/cfg-missing`

at effects, line 25, column 237, char 2057: expected "….1\",\"headers\":{\"⟨H⟩ost\":\"127.0.0.1:", got "….1\",\"headers\":{\"⟨C⟩ontent-Type\":\"ap…"

effects:

```diff
  ⋮
  <uuid>	Charlie SOC	\N	cfg-charlie-0000000000000000000000000000000000000000000000000003	ACME	fernet(https://soc.example.com/hook)	$.score	5.0	\N	\N	True	<ts>	1	\N	hookwise	\N	$.severity	high	
  ## table customer_webhook_delivery
  ## table delivery_outbox
- <uuid>	<uuid>	hookwise.process_webhook	{"config_id":"cfg-alpha-0000000000000000000000000000000000000000000000000001","data":{"heartbeat":{"status":0},"monitor":{"name":"web-1"}},"request_id":"<uuid>","source_ip":"127.0.0.1","headers":{"Host":"127.0.0.1:[..]","Connection":"close","Content-Type":"application/json","User-Agent":"hookwise-harness/1","Content-Length":"58"},"log_id":"<uuid>"}	dispatched	1	\N	<ts>	<ts>
+ <uuid>	<uuid>	hookwise.process_webhook	{"config_id":"cfg-alpha-0000000000000000000000000000000000000000000000000001","data":{"heartbeat":{"status":0},"monitor":{"name":"web-1"}},"request_id":"<uuid>","source_ip":"127.0.0.1","headers":{"Content-Type":"application/json","User-Agent":"hookwise-harness/1","Accept":"*/*","Host":"127.0.0.1:38773","Content-Length":"58"},"log_id":"<uuid>"}	dispatched	1	\N	<ts>	<ts>
  ## table endpoint_tag
  <uuid>	db	<ts>
  <uuid>	newtag	<ts>
  ⋮
  cfg-delta-000000000000000000000000000000000000000000000000000004	Delta archived	fernet(delta-bearer-token-0004)	\N	\N	\N	\N	\N	\N	\N	heartbeat.status	0	1	\N	\N	\N	\N	\N	\N	<ts>	\N	False	False	\N	\N	False	4	\N	False	True	False	OK	\N	\N	\N	\N	False	24	\N	\N	\N	60	True	5	1	300	False	<ts>	\N	60	\N	False	\N	\N	\N	True	True
  cfg-echo-0000000000000000000000000000000000000000000000000000005	Echo rotate	fernet(echo-bearer-token-0005)	\N	\N	\N	\N	\N	\N	\N	heartbeat.status	0	1	\N	\N	\N	\N	\N	\N	<ts>	\N	True	False	\N	\N	False	5	\N	False	True	False	OK	\N	\N	\N	\N	False	24	\N	\N	\N	60	True	5	1	300	False	\N	\N	60	\N	False	\N	\N	\N	True	True
  ## table webhook_log
- <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}	queued	\N	\N	<ts>	\N	{"Host": "127.0.0.1:[..]", "Connection": "close", "Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Content-Length": "58"}	\N	\N	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
- <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"rejected_body_sha256": "cb755fc252d5f15a58e660e781a8099fa5e0f3d84fba9d0f0356f6020a2cdf99", "rejected_body_bytes": 28, "preview": "{\"heartbeat\": {\"status\": 0}}", "preview_truncated": false}	failed	Missing Bearer Token	\N	<ts>	\N	{"Host": "127.0.0.1:[..]", "Connection": "close", "Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Content-Length": "28"}	\N	0.0	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	<ts>	\N	request_rejected	\N	\N	\N	\N	\N
+ <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}	queued	\N	\N	<ts>	\N	{"Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Accept": "*/*", "Host": "127.0.0.1:38773", "Content-Length": "58"}	\N	\N	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
+ <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"rejected_body_sha256": "cb755fc252d5f15a58e660e781a8099fa5e0f3d84fba9d0f0356f6020a2cdf99", "rejected_body_bytes": 28, "preview": "{\"heartbeat\": {\"status\": 0}}", "preview_truncated": false}	failed	Missing Bearer Token	\N	<ts>	\N	{"Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Accept": "*/*", "Host": "127.0.0.1:38773", "Content-Length": "28"}	\N	0.0	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	<ts>	\N	request_rejected	\N	\N	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	req-0000	{"heartbeat": {"status": 0}, "monitor": {"name": "web-0"}, "msg": "\u00dcn\u00efc\u00f8d\u00e9 \u2713"}	processed	\N	1000	<ts>	create	{"Content-Type": "application/json"}	\N	\N	203.0.113.7	0	\N	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	req-0001	{"heartbeat": {"status": 1}, "monitor": {"name": "web-1"}, "msg": "\u00dcn\u00efc\u00f8d\u00e9 \u2713"}	failed	\N	\N	<ts>	\N	{"Content-Type": "application/json"}	\N	\N	203.0.113.7	0	\N	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	req-0002	{"heartbeat": {"status": 0}, "monitor": {"name": "web-2"}, "msg": "\u00dcn\u00efc\u00f8d\u00e9 \u2713"}	dlq	\N	\N	<ts>	\N	{"Content-Type": "application/json"}	\N	\N	203.0.113.7	0	\N	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
  ⋮
  hookwise:user-sessions:[..] set expiring ["OhC8y2r430-aMBrUptIIh8vPavtwh3oxprczk6MAsCw"]
  hookwise:user-sessions:[..] set expiring ["MWhvYLqcs91atC1oyuaEJ46XxnwGJktwiuxtdjZf5BM"]
  ## queued jobs
- {"args": ["cfg-alpha-0000000000000000000000000000000000000000000000000001", {"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}, "[..]"], "kwargs": {"headers": {"Connection": "close", "Content-Length": "58", "Content-Type": "application/json", "Host": "127.0.0.1:[..]", "User-Agent": "hookwise-harness/1"}, "log_id": "[..]", "source_ip": "127.0.0.1"}, "task": "hookwise.process_webhook"}
+ {"args": ["cfg-alpha-0000000000000000000000000000000000000000000000000001", {"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}, "[..]"], "kwargs": {"headers": {"Accept": "*/*", "Content-Length": "58", "Content-Type": "application/json", "Host": "127.0.0.1:38773", "User-Agent": "hookwise-harness/1"}, "log_id": "[..]", "source_ip": "127.0.0.1"}, "task": "hookwise.process_webhook"}
```

### 227-reorder-empty

Arguments: `POST /endpoint/reorder`

at effects, line 25, column 237, char 2057: expected "….1\",\"headers\":{\"⟨H⟩ost\":\"127.0.0.1:", got "….1\",\"headers\":{\"⟨C⟩ontent-Type\":\"ap…"

effects:

```diff
  ⋮
  <uuid>	Charlie SOC	\N	cfg-charlie-0000000000000000000000000000000000000000000000000003	ACME	fernet(https://soc.example.com/hook)	$.score	5.0	\N	\N	True	<ts>	1	\N	hookwise	\N	$.severity	high	
  ## table customer_webhook_delivery
  ## table delivery_outbox
- <uuid>	<uuid>	hookwise.process_webhook	{"config_id":"cfg-alpha-0000000000000000000000000000000000000000000000000001","data":{"heartbeat":{"status":0},"monitor":{"name":"web-1"}},"request_id":"<uuid>","source_ip":"127.0.0.1","headers":{"Host":"127.0.0.1:[..]","Connection":"close","Content-Type":"application/json","User-Agent":"hookwise-harness/1","Content-Length":"58"},"log_id":"<uuid>"}	dispatched	1	\N	<ts>	<ts>
+ <uuid>	<uuid>	hookwise.process_webhook	{"config_id":"cfg-alpha-0000000000000000000000000000000000000000000000000001","data":{"heartbeat":{"status":0},"monitor":{"name":"web-1"}},"request_id":"<uuid>","source_ip":"127.0.0.1","headers":{"Content-Type":"application/json","User-Agent":"hookwise-harness/1","Accept":"*/*","Host":"127.0.0.1:38773","Content-Length":"58"},"log_id":"<uuid>"}	dispatched	1	\N	<ts>	<ts>
  ## table endpoint_tag
  <uuid>	db	<ts>
  <uuid>	newtag	<ts>
  ⋮
  cfg-delta-000000000000000000000000000000000000000000000000000004	Delta archived	fernet(delta-bearer-token-0004)	\N	\N	\N	\N	\N	\N	\N	heartbeat.status	0	1	\N	\N	\N	\N	\N	\N	<ts>	\N	False	False	\N	\N	False	4	\N	False	True	False	OK	\N	\N	\N	\N	False	24	\N	\N	\N	60	True	5	1	300	False	<ts>	\N	60	\N	False	\N	\N	\N	True	True
  cfg-echo-0000000000000000000000000000000000000000000000000000005	Echo rotate	fernet(echo-bearer-token-0005)	\N	\N	\N	\N	\N	\N	\N	heartbeat.status	0	1	\N	\N	\N	\N	\N	\N	<ts>	\N	True	False	\N	\N	False	5	\N	False	True	False	OK	\N	\N	\N	\N	False	24	\N	\N	\N	60	True	5	1	300	False	\N	\N	60	\N	False	\N	\N	\N	True	True
  ## table webhook_log
- <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}	queued	\N	\N	<ts>	\N	{"Host": "127.0.0.1:[..]", "Connection": "close", "Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Content-Length": "58"}	\N	\N	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
- <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"rejected_body_sha256": "cb755fc252d5f15a58e660e781a8099fa5e0f3d84fba9d0f0356f6020a2cdf99", "rejected_body_bytes": 28, "preview": "{\"heartbeat\": {\"status\": 0}}", "preview_truncated": false}	failed	Missing Bearer Token	\N	<ts>	\N	{"Host": "127.0.0.1:[..]", "Connection": "close", "Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Content-Length": "28"}	\N	0.0	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	<ts>	\N	request_rejected	\N	\N	\N	\N	\N
+ <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}	queued	\N	\N	<ts>	\N	{"Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Accept": "*/*", "Host": "127.0.0.1:38773", "Content-Length": "58"}	\N	\N	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
+ <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"rejected_body_sha256": "cb755fc252d5f15a58e660e781a8099fa5e0f3d84fba9d0f0356f6020a2cdf99", "rejected_body_bytes": 28, "preview": "{\"heartbeat\": {\"status\": 0}}", "preview_truncated": false}	failed	Missing Bearer Token	\N	<ts>	\N	{"Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Accept": "*/*", "Host": "127.0.0.1:38773", "Content-Length": "28"}	\N	0.0	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	<ts>	\N	request_rejected	\N	\N	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	req-0000	{"heartbeat": {"status": 0}, "monitor": {"name": "web-0"}, "msg": "\u00dcn\u00efc\u00f8d\u00e9 \u2713"}	processed	\N	1000	<ts>	create	{"Content-Type": "application/json"}	\N	\N	203.0.113.7	0	\N	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	req-0001	{"heartbeat": {"status": 1}, "monitor": {"name": "web-1"}, "msg": "\u00dcn\u00efc\u00f8d\u00e9 \u2713"}	failed	\N	\N	<ts>	\N	{"Content-Type": "application/json"}	\N	\N	203.0.113.7	0	\N	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	req-0002	{"heartbeat": {"status": 0}, "monitor": {"name": "web-2"}, "msg": "\u00dcn\u00efc\u00f8d\u00e9 \u2713"}	dlq	\N	\N	<ts>	\N	{"Content-Type": "application/json"}	\N	\N	203.0.113.7	0	\N	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
  ⋮
  hookwise:user-sessions:[..] set expiring ["OhC8y2r430-aMBrUptIIh8vPavtwh3oxprczk6MAsCw"]
  hookwise:user-sessions:[..] set expiring ["MWhvYLqcs91atC1oyuaEJ46XxnwGJktwiuxtdjZf5BM"]
  ## queued jobs
- {"args": ["cfg-alpha-0000000000000000000000000000000000000000000000000001", {"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}, "[..]"], "kwargs": {"headers": {"Connection": "close", "Content-Length": "58", "Content-Type": "application/json", "Host": "127.0.0.1:[..]", "User-Agent": "hookwise-harness/1"}, "log_id": "[..]", "source_ip": "127.0.0.1"}, "task": "hookwise.process_webhook"}
+ {"args": ["cfg-alpha-0000000000000000000000000000000000000000000000000001", {"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}, "[..]"], "kwargs": {"headers": {"Accept": "*/*", "Content-Length": "58", "Content-Type": "application/json", "Host": "127.0.0.1:38773", "User-Agent": "hookwise-harness/1"}, "log_id": "[..]", "source_ip": "127.0.0.1"}, "task": "hookwise.process_webhook"}
```

### 228-reorder-duplicates

Arguments: `POST /endpoint/reorder`

at effects, line 25, column 237, char 2057: expected "….1\",\"headers\":{\"⟨H⟩ost\":\"127.0.0.1:", got "….1\",\"headers\":{\"⟨C⟩ontent-Type\":\"ap…"

effects:

```diff
  ⋮
  <uuid>	Charlie SOC	\N	cfg-charlie-0000000000000000000000000000000000000000000000000003	ACME	fernet(https://soc.example.com/hook)	$.score	5.0	\N	\N	True	<ts>	1	\N	hookwise	\N	$.severity	high	
  ## table customer_webhook_delivery
  ## table delivery_outbox
- <uuid>	<uuid>	hookwise.process_webhook	{"config_id":"cfg-alpha-0000000000000000000000000000000000000000000000000001","data":{"heartbeat":{"status":0},"monitor":{"name":"web-1"}},"request_id":"<uuid>","source_ip":"127.0.0.1","headers":{"Host":"127.0.0.1:[..]","Connection":"close","Content-Type":"application/json","User-Agent":"hookwise-harness/1","Content-Length":"58"},"log_id":"<uuid>"}	dispatched	1	\N	<ts>	<ts>
+ <uuid>	<uuid>	hookwise.process_webhook	{"config_id":"cfg-alpha-0000000000000000000000000000000000000000000000000001","data":{"heartbeat":{"status":0},"monitor":{"name":"web-1"}},"request_id":"<uuid>","source_ip":"127.0.0.1","headers":{"Content-Type":"application/json","User-Agent":"hookwise-harness/1","Accept":"*/*","Host":"127.0.0.1:38773","Content-Length":"58"},"log_id":"<uuid>"}	dispatched	1	\N	<ts>	<ts>
  ## table endpoint_tag
  <uuid>	db	<ts>
  <uuid>	newtag	<ts>
  ⋮
  cfg-delta-000000000000000000000000000000000000000000000000000004	Delta archived	fernet(delta-bearer-token-0004)	\N	\N	\N	\N	\N	\N	\N	heartbeat.status	0	1	\N	\N	\N	\N	\N	\N	<ts>	\N	False	False	\N	\N	False	4	\N	False	True	False	OK	\N	\N	\N	\N	False	24	\N	\N	\N	60	True	5	1	300	False	<ts>	\N	60	\N	False	\N	\N	\N	True	True
  cfg-echo-0000000000000000000000000000000000000000000000000000005	Echo rotate	fernet(echo-bearer-token-0005)	\N	\N	\N	\N	\N	\N	\N	heartbeat.status	0	1	\N	\N	\N	\N	\N	\N	<ts>	\N	True	False	\N	\N	False	5	\N	False	True	False	OK	\N	\N	\N	\N	False	24	\N	\N	\N	60	True	5	1	300	False	\N	\N	60	\N	False	\N	\N	\N	True	True
  ## table webhook_log
- <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}	queued	\N	\N	<ts>	\N	{"Host": "127.0.0.1:[..]", "Connection": "close", "Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Content-Length": "58"}	\N	\N	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
- <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"rejected_body_sha256": "cb755fc252d5f15a58e660e781a8099fa5e0f3d84fba9d0f0356f6020a2cdf99", "rejected_body_bytes": 28, "preview": "{\"heartbeat\": {\"status\": 0}}", "preview_truncated": false}	failed	Missing Bearer Token	\N	<ts>	\N	{"Host": "127.0.0.1:[..]", "Connection": "close", "Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Content-Length": "28"}	\N	0.0	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	<ts>	\N	request_rejected	\N	\N	\N	\N	\N
+ <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}	queued	\N	\N	<ts>	\N	{"Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Accept": "*/*", "Host": "127.0.0.1:38773", "Content-Length": "58"}	\N	\N	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
+ <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"rejected_body_sha256": "cb755fc252d5f15a58e660e781a8099fa5e0f3d84fba9d0f0356f6020a2cdf99", "rejected_body_bytes": 28, "preview": "{\"heartbeat\": {\"status\": 0}}", "preview_truncated": false}	failed	Missing Bearer Token	\N	<ts>	\N	{"Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Accept": "*/*", "Host": "127.0.0.1:38773", "Content-Length": "28"}	\N	0.0	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	<ts>	\N	request_rejected	\N	\N	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	req-0000	{"heartbeat": {"status": 0}, "monitor": {"name": "web-0"}, "msg": "\u00dcn\u00efc\u00f8d\u00e9 \u2713"}	processed	\N	1000	<ts>	create	{"Content-Type": "application/json"}	\N	\N	203.0.113.7	0	\N	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	req-0001	{"heartbeat": {"status": 1}, "monitor": {"name": "web-1"}, "msg": "\u00dcn\u00efc\u00f8d\u00e9 \u2713"}	failed	\N	\N	<ts>	\N	{"Content-Type": "application/json"}	\N	\N	203.0.113.7	0	\N	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	req-0002	{"heartbeat": {"status": 0}, "monitor": {"name": "web-2"}, "msg": "\u00dcn\u00efc\u00f8d\u00e9 \u2713"}	dlq	\N	\N	<ts>	\N	{"Content-Type": "application/json"}	\N	\N	203.0.113.7	0	\N	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
  ⋮
  hookwise:user-sessions:[..] set expiring ["OhC8y2r430-aMBrUptIIh8vPavtwh3oxprczk6MAsCw"]
  hookwise:user-sessions:[..] set expiring ["MWhvYLqcs91atC1oyuaEJ46XxnwGJktwiuxtdjZf5BM"]
  ## queued jobs
- {"args": ["cfg-alpha-0000000000000000000000000000000000000000000000000001", {"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}, "[..]"], "kwargs": {"headers": {"Connection": "close", "Content-Length": "58", "Content-Type": "application/json", "Host": "127.0.0.1:[..]", "User-Agent": "hookwise-harness/1"}, "log_id": "[..]", "source_ip": "127.0.0.1"}, "task": "hookwise.process_webhook"}
+ {"args": ["cfg-alpha-0000000000000000000000000000000000000000000000000001", {"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}, "[..]"], "kwargs": {"headers": {"Accept": "*/*", "Content-Length": "58", "Content-Type": "application/json", "Host": "127.0.0.1:38773", "User-Agent": "hookwise-harness/1"}, "log_id": "[..]", "source_ip": "127.0.0.1"}, "task": "hookwise.process_webhook"}
```

### 229-reorder-unknown

Arguments: `POST /endpoint/reorder`

at effects, line 25, column 237, char 2057: expected "….1\",\"headers\":{\"⟨H⟩ost\":\"127.0.0.1:", got "….1\",\"headers\":{\"⟨C⟩ontent-Type\":\"ap…"

effects:

```diff
  ⋮
  <uuid>	Charlie SOC	\N	cfg-charlie-0000000000000000000000000000000000000000000000000003	ACME	fernet(https://soc.example.com/hook)	$.score	5.0	\N	\N	True	<ts>	1	\N	hookwise	\N	$.severity	high	
  ## table customer_webhook_delivery
  ## table delivery_outbox
- <uuid>	<uuid>	hookwise.process_webhook	{"config_id":"cfg-alpha-0000000000000000000000000000000000000000000000000001","data":{"heartbeat":{"status":0},"monitor":{"name":"web-1"}},"request_id":"<uuid>","source_ip":"127.0.0.1","headers":{"Host":"127.0.0.1:[..]","Connection":"close","Content-Type":"application/json","User-Agent":"hookwise-harness/1","Content-Length":"58"},"log_id":"<uuid>"}	dispatched	1	\N	<ts>	<ts>
+ <uuid>	<uuid>	hookwise.process_webhook	{"config_id":"cfg-alpha-0000000000000000000000000000000000000000000000000001","data":{"heartbeat":{"status":0},"monitor":{"name":"web-1"}},"request_id":"<uuid>","source_ip":"127.0.0.1","headers":{"Content-Type":"application/json","User-Agent":"hookwise-harness/1","Accept":"*/*","Host":"127.0.0.1:38773","Content-Length":"58"},"log_id":"<uuid>"}	dispatched	1	\N	<ts>	<ts>
  ## table endpoint_tag
  <uuid>	db	<ts>
  <uuid>	newtag	<ts>
  ⋮
  cfg-delta-000000000000000000000000000000000000000000000000000004	Delta archived	fernet(delta-bearer-token-0004)	\N	\N	\N	\N	\N	\N	\N	heartbeat.status	0	1	\N	\N	\N	\N	\N	\N	<ts>	\N	False	False	\N	\N	False	4	\N	False	True	False	OK	\N	\N	\N	\N	False	24	\N	\N	\N	60	True	5	1	300	False	<ts>	\N	60	\N	False	\N	\N	\N	True	True
  cfg-echo-0000000000000000000000000000000000000000000000000000005	Echo rotate	fernet(echo-bearer-token-0005)	\N	\N	\N	\N	\N	\N	\N	heartbeat.status	0	1	\N	\N	\N	\N	\N	\N	<ts>	\N	True	False	\N	\N	False	5	\N	False	True	False	OK	\N	\N	\N	\N	False	24	\N	\N	\N	60	True	5	1	300	False	\N	\N	60	\N	False	\N	\N	\N	True	True
  ## table webhook_log
- <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}	queued	\N	\N	<ts>	\N	{"Host": "127.0.0.1:[..]", "Connection": "close", "Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Content-Length": "58"}	\N	\N	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
- <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"rejected_body_sha256": "cb755fc252d5f15a58e660e781a8099fa5e0f3d84fba9d0f0356f6020a2cdf99", "rejected_body_bytes": 28, "preview": "{\"heartbeat\": {\"status\": 0}}", "preview_truncated": false}	failed	Missing Bearer Token	\N	<ts>	\N	{"Host": "127.0.0.1:[..]", "Connection": "close", "Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Content-Length": "28"}	\N	0.0	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	<ts>	\N	request_rejected	\N	\N	\N	\N	\N
+ <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}	queued	\N	\N	<ts>	\N	{"Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Accept": "*/*", "Host": "127.0.0.1:38773", "Content-Length": "58"}	\N	\N	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
+ <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"rejected_body_sha256": "cb755fc252d5f15a58e660e781a8099fa5e0f3d84fba9d0f0356f6020a2cdf99", "rejected_body_bytes": 28, "preview": "{\"heartbeat\": {\"status\": 0}}", "preview_truncated": false}	failed	Missing Bearer Token	\N	<ts>	\N	{"Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Accept": "*/*", "Host": "127.0.0.1:38773", "Content-Length": "28"}	\N	0.0	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	<ts>	\N	request_rejected	\N	\N	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	req-0000	{"heartbeat": {"status": 0}, "monitor": {"name": "web-0"}, "msg": "\u00dcn\u00efc\u00f8d\u00e9 \u2713"}	processed	\N	1000	<ts>	create	{"Content-Type": "application/json"}	\N	\N	203.0.113.7	0	\N	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	req-0001	{"heartbeat": {"status": 1}, "monitor": {"name": "web-1"}, "msg": "\u00dcn\u00efc\u00f8d\u00e9 \u2713"}	failed	\N	\N	<ts>	\N	{"Content-Type": "application/json"}	\N	\N	203.0.113.7	0	\N	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	req-0002	{"heartbeat": {"status": 0}, "monitor": {"name": "web-2"}, "msg": "\u00dcn\u00efc\u00f8d\u00e9 \u2713"}	dlq	\N	\N	<ts>	\N	{"Content-Type": "application/json"}	\N	\N	203.0.113.7	0	\N	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
  ⋮
  hookwise:user-sessions:[..] set expiring ["OhC8y2r430-aMBrUptIIh8vPavtwh3oxprczk6MAsCw"]
  hookwise:user-sessions:[..] set expiring ["MWhvYLqcs91atC1oyuaEJ46XxnwGJktwiuxtdjZf5BM"]
  ## queued jobs
- {"args": ["cfg-alpha-0000000000000000000000000000000000000000000000000001", {"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}, "[..]"], "kwargs": {"headers": {"Connection": "close", "Content-Length": "58", "Content-Type": "application/json", "Host": "127.0.0.1:[..]", "User-Agent": "hookwise-harness/1"}, "log_id": "[..]", "source_ip": "127.0.0.1"}, "task": "hookwise.process_webhook"}
+ {"args": ["cfg-alpha-0000000000000000000000000000000000000000000000000001", {"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}, "[..]"], "kwargs": {"headers": {"Accept": "*/*", "Content-Length": "58", "Content-Type": "application/json", "Host": "127.0.0.1:38773", "User-Agent": "hookwise-harness/1"}, "log_id": "[..]", "source_ip": "127.0.0.1"}, "task": "hookwise.process_webhook"}
```

### 230-reorder-happy

Arguments: `POST /endpoint/reorder`

at effects, line 25, column 237, char 2057: expected "….1\",\"headers\":{\"⟨H⟩ost\":\"127.0.0.1:", got "….1\",\"headers\":{\"⟨C⟩ontent-Type\":\"ap…"

effects:

```diff
  ⋮
  <uuid>	Charlie SOC	\N	cfg-charlie-0000000000000000000000000000000000000000000000000003	ACME	fernet(https://soc.example.com/hook)	$.score	5.0	\N	\N	True	<ts>	1	\N	hookwise	\N	$.severity	high	
  ## table customer_webhook_delivery
  ## table delivery_outbox
- <uuid>	<uuid>	hookwise.process_webhook	{"config_id":"cfg-alpha-0000000000000000000000000000000000000000000000000001","data":{"heartbeat":{"status":0},"monitor":{"name":"web-1"}},"request_id":"<uuid>","source_ip":"127.0.0.1","headers":{"Host":"127.0.0.1:[..]","Connection":"close","Content-Type":"application/json","User-Agent":"hookwise-harness/1","Content-Length":"58"},"log_id":"<uuid>"}	dispatched	1	\N	<ts>	<ts>
+ <uuid>	<uuid>	hookwise.process_webhook	{"config_id":"cfg-alpha-0000000000000000000000000000000000000000000000000001","data":{"heartbeat":{"status":0},"monitor":{"name":"web-1"}},"request_id":"<uuid>","source_ip":"127.0.0.1","headers":{"Content-Type":"application/json","User-Agent":"hookwise-harness/1","Accept":"*/*","Host":"127.0.0.1:38773","Content-Length":"58"},"log_id":"<uuid>"}	dispatched	1	\N	<ts>	<ts>
  ## table endpoint_tag
  <uuid>	db	<ts>
  <uuid>	newtag	<ts>
  ⋮
  cfg-delta-000000000000000000000000000000000000000000000000000004	Delta archived	fernet(delta-bearer-token-0004)	\N	\N	\N	\N	\N	\N	\N	heartbeat.status	0	1	\N	\N	\N	\N	\N	\N	<ts>	\N	False	False	\N	\N	False	2	\N	False	True	False	OK	\N	\N	\N	\N	False	24	\N	\N	\N	60	True	5	1	300	False	<ts>	\N	60	\N	False	\N	\N	\N	True	True
  cfg-echo-0000000000000000000000000000000000000000000000000000005	Echo rotate	fernet(echo-bearer-token-0005)	\N	\N	\N	\N	\N	\N	\N	heartbeat.status	0	1	\N	\N	\N	\N	\N	\N	<ts>	\N	True	False	\N	\N	False	0	\N	False	True	False	OK	\N	\N	\N	\N	False	24	\N	\N	\N	60	True	5	1	300	False	\N	\N	60	\N	False	\N	\N	\N	True	True
  ## table webhook_log
- <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}	queued	\N	\N	<ts>	\N	{"Host": "127.0.0.1:[..]", "Connection": "close", "Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Content-Length": "58"}	\N	\N	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
- <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"rejected_body_sha256": "cb755fc252d5f15a58e660e781a8099fa5e0f3d84fba9d0f0356f6020a2cdf99", "rejected_body_bytes": 28, "preview": "{\"heartbeat\": {\"status\": 0}}", "preview_truncated": false}	failed	Missing Bearer Token	\N	<ts>	\N	{"Host": "127.0.0.1:[..]", "Connection": "close", "Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Content-Length": "28"}	\N	0.0	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	<ts>	\N	request_rejected	\N	\N	\N	\N	\N
+ <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}	queued	\N	\N	<ts>	\N	{"Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Accept": "*/*", "Host": "127.0.0.1:38773", "Content-Length": "58"}	\N	\N	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
+ <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"rejected_body_sha256": "cb755fc252d5f15a58e660e781a8099fa5e0f3d84fba9d0f0356f6020a2cdf99", "rejected_body_bytes": 28, "preview": "{\"heartbeat\": {\"status\": 0}}", "preview_truncated": false}	failed	Missing Bearer Token	\N	<ts>	\N	{"Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Accept": "*/*", "Host": "127.0.0.1:38773", "Content-Length": "28"}	\N	0.0	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	<ts>	\N	request_rejected	\N	\N	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	req-0000	{"heartbeat": {"status": 0}, "monitor": {"name": "web-0"}, "msg": "\u00dcn\u00efc\u00f8d\u00e9 \u2713"}	processed	\N	1000	<ts>	create	{"Content-Type": "application/json"}	\N	\N	203.0.113.7	0	\N	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	req-0001	{"heartbeat": {"status": 1}, "monitor": {"name": "web-1"}, "msg": "\u00dcn\u00efc\u00f8d\u00e9 \u2713"}	failed	\N	\N	<ts>	\N	{"Content-Type": "application/json"}	\N	\N	203.0.113.7	0	\N	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	req-0002	{"heartbeat": {"status": 0}, "monitor": {"name": "web-2"}, "msg": "\u00dcn\u00efc\u00f8d\u00e9 \u2713"}	dlq	\N	\N	<ts>	\N	{"Content-Type": "application/json"}	\N	\N	203.0.113.7	0	\N	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
  ⋮
  hookwise:user-sessions:[..] set expiring ["OhC8y2r430-aMBrUptIIh8vPavtwh3oxprczk6MAsCw"]
  hookwise:user-sessions:[..] set expiring ["MWhvYLqcs91atC1oyuaEJ46XxnwGJktwiuxtdjZf5BM"]
  ## queued jobs
- {"args": ["cfg-alpha-0000000000000000000000000000000000000000000000000001", {"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}, "[..]"], "kwargs": {"headers": {"Connection": "close", "Content-Length": "58", "Content-Type": "application/json", "Host": "127.0.0.1:[..]", "User-Agent": "hookwise-harness/1"}, "log_id": "[..]", "source_ip": "127.0.0.1"}, "task": "hookwise.process_webhook"}
+ {"args": ["cfg-alpha-0000000000000000000000000000000000000000000000000001", {"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}, "[..]"], "kwargs": {"headers": {"Accept": "*/*", "Content-Length": "58", "Content-Type": "application/json", "Host": "127.0.0.1:38773", "User-Agent": "hookwise-harness/1"}, "log_id": "[..]", "source_ip": "127.0.0.1"}, "task": "hookwise.process_webhook"}
```

### 231-reorder-form-body

Arguments: `POST /endpoint/reorder`

at effects, line 25, column 237, char 2057: expected "….1\",\"headers\":{\"⟨H⟩ost\":\"127.0.0.1:", got "….1\",\"headers\":{\"⟨C⟩ontent-Type\":\"ap…"

effects:

```diff
  ⋮
  <uuid>	Charlie SOC	\N	cfg-charlie-0000000000000000000000000000000000000000000000000003	ACME	fernet(https://soc.example.com/hook)	$.score	5.0	\N	\N	True	<ts>	1	\N	hookwise	\N	$.severity	high	
  ## table customer_webhook_delivery
  ## table delivery_outbox
- <uuid>	<uuid>	hookwise.process_webhook	{"config_id":"cfg-alpha-0000000000000000000000000000000000000000000000000001","data":{"heartbeat":{"status":0},"monitor":{"name":"web-1"}},"request_id":"<uuid>","source_ip":"127.0.0.1","headers":{"Host":"127.0.0.1:[..]","Connection":"close","Content-Type":"application/json","User-Agent":"hookwise-harness/1","Content-Length":"58"},"log_id":"<uuid>"}	dispatched	1	\N	<ts>	<ts>
+ <uuid>	<uuid>	hookwise.process_webhook	{"config_id":"cfg-alpha-0000000000000000000000000000000000000000000000000001","data":{"heartbeat":{"status":0},"monitor":{"name":"web-1"}},"request_id":"<uuid>","source_ip":"127.0.0.1","headers":{"Content-Type":"application/json","User-Agent":"hookwise-harness/1","Accept":"*/*","Host":"127.0.0.1:38773","Content-Length":"58"},"log_id":"<uuid>"}	dispatched	1	\N	<ts>	<ts>
  ## table endpoint_tag
  <uuid>	db	<ts>
  <uuid>	newtag	<ts>
  ⋮
  cfg-delta-000000000000000000000000000000000000000000000000000004	Delta archived	fernet(delta-bearer-token-0004)	\N	\N	\N	\N	\N	\N	\N	heartbeat.status	0	1	\N	\N	\N	\N	\N	\N	<ts>	\N	False	False	\N	\N	False	2	\N	False	True	False	OK	\N	\N	\N	\N	False	24	\N	\N	\N	60	True	5	1	300	False	<ts>	\N	60	\N	False	\N	\N	\N	True	True
  cfg-echo-0000000000000000000000000000000000000000000000000000005	Echo rotate	fernet(echo-bearer-token-0005)	\N	\N	\N	\N	\N	\N	\N	heartbeat.status	0	1	\N	\N	\N	\N	\N	\N	<ts>	\N	True	False	\N	\N	False	0	\N	False	True	False	OK	\N	\N	\N	\N	False	24	\N	\N	\N	60	True	5	1	300	False	\N	\N	60	\N	False	\N	\N	\N	True	True
  ## table webhook_log
- <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}	queued	\N	\N	<ts>	\N	{"Host": "127.0.0.1:[..]", "Connection": "close", "Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Content-Length": "58"}	\N	\N	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
- <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"rejected_body_sha256": "cb755fc252d5f15a58e660e781a8099fa5e0f3d84fba9d0f0356f6020a2cdf99", "rejected_body_bytes": 28, "preview": "{\"heartbeat\": {\"status\": 0}}", "preview_truncated": false}	failed	Missing Bearer Token	\N	<ts>	\N	{"Host": "127.0.0.1:[..]", "Connection": "close", "Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Content-Length": "28"}	\N	0.0	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	<ts>	\N	request_rejected	\N	\N	\N	\N	\N
+ <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}	queued	\N	\N	<ts>	\N	{"Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Accept": "*/*", "Host": "127.0.0.1:38773", "Content-Length": "58"}	\N	\N	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
+ <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"rejected_body_sha256": "cb755fc252d5f15a58e660e781a8099fa5e0f3d84fba9d0f0356f6020a2cdf99", "rejected_body_bytes": 28, "preview": "{\"heartbeat\": {\"status\": 0}}", "preview_truncated": false}	failed	Missing Bearer Token	\N	<ts>	\N	{"Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Accept": "*/*", "Host": "127.0.0.1:38773", "Content-Length": "28"}	\N	0.0	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	<ts>	\N	request_rejected	\N	\N	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	req-0000	{"heartbeat": {"status": 0}, "monitor": {"name": "web-0"}, "msg": "\u00dcn\u00efc\u00f8d\u00e9 \u2713"}	processed	\N	1000	<ts>	create	{"Content-Type": "application/json"}	\N	\N	203.0.113.7	0	\N	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	req-0001	{"heartbeat": {"status": 1}, "monitor": {"name": "web-1"}, "msg": "\u00dcn\u00efc\u00f8d\u00e9 \u2713"}	failed	\N	\N	<ts>	\N	{"Content-Type": "application/json"}	\N	\N	203.0.113.7	0	\N	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	req-0002	{"heartbeat": {"status": 0}, "monitor": {"name": "web-2"}, "msg": "\u00dcn\u00efc\u00f8d\u00e9 \u2713"}	dlq	\N	\N	<ts>	\N	{"Content-Type": "application/json"}	\N	\N	203.0.113.7	0	\N	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
  ⋮
  hookwise:user-sessions:[..] set expiring ["OhC8y2r430-aMBrUptIIh8vPavtwh3oxprczk6MAsCw"]
  hookwise:user-sessions:[..] set expiring ["MWhvYLqcs91atC1oyuaEJ46XxnwGJktwiuxtdjZf5BM"]
  ## queued jobs
- {"args": ["cfg-alpha-0000000000000000000000000000000000000000000000000001", {"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}, "[..]"], "kwargs": {"headers": {"Connection": "close", "Content-Length": "58", "Content-Type": "application/json", "Host": "127.0.0.1:[..]", "User-Agent": "hookwise-harness/1"}, "log_id": "[..]", "source_ip": "127.0.0.1"}, "task": "hookwise.process_webhook"}
+ {"args": ["cfg-alpha-0000000000000000000000000000000000000000000000000001", {"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}, "[..]"], "kwargs": {"headers": {"Accept": "*/*", "Content-Length": "58", "Content-Type": "application/json", "Host": "127.0.0.1:38773", "User-Agent": "hookwise-harness/1"}, "log_id": "[..]", "source_ip": "127.0.0.1"}, "task": "hookwise.process_webhook"}
```

### 232-reorder-bad-json

Arguments: `POST /endpoint/reorder`

at effects, line 25, column 237, char 2057: expected "….1\",\"headers\":{\"⟨H⟩ost\":\"127.0.0.1:", got "….1\",\"headers\":{\"⟨C⟩ontent-Type\":\"ap…"

effects:

```diff
  ⋮
  <uuid>	Charlie SOC	\N	cfg-charlie-0000000000000000000000000000000000000000000000000003	ACME	fernet(https://soc.example.com/hook)	$.score	5.0	\N	\N	True	<ts>	1	\N	hookwise	\N	$.severity	high	
  ## table customer_webhook_delivery
  ## table delivery_outbox
- <uuid>	<uuid>	hookwise.process_webhook	{"config_id":"cfg-alpha-0000000000000000000000000000000000000000000000000001","data":{"heartbeat":{"status":0},"monitor":{"name":"web-1"}},"request_id":"<uuid>","source_ip":"127.0.0.1","headers":{"Host":"127.0.0.1:[..]","Connection":"close","Content-Type":"application/json","User-Agent":"hookwise-harness/1","Content-Length":"58"},"log_id":"<uuid>"}	dispatched	1	\N	<ts>	<ts>
+ <uuid>	<uuid>	hookwise.process_webhook	{"config_id":"cfg-alpha-0000000000000000000000000000000000000000000000000001","data":{"heartbeat":{"status":0},"monitor":{"name":"web-1"}},"request_id":"<uuid>","source_ip":"127.0.0.1","headers":{"Content-Type":"application/json","User-Agent":"hookwise-harness/1","Accept":"*/*","Host":"127.0.0.1:38773","Content-Length":"58"},"log_id":"<uuid>"}	dispatched	1	\N	<ts>	<ts>
  ## table endpoint_tag
  <uuid>	db	<ts>
  <uuid>	newtag	<ts>
  ⋮
  cfg-delta-000000000000000000000000000000000000000000000000000004	Delta archived	fernet(delta-bearer-token-0004)	\N	\N	\N	\N	\N	\N	\N	heartbeat.status	0	1	\N	\N	\N	\N	\N	\N	<ts>	\N	False	False	\N	\N	False	2	\N	False	True	False	OK	\N	\N	\N	\N	False	24	\N	\N	\N	60	True	5	1	300	False	<ts>	\N	60	\N	False	\N	\N	\N	True	True
  cfg-echo-0000000000000000000000000000000000000000000000000000005	Echo rotate	fernet(echo-bearer-token-0005)	\N	\N	\N	\N	\N	\N	\N	heartbeat.status	0	1	\N	\N	\N	\N	\N	\N	<ts>	\N	True	False	\N	\N	False	0	\N	False	True	False	OK	\N	\N	\N	\N	False	24	\N	\N	\N	60	True	5	1	300	False	\N	\N	60	\N	False	\N	\N	\N	True	True
  ## table webhook_log
- <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}	queued	\N	\N	<ts>	\N	{"Host": "127.0.0.1:[..]", "Connection": "close", "Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Content-Length": "58"}	\N	\N	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
- <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"rejected_body_sha256": "cb755fc252d5f15a58e660e781a8099fa5e0f3d84fba9d0f0356f6020a2cdf99", "rejected_body_bytes": 28, "preview": "{\"heartbeat\": {\"status\": 0}}", "preview_truncated": false}	failed	Missing Bearer Token	\N	<ts>	\N	{"Host": "127.0.0.1:[..]", "Connection": "close", "Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Content-Length": "28"}	\N	0.0	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	<ts>	\N	request_rejected	\N	\N	\N	\N	\N
+ <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}	queued	\N	\N	<ts>	\N	{"Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Accept": "*/*", "Host": "127.0.0.1:38773", "Content-Length": "58"}	\N	\N	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
+ <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"rejected_body_sha256": "cb755fc252d5f15a58e660e781a8099fa5e0f3d84fba9d0f0356f6020a2cdf99", "rejected_body_bytes": 28, "preview": "{\"heartbeat\": {\"status\": 0}}", "preview_truncated": false}	failed	Missing Bearer Token	\N	<ts>	\N	{"Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Accept": "*/*", "Host": "127.0.0.1:38773", "Content-Length": "28"}	\N	0.0	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	<ts>	\N	request_rejected	\N	\N	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	req-0000	{"heartbeat": {"status": 0}, "monitor": {"name": "web-0"}, "msg": "\u00dcn\u00efc\u00f8d\u00e9 \u2713"}	processed	\N	1000	<ts>	create	{"Content-Type": "application/json"}	\N	\N	203.0.113.7	0	\N	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	req-0001	{"heartbeat": {"status": 1}, "monitor": {"name": "web-1"}, "msg": "\u00dcn\u00efc\u00f8d\u00e9 \u2713"}	failed	\N	\N	<ts>	\N	{"Content-Type": "application/json"}	\N	\N	203.0.113.7	0	\N	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	req-0002	{"heartbeat": {"status": 0}, "monitor": {"name": "web-2"}, "msg": "\u00dcn\u00efc\u00f8d\u00e9 \u2713"}	dlq	\N	\N	<ts>	\N	{"Content-Type": "application/json"}	\N	\N	203.0.113.7	0	\N	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
  ⋮
  hookwise:user-sessions:[..] set expiring ["OhC8y2r430-aMBrUptIIh8vPavtwh3oxprczk6MAsCw"]
  hookwise:user-sessions:[..] set expiring ["MWhvYLqcs91atC1oyuaEJ46XxnwGJktwiuxtdjZf5BM"]
  ## queued jobs
- {"args": ["cfg-alpha-0000000000000000000000000000000000000000000000000001", {"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}, "[..]"], "kwargs": {"headers": {"Connection": "close", "Content-Length": "58", "Content-Type": "application/json", "Host": "127.0.0.1:[..]", "User-Agent": "hookwise-harness/1"}, "log_id": "[..]", "source_ip": "127.0.0.1"}, "task": "hookwise.process_webhook"}
+ {"args": ["cfg-alpha-0000000000000000000000000000000000000000000000000001", {"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}, "[..]"], "kwargs": {"headers": {"Accept": "*/*", "Content-Length": "58", "Content-Type": "application/json", "Host": "127.0.0.1:38773", "User-Agent": "hookwise-harness/1"}, "log_id": "[..]", "source_ip": "127.0.0.1"}, "task": "hookwise.process_webhook"}
```

### 233-reorder-viewer

Arguments: `POST /endpoint/reorder`

at effects, line 26, column 237, char 2141: expected "….1\",\"headers\":{\"⟨H⟩ost\":\"127.0.0.1:", got "….1\",\"headers\":{\"⟨C⟩ontent-Type\":\"ap…"

effects:

```diff
  ⋮
  <uuid>	Charlie SOC	\N	cfg-charlie-0000000000000000000000000000000000000000000000000003	ACME	fernet(https://soc.example.com/hook)	$.score	5.0	\N	\N	True	<ts>	1	\N	hookwise	\N	$.severity	high	
  ## table customer_webhook_delivery
  ## table delivery_outbox
- <uuid>	<uuid>	hookwise.process_webhook	{"config_id":"cfg-alpha-0000000000000000000000000000000000000000000000000001","data":{"heartbeat":{"status":0},"monitor":{"name":"web-1"}},"request_id":"<uuid>","source_ip":"127.0.0.1","headers":{"Host":"127.0.0.1:[..]","Connection":"close","Content-Type":"application/json","User-Agent":"hookwise-harness/1","Content-Length":"58"},"log_id":"<uuid>"}	dispatched	1	\N	<ts>	<ts>
+ <uuid>	<uuid>	hookwise.process_webhook	{"config_id":"cfg-alpha-0000000000000000000000000000000000000000000000000001","data":{"heartbeat":{"status":0},"monitor":{"name":"web-1"}},"request_id":"<uuid>","source_ip":"127.0.0.1","headers":{"Content-Type":"application/json","User-Agent":"hookwise-harness/1","Accept":"*/*","Host":"127.0.0.1:38773","Content-Length":"58"},"log_id":"<uuid>"}	dispatched	1	\N	<ts>	<ts>
  ## table endpoint_tag
  <uuid>	db	<ts>
  <uuid>	newtag	<ts>
  ⋮
  cfg-delta-000000000000000000000000000000000000000000000000000004	Delta archived	fernet(delta-bearer-token-0004)	\N	\N	\N	\N	\N	\N	\N	heartbeat.status	0	1	\N	\N	\N	\N	\N	\N	<ts>	\N	False	False	\N	\N	False	2	\N	False	True	False	OK	\N	\N	\N	\N	False	24	\N	\N	\N	60	True	5	1	300	False	<ts>	\N	60	\N	False	\N	\N	\N	True	True
  cfg-echo-0000000000000000000000000000000000000000000000000000005	Echo rotate	fernet(echo-bearer-token-0005)	\N	\N	\N	\N	\N	\N	\N	heartbeat.status	0	1	\N	\N	\N	\N	\N	\N	<ts>	\N	True	False	\N	\N	False	0	\N	False	True	False	OK	\N	\N	\N	\N	False	24	\N	\N	\N	60	True	5	1	300	False	\N	\N	60	\N	False	\N	\N	\N	True	True
  ## table webhook_log
- <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}	queued	\N	\N	<ts>	\N	{"Host": "127.0.0.1:[..]", "Connection": "close", "Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Content-Length": "58"}	\N	\N	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
- <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"rejected_body_sha256": "cb755fc252d5f15a58e660e781a8099fa5e0f3d84fba9d0f0356f6020a2cdf99", "rejected_body_bytes": 28, "preview": "{\"heartbeat\": {\"status\": 0}}", "preview_truncated": false}	failed	Missing Bearer Token	\N	<ts>	\N	{"Host": "127.0.0.1:[..]", "Connection": "close", "Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Content-Length": "28"}	\N	0.0	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	<ts>	\N	request_rejected	\N	\N	\N	\N	\N
+ <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}	queued	\N	\N	<ts>	\N	{"Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Accept": "*/*", "Host": "127.0.0.1:38773", "Content-Length": "58"}	\N	\N	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
+ <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"rejected_body_sha256": "cb755fc252d5f15a58e660e781a8099fa5e0f3d84fba9d0f0356f6020a2cdf99", "rejected_body_bytes": 28, "preview": "{\"heartbeat\": {\"status\": 0}}", "preview_truncated": false}	failed	Missing Bearer Token	\N	<ts>	\N	{"Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Accept": "*/*", "Host": "127.0.0.1:38773", "Content-Length": "28"}	\N	0.0	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	<ts>	\N	request_rejected	\N	\N	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	req-0000	{"heartbeat": {"status": 0}, "monitor": {"name": "web-0"}, "msg": "\u00dcn\u00efc\u00f8d\u00e9 \u2713"}	processed	\N	1000	<ts>	create	{"Content-Type": "application/json"}	\N	\N	203.0.113.7	0	\N	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	req-0001	{"heartbeat": {"status": 1}, "monitor": {"name": "web-1"}, "msg": "\u00dcn\u00efc\u00f8d\u00e9 \u2713"}	failed	\N	\N	<ts>	\N	{"Content-Type": "application/json"}	\N	\N	203.0.113.7	0	\N	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	req-0002	{"heartbeat": {"status": 0}, "monitor": {"name": "web-2"}, "msg": "\u00dcn\u00efc\u00f8d\u00e9 \u2713"}	dlq	\N	\N	<ts>	\N	{"Content-Type": "application/json"}	\N	\N	203.0.113.7	0	\N	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
  ⋮
  hookwise:user-sessions:[..] set expiring ["OhC8y2r430-aMBrUptIIh8vPavtwh3oxprczk6MAsCw"]
  hookwise:user-sessions:[..] set expiring ["MWhvYLqcs91atC1oyuaEJ46XxnwGJktwiuxtdjZf5BM"]
  ## queued jobs
- {"args": ["cfg-alpha-0000000000000000000000000000000000000000000000000001", {"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}, "[..]"], "kwargs": {"headers": {"Connection": "close", "Content-Length": "58", "Content-Type": "application/json", "Host": "127.0.0.1:[..]", "User-Agent": "hookwise-harness/1"}, "log_id": "[..]", "source_ip": "127.0.0.1"}, "task": "hookwise.process_webhook"}
+ {"args": ["cfg-alpha-0000000000000000000000000000000000000000000000000001", {"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}, "[..]"], "kwargs": {"headers": {"Accept": "*/*", "Content-Length": "58", "Content-Type": "application/json", "Host": "127.0.0.1:38773", "User-Agent": "hookwise-harness/1"}, "log_id": "[..]", "source_ip": "127.0.0.1"}, "task": "hookwise.process_webhook"}
```

### 234-reorder-no-key

Arguments: `POST /endpoint/reorder`

at effects, line 26, column 237, char 2141: expected "….1\",\"headers\":{\"⟨H⟩ost\":\"127.0.0.1:", got "….1\",\"headers\":{\"⟨C⟩ontent-Type\":\"ap…"

effects:

```diff
  ⋮
  <uuid>	Charlie SOC	\N	cfg-charlie-0000000000000000000000000000000000000000000000000003	ACME	fernet(https://soc.example.com/hook)	$.score	5.0	\N	\N	True	<ts>	1	\N	hookwise	\N	$.severity	high	
  ## table customer_webhook_delivery
  ## table delivery_outbox
- <uuid>	<uuid>	hookwise.process_webhook	{"config_id":"cfg-alpha-0000000000000000000000000000000000000000000000000001","data":{"heartbeat":{"status":0},"monitor":{"name":"web-1"}},"request_id":"<uuid>","source_ip":"127.0.0.1","headers":{"Host":"127.0.0.1:[..]","Connection":"close","Content-Type":"application/json","User-Agent":"hookwise-harness/1","Content-Length":"58"},"log_id":"<uuid>"}	dispatched	1	\N	<ts>	<ts>
+ <uuid>	<uuid>	hookwise.process_webhook	{"config_id":"cfg-alpha-0000000000000000000000000000000000000000000000000001","data":{"heartbeat":{"status":0},"monitor":{"name":"web-1"}},"request_id":"<uuid>","source_ip":"127.0.0.1","headers":{"Content-Type":"application/json","User-Agent":"hookwise-harness/1","Accept":"*/*","Host":"127.0.0.1:38773","Content-Length":"58"},"log_id":"<uuid>"}	dispatched	1	\N	<ts>	<ts>
  ## table endpoint_tag
  <uuid>	db	<ts>
  <uuid>	newtag	<ts>
  ⋮
  cfg-delta-000000000000000000000000000000000000000000000000000004	Delta archived	fernet(delta-bearer-token-0004)	\N	\N	\N	\N	\N	\N	\N	heartbeat.status	0	1	\N	\N	\N	\N	\N	\N	<ts>	\N	False	False	\N	\N	False	2	\N	False	True	False	OK	\N	\N	\N	\N	False	24	\N	\N	\N	60	True	5	1	300	False	<ts>	\N	60	\N	False	\N	\N	\N	True	True
  cfg-echo-0000000000000000000000000000000000000000000000000000005	Echo rotate	fernet(echo-bearer-token-0005)	\N	\N	\N	\N	\N	\N	\N	heartbeat.status	0	1	\N	\N	\N	\N	\N	\N	<ts>	\N	True	False	\N	\N	False	0	\N	False	True	False	OK	\N	\N	\N	\N	False	24	\N	\N	\N	60	True	5	1	300	False	\N	\N	60	\N	False	\N	\N	\N	True	True
  ## table webhook_log
- <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}	queued	\N	\N	<ts>	\N	{"Host": "127.0.0.1:[..]", "Connection": "close", "Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Content-Length": "58"}	\N	\N	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
- <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"rejected_body_sha256": "cb755fc252d5f15a58e660e781a8099fa5e0f3d84fba9d0f0356f6020a2cdf99", "rejected_body_bytes": 28, "preview": "{\"heartbeat\": {\"status\": 0}}", "preview_truncated": false}	failed	Missing Bearer Token	\N	<ts>	\N	{"Host": "127.0.0.1:[..]", "Connection": "close", "Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Content-Length": "28"}	\N	0.0	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	<ts>	\N	request_rejected	\N	\N	\N	\N	\N
+ <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}	queued	\N	\N	<ts>	\N	{"Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Accept": "*/*", "Host": "127.0.0.1:38773", "Content-Length": "58"}	\N	\N	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
+ <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"rejected_body_sha256": "cb755fc252d5f15a58e660e781a8099fa5e0f3d84fba9d0f0356f6020a2cdf99", "rejected_body_bytes": 28, "preview": "{\"heartbeat\": {\"status\": 0}}", "preview_truncated": false}	failed	Missing Bearer Token	\N	<ts>	\N	{"Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Accept": "*/*", "Host": "127.0.0.1:38773", "Content-Length": "28"}	\N	0.0	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	<ts>	\N	request_rejected	\N	\N	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	req-0000	{"heartbeat": {"status": 0}, "monitor": {"name": "web-0"}, "msg": "\u00dcn\u00efc\u00f8d\u00e9 \u2713"}	processed	\N	1000	<ts>	create	{"Content-Type": "application/json"}	\N	\N	203.0.113.7	0	\N	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	req-0001	{"heartbeat": {"status": 1}, "monitor": {"name": "web-1"}, "msg": "\u00dcn\u00efc\u00f8d\u00e9 \u2713"}	failed	\N	\N	<ts>	\N	{"Content-Type": "application/json"}	\N	\N	203.0.113.7	0	\N	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	req-0002	{"heartbeat": {"status": 0}, "monitor": {"name": "web-2"}, "msg": "\u00dcn\u00efc\u00f8d\u00e9 \u2713"}	dlq	\N	\N	<ts>	\N	{"Content-Type": "application/json"}	\N	\N	203.0.113.7	0	\N	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
  ⋮
  hookwise:user-sessions:[..] set expiring ["OhC8y2r430-aMBrUptIIh8vPavtwh3oxprczk6MAsCw"]
  hookwise:user-sessions:[..] set expiring ["MWhvYLqcs91atC1oyuaEJ46XxnwGJktwiuxtdjZf5BM"]
  ## queued jobs
- {"args": ["cfg-alpha-0000000000000000000000000000000000000000000000000001", {"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}, "[..]"], "kwargs": {"headers": {"Connection": "close", "Content-Length": "58", "Content-Type": "application/json", "Host": "127.0.0.1:[..]", "User-Agent": "hookwise-harness/1"}, "log_id": "[..]", "source_ip": "127.0.0.1"}, "task": "hookwise.process_webhook"}
+ {"args": ["cfg-alpha-0000000000000000000000000000000000000000000000000001", {"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}, "[..]"], "kwargs": {"headers": {"Accept": "*/*", "Content-Length": "58", "Content-Type": "application/json", "Host": "127.0.0.1:38773", "User-Agent": "hookwise-harness/1"}, "log_id": "[..]", "source_ip": "127.0.0.1"}, "task": "hookwise.process_webhook"}
```

### 235-token-first-reveal

Arguments: `GET /endpoint/token/cfg-echo-0000000000000000000000000000000000000000000000000000005`

at effects, line 26, column 237, char 2141: expected "….1\",\"headers\":{\"⟨H⟩ost\":\"127.0.0.1:", got "….1\",\"headers\":{\"⟨C⟩ontent-Type\":\"ap…"

effects:

```diff
  ⋮
  <uuid>	Charlie SOC	\N	cfg-charlie-0000000000000000000000000000000000000000000000000003	ACME	fernet(https://soc.example.com/hook)	$.score	5.0	\N	\N	True	<ts>	1	\N	hookwise	\N	$.severity	high	
  ## table customer_webhook_delivery
  ## table delivery_outbox
- <uuid>	<uuid>	hookwise.process_webhook	{"config_id":"cfg-alpha-0000000000000000000000000000000000000000000000000001","data":{"heartbeat":{"status":0},"monitor":{"name":"web-1"}},"request_id":"<uuid>","source_ip":"127.0.0.1","headers":{"Host":"127.0.0.1:[..]","Connection":"close","Content-Type":"application/json","User-Agent":"hookwise-harness/1","Content-Length":"58"},"log_id":"<uuid>"}	dispatched	1	\N	<ts>	<ts>
+ <uuid>	<uuid>	hookwise.process_webhook	{"config_id":"cfg-alpha-0000000000000000000000000000000000000000000000000001","data":{"heartbeat":{"status":0},"monitor":{"name":"web-1"}},"request_id":"<uuid>","source_ip":"127.0.0.1","headers":{"Content-Type":"application/json","User-Agent":"hookwise-harness/1","Accept":"*/*","Host":"127.0.0.1:38773","Content-Length":"58"},"log_id":"<uuid>"}	dispatched	1	\N	<ts>	<ts>
  ## table endpoint_tag
  <uuid>	db	<ts>
  <uuid>	newtag	<ts>
  ⋮
  cfg-delta-000000000000000000000000000000000000000000000000000004	Delta archived	fernet(delta-bearer-token-0004)	\N	\N	\N	\N	\N	\N	\N	heartbeat.status	0	1	\N	\N	\N	\N	\N	\N	<ts>	\N	False	False	\N	\N	False	2	\N	False	True	False	OK	\N	\N	\N	\N	False	24	\N	\N	\N	60	True	5	1	300	False	<ts>	\N	60	\N	False	\N	\N	\N	True	True
  cfg-echo-0000000000000000000000000000000000000000000000000000005	Echo rotate	fernet(echo-bearer-token-0005)	\N	\N	\N	\N	\N	\N	\N	heartbeat.status	0	1	\N	\N	\N	\N	\N	\N	<ts>	\N	True	False	\N	\N	False	0	\N	False	True	False	OK	\N	\N	\N	\N	False	24	\N	\N	<last4-ok>	60	True	5	1	300	False	\N	\N	60	\N	False	\N	\N	\N	True	True
  ## table webhook_log
- <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}	queued	\N	\N	<ts>	\N	{"Host": "127.0.0.1:[..]", "Connection": "close", "Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Content-Length": "58"}	\N	\N	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
- <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"rejected_body_sha256": "cb755fc252d5f15a58e660e781a8099fa5e0f3d84fba9d0f0356f6020a2cdf99", "rejected_body_bytes": 28, "preview": "{\"heartbeat\": {\"status\": 0}}", "preview_truncated": false}	failed	Missing Bearer Token	\N	<ts>	\N	{"Host": "127.0.0.1:[..]", "Connection": "close", "Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Content-Length": "28"}	\N	0.0	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	<ts>	\N	request_rejected	\N	\N	\N	\N	\N
+ <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}	queued	\N	\N	<ts>	\N	{"Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Accept": "*/*", "Host": "127.0.0.1:38773", "Content-Length": "58"}	\N	\N	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
+ <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"rejected_body_sha256": "cb755fc252d5f15a58e660e781a8099fa5e0f3d84fba9d0f0356f6020a2cdf99", "rejected_body_bytes": 28, "preview": "{\"heartbeat\": {\"status\": 0}}", "preview_truncated": false}	failed	Missing Bearer Token	\N	<ts>	\N	{"Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Accept": "*/*", "Host": "127.0.0.1:38773", "Content-Length": "28"}	\N	0.0	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	<ts>	\N	request_rejected	\N	\N	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	req-0000	{"heartbeat": {"status": 0}, "monitor": {"name": "web-0"}, "msg": "\u00dcn\u00efc\u00f8d\u00e9 \u2713"}	processed	\N	1000	<ts>	create	{"Content-Type": "application/json"}	\N	\N	203.0.113.7	0	\N	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	req-0001	{"heartbeat": {"status": 1}, "monitor": {"name": "web-1"}, "msg": "\u00dcn\u00efc\u00f8d\u00e9 \u2713"}	failed	\N	\N	<ts>	\N	{"Content-Type": "application/json"}	\N	\N	203.0.113.7	0	\N	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	req-0002	{"heartbeat": {"status": 0}, "monitor": {"name": "web-2"}, "msg": "\u00dcn\u00efc\u00f8d\u00e9 \u2713"}	dlq	\N	\N	<ts>	\N	{"Content-Type": "application/json"}	\N	\N	203.0.113.7	0	\N	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
  ⋮
  hookwise:user-sessions:[..] set expiring ["OhC8y2r430-aMBrUptIIh8vPavtwh3oxprczk6MAsCw"]
  hookwise:user-sessions:[..] set expiring ["MWhvYLqcs91atC1oyuaEJ46XxnwGJktwiuxtdjZf5BM"]
  ## queued jobs
- {"args": ["cfg-alpha-0000000000000000000000000000000000000000000000000001", {"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}, "[..]"], "kwargs": {"headers": {"Connection": "close", "Content-Length": "58", "Content-Type": "application/json", "Host": "127.0.0.1:[..]", "User-Agent": "hookwise-harness/1"}, "log_id": "[..]", "source_ip": "127.0.0.1"}, "task": "hookwise.process_webhook"}
+ {"args": ["cfg-alpha-0000000000000000000000000000000000000000000000000001", {"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}, "[..]"], "kwargs": {"headers": {"Accept": "*/*", "Content-Length": "58", "Content-Type": "application/json", "Host": "127.0.0.1:38773", "User-Agent": "hookwise-harness/1"}, "log_id": "[..]", "source_ip": "127.0.0.1"}, "task": "hookwise.process_webhook"}
```

### 236-token-operator

Arguments: `GET /endpoint/token/cfg-echo-0000000000000000000000000000000000000000000000000000005`

at effects, line 26, column 237, char 2141: expected "….1\",\"headers\":{\"⟨H⟩ost\":\"127.0.0.1:", got "….1\",\"headers\":{\"⟨C⟩ontent-Type\":\"ap…"

effects:

```diff
  ⋮
  <uuid>	Charlie SOC	\N	cfg-charlie-0000000000000000000000000000000000000000000000000003	ACME	fernet(https://soc.example.com/hook)	$.score	5.0	\N	\N	True	<ts>	1	\N	hookwise	\N	$.severity	high	
  ## table customer_webhook_delivery
  ## table delivery_outbox
- <uuid>	<uuid>	hookwise.process_webhook	{"config_id":"cfg-alpha-0000000000000000000000000000000000000000000000000001","data":{"heartbeat":{"status":0},"monitor":{"name":"web-1"}},"request_id":"<uuid>","source_ip":"127.0.0.1","headers":{"Host":"127.0.0.1:[..]","Connection":"close","Content-Type":"application/json","User-Agent":"hookwise-harness/1","Content-Length":"58"},"log_id":"<uuid>"}	dispatched	1	\N	<ts>	<ts>
+ <uuid>	<uuid>	hookwise.process_webhook	{"config_id":"cfg-alpha-0000000000000000000000000000000000000000000000000001","data":{"heartbeat":{"status":0},"monitor":{"name":"web-1"}},"request_id":"<uuid>","source_ip":"127.0.0.1","headers":{"Content-Type":"application/json","User-Agent":"hookwise-harness/1","Accept":"*/*","Host":"127.0.0.1:38773","Content-Length":"58"},"log_id":"<uuid>"}	dispatched	1	\N	<ts>	<ts>
  ## table endpoint_tag
  <uuid>	db	<ts>
  <uuid>	newtag	<ts>
  ⋮
  cfg-delta-000000000000000000000000000000000000000000000000000004	Delta archived	fernet(delta-bearer-token-0004)	\N	\N	\N	\N	\N	\N	\N	heartbeat.status	0	1	\N	\N	\N	\N	\N	\N	<ts>	\N	False	False	\N	\N	False	2	\N	False	True	False	OK	\N	\N	\N	\N	False	24	\N	\N	\N	60	True	5	1	300	False	<ts>	\N	60	\N	False	\N	\N	\N	True	True
  cfg-echo-0000000000000000000000000000000000000000000000000000005	Echo rotate	fernet(echo-bearer-token-0005)	\N	\N	\N	\N	\N	\N	\N	heartbeat.status	0	1	\N	\N	\N	\N	\N	\N	<ts>	\N	True	False	\N	\N	False	0	\N	False	True	False	OK	\N	\N	\N	\N	False	24	\N	\N	<last4-ok>	60	True	5	1	300	False	\N	\N	60	\N	False	\N	\N	\N	True	True
  ## table webhook_log
- <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}	queued	\N	\N	<ts>	\N	{"Host": "127.0.0.1:[..]", "Connection": "close", "Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Content-Length": "58"}	\N	\N	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
- <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"rejected_body_sha256": "cb755fc252d5f15a58e660e781a8099fa5e0f3d84fba9d0f0356f6020a2cdf99", "rejected_body_bytes": 28, "preview": "{\"heartbeat\": {\"status\": 0}}", "preview_truncated": false}	failed	Missing Bearer Token	\N	<ts>	\N	{"Host": "127.0.0.1:[..]", "Connection": "close", "Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Content-Length": "28"}	\N	0.0	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	<ts>	\N	request_rejected	\N	\N	\N	\N	\N
+ <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}	queued	\N	\N	<ts>	\N	{"Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Accept": "*/*", "Host": "127.0.0.1:38773", "Content-Length": "58"}	\N	\N	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
+ <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"rejected_body_sha256": "cb755fc252d5f15a58e660e781a8099fa5e0f3d84fba9d0f0356f6020a2cdf99", "rejected_body_bytes": 28, "preview": "{\"heartbeat\": {\"status\": 0}}", "preview_truncated": false}	failed	Missing Bearer Token	\N	<ts>	\N	{"Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Accept": "*/*", "Host": "127.0.0.1:38773", "Content-Length": "28"}	\N	0.0	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	<ts>	\N	request_rejected	\N	\N	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	req-0000	{"heartbeat": {"status": 0}, "monitor": {"name": "web-0"}, "msg": "\u00dcn\u00efc\u00f8d\u00e9 \u2713"}	processed	\N	1000	<ts>	create	{"Content-Type": "application/json"}	\N	\N	203.0.113.7	0	\N	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	req-0001	{"heartbeat": {"status": 1}, "monitor": {"name": "web-1"}, "msg": "\u00dcn\u00efc\u00f8d\u00e9 \u2713"}	failed	\N	\N	<ts>	\N	{"Content-Type": "application/json"}	\N	\N	203.0.113.7	0	\N	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	req-0002	{"heartbeat": {"status": 0}, "monitor": {"name": "web-2"}, "msg": "\u00dcn\u00efc\u00f8d\u00e9 \u2713"}	dlq	\N	\N	<ts>	\N	{"Content-Type": "application/json"}	\N	\N	203.0.113.7	0	\N	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
  ⋮
  hookwise:user-sessions:[..] set expiring ["OhC8y2r430-aMBrUptIIh8vPavtwh3oxprczk6MAsCw"]
  hookwise:user-sessions:[..] set expiring ["MWhvYLqcs91atC1oyuaEJ46XxnwGJktwiuxtdjZf5BM"]
  ## queued jobs
- {"args": ["cfg-alpha-0000000000000000000000000000000000000000000000000001", {"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}, "[..]"], "kwargs": {"headers": {"Connection": "close", "Content-Length": "58", "Content-Type": "application/json", "Host": "127.0.0.1:[..]", "User-Agent": "hookwise-harness/1"}, "log_id": "[..]", "source_ip": "127.0.0.1"}, "task": "hookwise.process_webhook"}
+ {"args": ["cfg-alpha-0000000000000000000000000000000000000000000000000001", {"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}, "[..]"], "kwargs": {"headers": {"Accept": "*/*", "Content-Length": "58", "Content-Type": "application/json", "Host": "127.0.0.1:38773", "User-Agent": "hookwise-harness/1"}, "log_id": "[..]", "source_ip": "127.0.0.1"}, "task": "hookwise.process_webhook"}
```

### 237-token-viewer

Arguments: `GET /endpoint/token/cfg-echo-0000000000000000000000000000000000000000000000000000005`

at effects, line 27, column 237, char 2287: expected "….1\",\"headers\":{\"⟨H⟩ost\":\"127.0.0.1:", got "….1\",\"headers\":{\"⟨C⟩ontent-Type\":\"ap…"

effects:

```diff
  ⋮
  <uuid>	Charlie SOC	\N	cfg-charlie-0000000000000000000000000000000000000000000000000003	ACME	fernet(https://soc.example.com/hook)	$.score	5.0	\N	\N	True	<ts>	1	\N	hookwise	\N	$.severity	high	
  ## table customer_webhook_delivery
  ## table delivery_outbox
- <uuid>	<uuid>	hookwise.process_webhook	{"config_id":"cfg-alpha-0000000000000000000000000000000000000000000000000001","data":{"heartbeat":{"status":0},"monitor":{"name":"web-1"}},"request_id":"<uuid>","source_ip":"127.0.0.1","headers":{"Host":"127.0.0.1:[..]","Connection":"close","Content-Type":"application/json","User-Agent":"hookwise-harness/1","Content-Length":"58"},"log_id":"<uuid>"}	dispatched	1	\N	<ts>	<ts>
+ <uuid>	<uuid>	hookwise.process_webhook	{"config_id":"cfg-alpha-0000000000000000000000000000000000000000000000000001","data":{"heartbeat":{"status":0},"monitor":{"name":"web-1"}},"request_id":"<uuid>","source_ip":"127.0.0.1","headers":{"Content-Type":"application/json","User-Agent":"hookwise-harness/1","Accept":"*/*","Host":"127.0.0.1:38773","Content-Length":"58"},"log_id":"<uuid>"}	dispatched	1	\N	<ts>	<ts>
  ## table endpoint_tag
  <uuid>	db	<ts>
  <uuid>	newtag	<ts>
  ⋮
  cfg-delta-000000000000000000000000000000000000000000000000000004	Delta archived	fernet(delta-bearer-token-0004)	\N	\N	\N	\N	\N	\N	\N	heartbeat.status	0	1	\N	\N	\N	\N	\N	\N	<ts>	\N	False	False	\N	\N	False	2	\N	False	True	False	OK	\N	\N	\N	\N	False	24	\N	\N	\N	60	True	5	1	300	False	<ts>	\N	60	\N	False	\N	\N	\N	True	True
  cfg-echo-0000000000000000000000000000000000000000000000000000005	Echo rotate	fernet(echo-bearer-token-0005)	\N	\N	\N	\N	\N	\N	\N	heartbeat.status	0	1	\N	\N	\N	\N	\N	\N	<ts>	\N	True	False	\N	\N	False	0	\N	False	True	False	OK	\N	\N	\N	\N	False	24	\N	\N	<last4-ok>	60	True	5	1	300	False	\N	\N	60	\N	False	\N	\N	\N	True	True
  ## table webhook_log
- <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}	queued	\N	\N	<ts>	\N	{"Host": "127.0.0.1:[..]", "Connection": "close", "Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Content-Length": "58"}	\N	\N	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
- <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"rejected_body_sha256": "cb755fc252d5f15a58e660e781a8099fa5e0f3d84fba9d0f0356f6020a2cdf99", "rejected_body_bytes": 28, "preview": "{\"heartbeat\": {\"status\": 0}}", "preview_truncated": false}	failed	Missing Bearer Token	\N	<ts>	\N	{"Host": "127.0.0.1:[..]", "Connection": "close", "Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Content-Length": "28"}	\N	0.0	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	<ts>	\N	request_rejected	\N	\N	\N	\N	\N
+ <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}	queued	\N	\N	<ts>	\N	{"Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Accept": "*/*", "Host": "127.0.0.1:38773", "Content-Length": "58"}	\N	\N	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
+ <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"rejected_body_sha256": "cb755fc252d5f15a58e660e781a8099fa5e0f3d84fba9d0f0356f6020a2cdf99", "rejected_body_bytes": 28, "preview": "{\"heartbeat\": {\"status\": 0}}", "preview_truncated": false}	failed	Missing Bearer Token	\N	<ts>	\N	{"Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Accept": "*/*", "Host": "127.0.0.1:38773", "Content-Length": "28"}	\N	0.0	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	<ts>	\N	request_rejected	\N	\N	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	req-0000	{"heartbeat": {"status": 0}, "monitor": {"name": "web-0"}, "msg": "\u00dcn\u00efc\u00f8d\u00e9 \u2713"}	processed	\N	1000	<ts>	create	{"Content-Type": "application/json"}	\N	\N	203.0.113.7	0	\N	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	req-0001	{"heartbeat": {"status": 1}, "monitor": {"name": "web-1"}, "msg": "\u00dcn\u00efc\u00f8d\u00e9 \u2713"}	failed	\N	\N	<ts>	\N	{"Content-Type": "application/json"}	\N	\N	203.0.113.7	0	\N	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	req-0002	{"heartbeat": {"status": 0}, "monitor": {"name": "web-2"}, "msg": "\u00dcn\u00efc\u00f8d\u00e9 \u2713"}	dlq	\N	\N	<ts>	\N	{"Content-Type": "application/json"}	\N	\N	203.0.113.7	0	\N	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
  ⋮
  hookwise:user-sessions:[..] set expiring ["OhC8y2r430-aMBrUptIIh8vPavtwh3oxprczk6MAsCw"]
  hookwise:user-sessions:[..] set expiring ["MWhvYLqcs91atC1oyuaEJ46XxnwGJktwiuxtdjZf5BM"]
  ## queued jobs
- {"args": ["cfg-alpha-0000000000000000000000000000000000000000000000000001", {"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}, "[..]"], "kwargs": {"headers": {"Connection": "close", "Content-Length": "58", "Content-Type": "application/json", "Host": "127.0.0.1:[..]", "User-Agent": "hookwise-harness/1"}, "log_id": "[..]", "source_ip": "127.0.0.1"}, "task": "hookwise.process_webhook"}
+ {"args": ["cfg-alpha-0000000000000000000000000000000000000000000000000001", {"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}, "[..]"], "kwargs": {"headers": {"Accept": "*/*", "Content-Length": "58", "Content-Type": "application/json", "Host": "127.0.0.1:38773", "User-Agent": "hookwise-harness/1"}, "log_id": "[..]", "source_ip": "127.0.0.1"}, "task": "hookwise.process_webhook"}
```

### 238-token-viewer-json

Arguments: `GET /endpoint/token/cfg-echo-0000000000000000000000000000000000000000000000000000005`

at effects, line 28, column 237, char 2433: expected "….1\",\"headers\":{\"⟨H⟩ost\":\"127.0.0.1:", got "….1\",\"headers\":{\"⟨C⟩ontent-Type\":\"ap…"

effects:

```diff
  ⋮
  <uuid>	Charlie SOC	\N	cfg-charlie-0000000000000000000000000000000000000000000000000003	ACME	fernet(https://soc.example.com/hook)	$.score	5.0	\N	\N	True	<ts>	1	\N	hookwise	\N	$.severity	high	
  ## table customer_webhook_delivery
  ## table delivery_outbox
- <uuid>	<uuid>	hookwise.process_webhook	{"config_id":"cfg-alpha-0000000000000000000000000000000000000000000000000001","data":{"heartbeat":{"status":0},"monitor":{"name":"web-1"}},"request_id":"<uuid>","source_ip":"127.0.0.1","headers":{"Host":"127.0.0.1:[..]","Connection":"close","Content-Type":"application/json","User-Agent":"hookwise-harness/1","Content-Length":"58"},"log_id":"<uuid>"}	dispatched	1	\N	<ts>	<ts>
+ <uuid>	<uuid>	hookwise.process_webhook	{"config_id":"cfg-alpha-0000000000000000000000000000000000000000000000000001","data":{"heartbeat":{"status":0},"monitor":{"name":"web-1"}},"request_id":"<uuid>","source_ip":"127.0.0.1","headers":{"Content-Type":"application/json","User-Agent":"hookwise-harness/1","Accept":"*/*","Host":"127.0.0.1:38773","Content-Length":"58"},"log_id":"<uuid>"}	dispatched	1	\N	<ts>	<ts>
  ## table endpoint_tag
  <uuid>	db	<ts>
  <uuid>	newtag	<ts>
  ⋮
  cfg-delta-000000000000000000000000000000000000000000000000000004	Delta archived	fernet(delta-bearer-token-0004)	\N	\N	\N	\N	\N	\N	\N	heartbeat.status	0	1	\N	\N	\N	\N	\N	\N	<ts>	\N	False	False	\N	\N	False	2	\N	False	True	False	OK	\N	\N	\N	\N	False	24	\N	\N	\N	60	True	5	1	300	False	<ts>	\N	60	\N	False	\N	\N	\N	True	True
  cfg-echo-0000000000000000000000000000000000000000000000000000005	Echo rotate	fernet(echo-bearer-token-0005)	\N	\N	\N	\N	\N	\N	\N	heartbeat.status	0	1	\N	\N	\N	\N	\N	\N	<ts>	\N	True	False	\N	\N	False	0	\N	False	True	False	OK	\N	\N	\N	\N	False	24	\N	\N	<last4-ok>	60	True	5	1	300	False	\N	\N	60	\N	False	\N	\N	\N	True	True
  ## table webhook_log
- <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}	queued	\N	\N	<ts>	\N	{"Host": "127.0.0.1:[..]", "Connection": "close", "Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Content-Length": "58"}	\N	\N	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
- <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"rejected_body_sha256": "cb755fc252d5f15a58e660e781a8099fa5e0f3d84fba9d0f0356f6020a2cdf99", "rejected_body_bytes": 28, "preview": "{\"heartbeat\": {\"status\": 0}}", "preview_truncated": false}	failed	Missing Bearer Token	\N	<ts>	\N	{"Host": "127.0.0.1:[..]", "Connection": "close", "Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Content-Length": "28"}	\N	0.0	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	<ts>	\N	request_rejected	\N	\N	\N	\N	\N
+ <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}	queued	\N	\N	<ts>	\N	{"Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Accept": "*/*", "Host": "127.0.0.1:38773", "Content-Length": "58"}	\N	\N	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
+ <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"rejected_body_sha256": "cb755fc252d5f15a58e660e781a8099fa5e0f3d84fba9d0f0356f6020a2cdf99", "rejected_body_bytes": 28, "preview": "{\"heartbeat\": {\"status\": 0}}", "preview_truncated": false}	failed	Missing Bearer Token	\N	<ts>	\N	{"Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Accept": "*/*", "Host": "127.0.0.1:38773", "Content-Length": "28"}	\N	0.0	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	<ts>	\N	request_rejected	\N	\N	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	req-0000	{"heartbeat": {"status": 0}, "monitor": {"name": "web-0"}, "msg": "\u00dcn\u00efc\u00f8d\u00e9 \u2713"}	processed	\N	1000	<ts>	create	{"Content-Type": "application/json"}	\N	\N	203.0.113.7	0	\N	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	req-0001	{"heartbeat": {"status": 1}, "monitor": {"name": "web-1"}, "msg": "\u00dcn\u00efc\u00f8d\u00e9 \u2713"}	failed	\N	\N	<ts>	\N	{"Content-Type": "application/json"}	\N	\N	203.0.113.7	0	\N	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	req-0002	{"heartbeat": {"status": 0}, "monitor": {"name": "web-2"}, "msg": "\u00dcn\u00efc\u00f8d\u00e9 \u2713"}	dlq	\N	\N	<ts>	\N	{"Content-Type": "application/json"}	\N	\N	203.0.113.7	0	\N	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
  ⋮
  hookwise:user-sessions:[..] set expiring ["OhC8y2r430-aMBrUptIIh8vPavtwh3oxprczk6MAsCw"]
  hookwise:user-sessions:[..] set expiring ["MWhvYLqcs91atC1oyuaEJ46XxnwGJktwiuxtdjZf5BM"]
  ## queued jobs
- {"args": ["cfg-alpha-0000000000000000000000000000000000000000000000000001", {"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}, "[..]"], "kwargs": {"headers": {"Connection": "close", "Content-Length": "58", "Content-Type": "application/json", "Host": "127.0.0.1:[..]", "User-Agent": "hookwise-harness/1"}, "log_id": "[..]", "source_ip": "127.0.0.1"}, "task": "hookwise.process_webhook"}
+ {"args": ["cfg-alpha-0000000000000000000000000000000000000000000000000001", {"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}, "[..]"], "kwargs": {"headers": {"Accept": "*/*", "Content-Length": "58", "Content-Type": "application/json", "Host": "127.0.0.1:38773", "User-Agent": "hookwise-harness/1"}, "log_id": "[..]", "source_ip": "127.0.0.1"}, "task": "hookwise.process_webhook"}
```

### 239-token-missing

Arguments: `GET /endpoint/token/cfg-missing`

at effects, line 28, column 237, char 2433: expected "….1\",\"headers\":{\"⟨H⟩ost\":\"127.0.0.1:", got "….1\",\"headers\":{\"⟨C⟩ontent-Type\":\"ap…"

effects:

```diff
  ⋮
  <uuid>	Charlie SOC	\N	cfg-charlie-0000000000000000000000000000000000000000000000000003	ACME	fernet(https://soc.example.com/hook)	$.score	5.0	\N	\N	True	<ts>	1	\N	hookwise	\N	$.severity	high	
  ## table customer_webhook_delivery
  ## table delivery_outbox
- <uuid>	<uuid>	hookwise.process_webhook	{"config_id":"cfg-alpha-0000000000000000000000000000000000000000000000000001","data":{"heartbeat":{"status":0},"monitor":{"name":"web-1"}},"request_id":"<uuid>","source_ip":"127.0.0.1","headers":{"Host":"127.0.0.1:[..]","Connection":"close","Content-Type":"application/json","User-Agent":"hookwise-harness/1","Content-Length":"58"},"log_id":"<uuid>"}	dispatched	1	\N	<ts>	<ts>
+ <uuid>	<uuid>	hookwise.process_webhook	{"config_id":"cfg-alpha-0000000000000000000000000000000000000000000000000001","data":{"heartbeat":{"status":0},"monitor":{"name":"web-1"}},"request_id":"<uuid>","source_ip":"127.0.0.1","headers":{"Content-Type":"application/json","User-Agent":"hookwise-harness/1","Accept":"*/*","Host":"127.0.0.1:38773","Content-Length":"58"},"log_id":"<uuid>"}	dispatched	1	\N	<ts>	<ts>
  ## table endpoint_tag
  <uuid>	db	<ts>
  <uuid>	newtag	<ts>
  ⋮
  cfg-delta-000000000000000000000000000000000000000000000000000004	Delta archived	fernet(delta-bearer-token-0004)	\N	\N	\N	\N	\N	\N	\N	heartbeat.status	0	1	\N	\N	\N	\N	\N	\N	<ts>	\N	False	False	\N	\N	False	2	\N	False	True	False	OK	\N	\N	\N	\N	False	24	\N	\N	\N	60	True	5	1	300	False	<ts>	\N	60	\N	False	\N	\N	\N	True	True
  cfg-echo-0000000000000000000000000000000000000000000000000000005	Echo rotate	fernet(echo-bearer-token-0005)	\N	\N	\N	\N	\N	\N	\N	heartbeat.status	0	1	\N	\N	\N	\N	\N	\N	<ts>	\N	True	False	\N	\N	False	0	\N	False	True	False	OK	\N	\N	\N	\N	False	24	\N	\N	<last4-ok>	60	True	5	1	300	False	\N	\N	60	\N	False	\N	\N	\N	True	True
  ## table webhook_log
- <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}	queued	\N	\N	<ts>	\N	{"Host": "127.0.0.1:[..]", "Connection": "close", "Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Content-Length": "58"}	\N	\N	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
- <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"rejected_body_sha256": "cb755fc252d5f15a58e660e781a8099fa5e0f3d84fba9d0f0356f6020a2cdf99", "rejected_body_bytes": 28, "preview": "{\"heartbeat\": {\"status\": 0}}", "preview_truncated": false}	failed	Missing Bearer Token	\N	<ts>	\N	{"Host": "127.0.0.1:[..]", "Connection": "close", "Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Content-Length": "28"}	\N	0.0	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	<ts>	\N	request_rejected	\N	\N	\N	\N	\N
+ <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}	queued	\N	\N	<ts>	\N	{"Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Accept": "*/*", "Host": "127.0.0.1:38773", "Content-Length": "58"}	\N	\N	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
+ <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"rejected_body_sha256": "cb755fc252d5f15a58e660e781a8099fa5e0f3d84fba9d0f0356f6020a2cdf99", "rejected_body_bytes": 28, "preview": "{\"heartbeat\": {\"status\": 0}}", "preview_truncated": false}	failed	Missing Bearer Token	\N	<ts>	\N	{"Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Accept": "*/*", "Host": "127.0.0.1:38773", "Content-Length": "28"}	\N	0.0	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	<ts>	\N	request_rejected	\N	\N	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	req-0000	{"heartbeat": {"status": 0}, "monitor": {"name": "web-0"}, "msg": "\u00dcn\u00efc\u00f8d\u00e9 \u2713"}	processed	\N	1000	<ts>	create	{"Content-Type": "application/json"}	\N	\N	203.0.113.7	0	\N	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	req-0001	{"heartbeat": {"status": 1}, "monitor": {"name": "web-1"}, "msg": "\u00dcn\u00efc\u00f8d\u00e9 \u2713"}	failed	\N	\N	<ts>	\N	{"Content-Type": "application/json"}	\N	\N	203.0.113.7	0	\N	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	req-0002	{"heartbeat": {"status": 0}, "monitor": {"name": "web-2"}, "msg": "\u00dcn\u00efc\u00f8d\u00e9 \u2713"}	dlq	\N	\N	<ts>	\N	{"Content-Type": "application/json"}	\N	\N	203.0.113.7	0	\N	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
  ⋮
  hookwise:user-sessions:[..] set expiring ["OhC8y2r430-aMBrUptIIh8vPavtwh3oxprczk6MAsCw"]
  hookwise:user-sessions:[..] set expiring ["MWhvYLqcs91atC1oyuaEJ46XxnwGJktwiuxtdjZf5BM"]
  ## queued jobs
- {"args": ["cfg-alpha-0000000000000000000000000000000000000000000000000001", {"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}, "[..]"], "kwargs": {"headers": {"Connection": "close", "Content-Length": "58", "Content-Type": "application/json", "Host": "127.0.0.1:[..]", "User-Agent": "hookwise-harness/1"}, "log_id": "[..]", "source_ip": "127.0.0.1"}, "task": "hookwise.process_webhook"}
+ {"args": ["cfg-alpha-0000000000000000000000000000000000000000000000000001", {"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}, "[..]"], "kwargs": {"headers": {"Accept": "*/*", "Content-Length": "58", "Content-Type": "application/json", "Host": "127.0.0.1:38773", "User-Agent": "hookwise-harness/1"}, "log_id": "[..]", "source_ip": "127.0.0.1"}, "task": "hookwise.process_webhook"}
```

### 240-token-anon

Arguments: `GET /endpoint/token/cfg-echo-0000000000000000000000000000000000000000000000000000005`

at effects, line 28, column 237, char 2433: expected "….1\",\"headers\":{\"⟨H⟩ost\":\"127.0.0.1:", got "….1\",\"headers\":{\"⟨C⟩ontent-Type\":\"ap…"

effects:

```diff
  ⋮
  <uuid>	Charlie SOC	\N	cfg-charlie-0000000000000000000000000000000000000000000000000003	ACME	fernet(https://soc.example.com/hook)	$.score	5.0	\N	\N	True	<ts>	1	\N	hookwise	\N	$.severity	high	
  ## table customer_webhook_delivery
  ## table delivery_outbox
- <uuid>	<uuid>	hookwise.process_webhook	{"config_id":"cfg-alpha-0000000000000000000000000000000000000000000000000001","data":{"heartbeat":{"status":0},"monitor":{"name":"web-1"}},"request_id":"<uuid>","source_ip":"127.0.0.1","headers":{"Host":"127.0.0.1:[..]","Connection":"close","Content-Type":"application/json","User-Agent":"hookwise-harness/1","Content-Length":"58"},"log_id":"<uuid>"}	dispatched	1	\N	<ts>	<ts>
+ <uuid>	<uuid>	hookwise.process_webhook	{"config_id":"cfg-alpha-0000000000000000000000000000000000000000000000000001","data":{"heartbeat":{"status":0},"monitor":{"name":"web-1"}},"request_id":"<uuid>","source_ip":"127.0.0.1","headers":{"Content-Type":"application/json","User-Agent":"hookwise-harness/1","Accept":"*/*","Host":"127.0.0.1:38773","Content-Length":"58"},"log_id":"<uuid>"}	dispatched	1	\N	<ts>	<ts>
  ## table endpoint_tag
  <uuid>	db	<ts>
  <uuid>	newtag	<ts>
  ⋮
  cfg-delta-000000000000000000000000000000000000000000000000000004	Delta archived	fernet(delta-bearer-token-0004)	\N	\N	\N	\N	\N	\N	\N	heartbeat.status	0	1	\N	\N	\N	\N	\N	\N	<ts>	\N	False	False	\N	\N	False	2	\N	False	True	False	OK	\N	\N	\N	\N	False	24	\N	\N	\N	60	True	5	1	300	False	<ts>	\N	60	\N	False	\N	\N	\N	True	True
  cfg-echo-0000000000000000000000000000000000000000000000000000005	Echo rotate	fernet(echo-bearer-token-0005)	\N	\N	\N	\N	\N	\N	\N	heartbeat.status	0	1	\N	\N	\N	\N	\N	\N	<ts>	\N	True	False	\N	\N	False	0	\N	False	True	False	OK	\N	\N	\N	\N	False	24	\N	\N	<last4-ok>	60	True	5	1	300	False	\N	\N	60	\N	False	\N	\N	\N	True	True
  ## table webhook_log
- <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}	queued	\N	\N	<ts>	\N	{"Host": "127.0.0.1:[..]", "Connection": "close", "Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Content-Length": "58"}	\N	\N	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
- <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"rejected_body_sha256": "cb755fc252d5f15a58e660e781a8099fa5e0f3d84fba9d0f0356f6020a2cdf99", "rejected_body_bytes": 28, "preview": "{\"heartbeat\": {\"status\": 0}}", "preview_truncated": false}	failed	Missing Bearer Token	\N	<ts>	\N	{"Host": "127.0.0.1:[..]", "Connection": "close", "Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Content-Length": "28"}	\N	0.0	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	<ts>	\N	request_rejected	\N	\N	\N	\N	\N
+ <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}	queued	\N	\N	<ts>	\N	{"Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Accept": "*/*", "Host": "127.0.0.1:38773", "Content-Length": "58"}	\N	\N	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
+ <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"rejected_body_sha256": "cb755fc252d5f15a58e660e781a8099fa5e0f3d84fba9d0f0356f6020a2cdf99", "rejected_body_bytes": 28, "preview": "{\"heartbeat\": {\"status\": 0}}", "preview_truncated": false}	failed	Missing Bearer Token	\N	<ts>	\N	{"Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Accept": "*/*", "Host": "127.0.0.1:38773", "Content-Length": "28"}	\N	0.0	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	<ts>	\N	request_rejected	\N	\N	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	req-0000	{"heartbeat": {"status": 0}, "monitor": {"name": "web-0"}, "msg": "\u00dcn\u00efc\u00f8d\u00e9 \u2713"}	processed	\N	1000	<ts>	create	{"Content-Type": "application/json"}	\N	\N	203.0.113.7	0	\N	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	req-0001	{"heartbeat": {"status": 1}, "monitor": {"name": "web-1"}, "msg": "\u00dcn\u00efc\u00f8d\u00e9 \u2713"}	failed	\N	\N	<ts>	\N	{"Content-Type": "application/json"}	\N	\N	203.0.113.7	0	\N	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	req-0002	{"heartbeat": {"status": 0}, "monitor": {"name": "web-2"}, "msg": "\u00dcn\u00efc\u00f8d\u00e9 \u2713"}	dlq	\N	\N	<ts>	\N	{"Content-Type": "application/json"}	\N	\N	203.0.113.7	0	\N	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
  ⋮
  hookwise:user-sessions:[..] set expiring ["OhC8y2r430-aMBrUptIIh8vPavtwh3oxprczk6MAsCw"]
  hookwise:user-sessions:[..] set expiring ["MWhvYLqcs91atC1oyuaEJ46XxnwGJktwiuxtdjZf5BM"]
  ## queued jobs
- {"args": ["cfg-alpha-0000000000000000000000000000000000000000000000000001", {"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}, "[..]"], "kwargs": {"headers": {"Connection": "close", "Content-Length": "58", "Content-Type": "application/json", "Host": "127.0.0.1:[..]", "User-Agent": "hookwise-harness/1"}, "log_id": "[..]", "source_ip": "127.0.0.1"}, "task": "hookwise.process_webhook"}
+ {"args": ["cfg-alpha-0000000000000000000000000000000000000000000000000001", {"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}, "[..]"], "kwargs": {"headers": {"Accept": "*/*", "Content-Length": "58", "Content-Type": "application/json", "Host": "127.0.0.1:38773", "User-Agent": "hookwise-harness/1"}, "log_id": "[..]", "source_ip": "127.0.0.1"}, "task": "hookwise.process_webhook"}
```

### 241-rotate-xhr

Arguments: `POST /endpoint/rotate-token/cfg-echo-0000000000000000000000000000000000000000000000000000005`

at effects, line 29, column 237, char 2559: expected "….1\",\"headers\":{\"⟨H⟩ost\":\"127.0.0.1:", got "….1\",\"headers\":{\"⟨C⟩ontent-Type\":\"ap…"

effects:

```diff
  ⋮
  <uuid>	Charlie SOC	\N	cfg-charlie-0000000000000000000000000000000000000000000000000003	ACME	fernet(https://soc.example.com/hook)	$.score	5.0	\N	\N	True	<ts>	1	\N	hookwise	\N	$.severity	high	
  ## table customer_webhook_delivery
  ## table delivery_outbox
- <uuid>	<uuid>	hookwise.process_webhook	{"config_id":"cfg-alpha-0000000000000000000000000000000000000000000000000001","data":{"heartbeat":{"status":0},"monitor":{"name":"web-1"}},"request_id":"<uuid>","source_ip":"127.0.0.1","headers":{"Host":"127.0.0.1:[..]","Connection":"close","Content-Type":"application/json","User-Agent":"hookwise-harness/1","Content-Length":"58"},"log_id":"<uuid>"}	dispatched	1	\N	<ts>	<ts>
+ <uuid>	<uuid>	hookwise.process_webhook	{"config_id":"cfg-alpha-0000000000000000000000000000000000000000000000000001","data":{"heartbeat":{"status":0},"monitor":{"name":"web-1"}},"request_id":"<uuid>","source_ip":"127.0.0.1","headers":{"Content-Type":"application/json","User-Agent":"hookwise-harness/1","Accept":"*/*","Host":"127.0.0.1:38773","Content-Length":"58"},"log_id":"<uuid>"}	dispatched	1	\N	<ts>	<ts>
  ## table endpoint_tag
  <uuid>	db	<ts>
  <uuid>	newtag	<ts>
  ⋮
  cfg-delta-000000000000000000000000000000000000000000000000000004	Delta archived	fernet(delta-bearer-token-0004)	\N	\N	\N	\N	\N	\N	\N	heartbeat.status	0	1	\N	\N	\N	\N	\N	\N	<ts>	\N	False	False	\N	\N	False	2	\N	False	True	False	OK	\N	\N	\N	\N	False	24	\N	\N	\N	60	True	5	1	300	False	<ts>	\N	60	\N	False	\N	\N	\N	True	True
  cfg-echo-0000000000000000000000000000000000000000000000000000005	Echo rotate	fernet(beLPVe-vEjj00CCTgloBSaCs8P9XHx9v-_2Iouc6k4k)	\N	\N	\N	\N	\N	\N	\N	heartbeat.status	0	1	\N	\N	\N	\N	\N	<ts>	<ts>	\N	True	False	\N	\N	False	0	\N	False	True	False	OK	\N	\N	\N	\N	False	24	\N	\N	<last4-ok>	60	True	5	1	300	False	\N	\N	60	\N	False	\N	\N	\N	True	True
  ## table webhook_log
- <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}	queued	\N	\N	<ts>	\N	{"Host": "127.0.0.1:[..]", "Connection": "close", "Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Content-Length": "58"}	\N	\N	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
- <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"rejected_body_sha256": "cb755fc252d5f15a58e660e781a8099fa5e0f3d84fba9d0f0356f6020a2cdf99", "rejected_body_bytes": 28, "preview": "{\"heartbeat\": {\"status\": 0}}", "preview_truncated": false}	failed	Missing Bearer Token	\N	<ts>	\N	{"Host": "127.0.0.1:[..]", "Connection": "close", "Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Content-Length": "28"}	\N	0.0	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	<ts>	\N	request_rejected	\N	\N	\N	\N	\N
+ <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}	queued	\N	\N	<ts>	\N	{"Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Accept": "*/*", "Host": "127.0.0.1:38773", "Content-Length": "58"}	\N	\N	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
+ <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"rejected_body_sha256": "cb755fc252d5f15a58e660e781a8099fa5e0f3d84fba9d0f0356f6020a2cdf99", "rejected_body_bytes": 28, "preview": "{\"heartbeat\": {\"status\": 0}}", "preview_truncated": false}	failed	Missing Bearer Token	\N	<ts>	\N	{"Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Accept": "*/*", "Host": "127.0.0.1:38773", "Content-Length": "28"}	\N	0.0	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	<ts>	\N	request_rejected	\N	\N	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	req-0000	{"heartbeat": {"status": 0}, "monitor": {"name": "web-0"}, "msg": "\u00dcn\u00efc\u00f8d\u00e9 \u2713"}	processed	\N	1000	<ts>	create	{"Content-Type": "application/json"}	\N	\N	203.0.113.7	0	\N	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	req-0001	{"heartbeat": {"status": 1}, "monitor": {"name": "web-1"}, "msg": "\u00dcn\u00efc\u00f8d\u00e9 \u2713"}	failed	\N	\N	<ts>	\N	{"Content-Type": "application/json"}	\N	\N	203.0.113.7	0	\N	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	req-0002	{"heartbeat": {"status": 0}, "monitor": {"name": "web-2"}, "msg": "\u00dcn\u00efc\u00f8d\u00e9 \u2713"}	dlq	\N	\N	<ts>	\N	{"Content-Type": "application/json"}	\N	\N	203.0.113.7	0	\N	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
  ⋮
  hookwise:user-sessions:[..] set expiring ["OhC8y2r430-aMBrUptIIh8vPavtwh3oxprczk6MAsCw"]
  hookwise:user-sessions:[..] set expiring ["MWhvYLqcs91atC1oyuaEJ46XxnwGJktwiuxtdjZf5BM"]
  ## queued jobs
- {"args": ["cfg-alpha-0000000000000000000000000000000000000000000000000001", {"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}, "[..]"], "kwargs": {"headers": {"Connection": "close", "Content-Length": "58", "Content-Type": "application/json", "Host": "127.0.0.1:[..]", "User-Agent": "hookwise-harness/1"}, "log_id": "[..]", "source_ip": "127.0.0.1"}, "task": "hookwise.process_webhook"}
+ {"args": ["cfg-alpha-0000000000000000000000000000000000000000000000000001", {"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}, "[..]"], "kwargs": {"headers": {"Accept": "*/*", "Content-Length": "58", "Content-Type": "application/json", "Host": "127.0.0.1:38773", "User-Agent": "hookwise-harness/1"}, "log_id": "[..]", "source_ip": "127.0.0.1"}, "task": "hookwise.process_webhook"}
```

### 242-rotate-json

Arguments: `POST /endpoint/rotate-token/cfg-echo-0000000000000000000000000000000000000000000000000000005`

at effects, line 30, column 237, char 2688: expected "….1\",\"headers\":{\"⟨H⟩ost\":\"127.0.0.1:", got "….1\",\"headers\":{\"⟨C⟩ontent-Type\":\"ap…"

effects:

```diff
  ⋮
  <uuid>	Charlie SOC	\N	cfg-charlie-0000000000000000000000000000000000000000000000000003	ACME	fernet(https://soc.example.com/hook)	$.score	5.0	\N	\N	True	<ts>	1	\N	hookwise	\N	$.severity	high	
  ## table customer_webhook_delivery
  ## table delivery_outbox
- <uuid>	<uuid>	hookwise.process_webhook	{"config_id":"cfg-alpha-0000000000000000000000000000000000000000000000000001","data":{"heartbeat":{"status":0},"monitor":{"name":"web-1"}},"request_id":"<uuid>","source_ip":"127.0.0.1","headers":{"Host":"127.0.0.1:[..]","Connection":"close","Content-Type":"application/json","User-Agent":"hookwise-harness/1","Content-Length":"58"},"log_id":"<uuid>"}	dispatched	1	\N	<ts>	<ts>
+ <uuid>	<uuid>	hookwise.process_webhook	{"config_id":"cfg-alpha-0000000000000000000000000000000000000000000000000001","data":{"heartbeat":{"status":0},"monitor":{"name":"web-1"}},"request_id":"<uuid>","source_ip":"127.0.0.1","headers":{"Content-Type":"application/json","User-Agent":"hookwise-harness/1","Accept":"*/*","Host":"127.0.0.1:38773","Content-Length":"58"},"log_id":"<uuid>"}	dispatched	1	\N	<ts>	<ts>
  ## table endpoint_tag
  <uuid>	db	<ts>
  <uuid>	newtag	<ts>
  ⋮
  cfg-delta-000000000000000000000000000000000000000000000000000004	Delta archived	fernet(delta-bearer-token-0004)	\N	\N	\N	\N	\N	\N	\N	heartbeat.status	0	1	\N	\N	\N	\N	\N	\N	<ts>	\N	False	False	\N	\N	False	2	\N	False	True	False	OK	\N	\N	\N	\N	False	24	\N	\N	\N	60	True	5	1	300	False	<ts>	\N	60	\N	False	\N	\N	\N	True	True
  cfg-echo-0000000000000000000000000000000000000000000000000000005	Echo rotate	fernet(PpDfr5JV1yDoTIF6aPjJ0s7sY7z7lZ-LT1qWD6v0pPw)	\N	\N	\N	\N	\N	\N	\N	heartbeat.status	0	1	\N	\N	\N	\N	\N	<ts>	<ts>	\N	True	False	\N	\N	False	0	\N	False	True	False	OK	\N	\N	\N	\N	False	24	\N	\N	<last4-ok>	60	True	5	1	300	False	\N	\N	60	\N	False	\N	\N	\N	True	True
  ## table webhook_log
- <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}	queued	\N	\N	<ts>	\N	{"Host": "127.0.0.1:[..]", "Connection": "close", "Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Content-Length": "58"}	\N	\N	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
- <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"rejected_body_sha256": "cb755fc252d5f15a58e660e781a8099fa5e0f3d84fba9d0f0356f6020a2cdf99", "rejected_body_bytes": 28, "preview": "{\"heartbeat\": {\"status\": 0}}", "preview_truncated": false}	failed	Missing Bearer Token	\N	<ts>	\N	{"Host": "127.0.0.1:[..]", "Connection": "close", "Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Content-Length": "28"}	\N	0.0	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	<ts>	\N	request_rejected	\N	\N	\N	\N	\N
+ <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}	queued	\N	\N	<ts>	\N	{"Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Accept": "*/*", "Host": "127.0.0.1:38773", "Content-Length": "58"}	\N	\N	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
+ <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"rejected_body_sha256": "cb755fc252d5f15a58e660e781a8099fa5e0f3d84fba9d0f0356f6020a2cdf99", "rejected_body_bytes": 28, "preview": "{\"heartbeat\": {\"status\": 0}}", "preview_truncated": false}	failed	Missing Bearer Token	\N	<ts>	\N	{"Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Accept": "*/*", "Host": "127.0.0.1:38773", "Content-Length": "28"}	\N	0.0	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	<ts>	\N	request_rejected	\N	\N	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	req-0000	{"heartbeat": {"status": 0}, "monitor": {"name": "web-0"}, "msg": "\u00dcn\u00efc\u00f8d\u00e9 \u2713"}	processed	\N	1000	<ts>	create	{"Content-Type": "application/json"}	\N	\N	203.0.113.7	0	\N	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	req-0001	{"heartbeat": {"status": 1}, "monitor": {"name": "web-1"}, "msg": "\u00dcn\u00efc\u00f8d\u00e9 \u2713"}	failed	\N	\N	<ts>	\N	{"Content-Type": "application/json"}	\N	\N	203.0.113.7	0	\N	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	req-0002	{"heartbeat": {"status": 0}, "monitor": {"name": "web-2"}, "msg": "\u00dcn\u00efc\u00f8d\u00e9 \u2713"}	dlq	\N	\N	<ts>	\N	{"Content-Type": "application/json"}	\N	\N	203.0.113.7	0	\N	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
  ⋮
  hookwise:user-sessions:[..] set expiring ["OhC8y2r430-aMBrUptIIh8vPavtwh3oxprczk6MAsCw"]
  hookwise:user-sessions:[..] set expiring ["MWhvYLqcs91atC1oyuaEJ46XxnwGJktwiuxtdjZf5BM"]
  ## queued jobs
- {"args": ["cfg-alpha-0000000000000000000000000000000000000000000000000001", {"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}, "[..]"], "kwargs": {"headers": {"Connection": "close", "Content-Length": "58", "Content-Type": "application/json", "Host": "127.0.0.1:[..]", "User-Agent": "hookwise-harness/1"}, "log_id": "[..]", "source_ip": "127.0.0.1"}, "task": "hookwise.process_webhook"}
+ {"args": ["cfg-alpha-0000000000000000000000000000000000000000000000000001", {"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}, "[..]"], "kwargs": {"headers": {"Accept": "*/*", "Content-Length": "58", "Content-Type": "application/json", "Host": "127.0.0.1:38773", "User-Agent": "hookwise-harness/1"}, "log_id": "[..]", "source_ip": "127.0.0.1"}, "task": "hookwise.process_webhook"}
```

### 243-rotate-redirect

Arguments: `POST /endpoint/rotate-token/cfg-echo-0000000000000000000000000000000000000000000000000000005`

at effects, line 31, column 237, char 2814: expected "….1\",\"headers\":{\"⟨H⟩ost\":\"127.0.0.1:", got "….1\",\"headers\":{\"⟨C⟩ontent-Type\":\"ap…"

effects:

```diff
  ⋮
  <uuid>	Charlie SOC	\N	cfg-charlie-0000000000000000000000000000000000000000000000000003	ACME	fernet(https://soc.example.com/hook)	$.score	5.0	\N	\N	True	<ts>	1	\N	hookwise	\N	$.severity	high	
  ## table customer_webhook_delivery
  ## table delivery_outbox
- <uuid>	<uuid>	hookwise.process_webhook	{"config_id":"cfg-alpha-0000000000000000000000000000000000000000000000000001","data":{"heartbeat":{"status":0},"monitor":{"name":"web-1"}},"request_id":"<uuid>","source_ip":"127.0.0.1","headers":{"Host":"127.0.0.1:[..]","Connection":"close","Content-Type":"application/json","User-Agent":"hookwise-harness/1","Content-Length":"58"},"log_id":"<uuid>"}	dispatched	1	\N	<ts>	<ts>
+ <uuid>	<uuid>	hookwise.process_webhook	{"config_id":"cfg-alpha-0000000000000000000000000000000000000000000000000001","data":{"heartbeat":{"status":0},"monitor":{"name":"web-1"}},"request_id":"<uuid>","source_ip":"127.0.0.1","headers":{"Content-Type":"application/json","User-Agent":"hookwise-harness/1","Accept":"*/*","Host":"127.0.0.1:38773","Content-Length":"58"},"log_id":"<uuid>"}	dispatched	1	\N	<ts>	<ts>
  ## table endpoint_tag
  <uuid>	db	<ts>
  <uuid>	newtag	<ts>
  ⋮
  cfg-delta-000000000000000000000000000000000000000000000000000004	Delta archived	fernet(delta-bearer-token-0004)	\N	\N	\N	\N	\N	\N	\N	heartbeat.status	0	1	\N	\N	\N	\N	\N	\N	<ts>	\N	False	False	\N	\N	False	2	\N	False	True	False	OK	\N	\N	\N	\N	False	24	\N	\N	\N	60	True	5	1	300	False	<ts>	\N	60	\N	False	\N	\N	\N	True	True
  cfg-echo-0000000000000000000000000000000000000000000000000000005	Echo rotate	fernet(zYO5k4z6QX7qvig0rZZFLLSbxCsInqNJ1ogWBGUVR-k)	\N	\N	\N	\N	\N	\N	\N	heartbeat.status	0	1	\N	\N	\N	\N	\N	<ts>	<ts>	\N	True	False	\N	\N	False	0	\N	False	True	False	OK	\N	\N	\N	\N	False	24	\N	\N	<last4-ok>	60	True	5	1	300	False	\N	\N	60	\N	False	\N	\N	\N	True	True
  ## table webhook_log
- <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}	queued	\N	\N	<ts>	\N	{"Host": "127.0.0.1:[..]", "Connection": "close", "Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Content-Length": "58"}	\N	\N	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
- <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"rejected_body_sha256": "cb755fc252d5f15a58e660e781a8099fa5e0f3d84fba9d0f0356f6020a2cdf99", "rejected_body_bytes": 28, "preview": "{\"heartbeat\": {\"status\": 0}}", "preview_truncated": false}	failed	Missing Bearer Token	\N	<ts>	\N	{"Host": "127.0.0.1:[..]", "Connection": "close", "Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Content-Length": "28"}	\N	0.0	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	<ts>	\N	request_rejected	\N	\N	\N	\N	\N
+ <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}	queued	\N	\N	<ts>	\N	{"Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Accept": "*/*", "Host": "127.0.0.1:38773", "Content-Length": "58"}	\N	\N	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
+ <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"rejected_body_sha256": "cb755fc252d5f15a58e660e781a8099fa5e0f3d84fba9d0f0356f6020a2cdf99", "rejected_body_bytes": 28, "preview": "{\"heartbeat\": {\"status\": 0}}", "preview_truncated": false}	failed	Missing Bearer Token	\N	<ts>	\N	{"Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Accept": "*/*", "Host": "127.0.0.1:38773", "Content-Length": "28"}	\N	0.0	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	<ts>	\N	request_rejected	\N	\N	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	req-0000	{"heartbeat": {"status": 0}, "monitor": {"name": "web-0"}, "msg": "\u00dcn\u00efc\u00f8d\u00e9 \u2713"}	processed	\N	1000	<ts>	create	{"Content-Type": "application/json"}	\N	\N	203.0.113.7	0	\N	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	req-0001	{"heartbeat": {"status": 1}, "monitor": {"name": "web-1"}, "msg": "\u00dcn\u00efc\u00f8d\u00e9 \u2713"}	failed	\N	\N	<ts>	\N	{"Content-Type": "application/json"}	\N	\N	203.0.113.7	0	\N	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	req-0002	{"heartbeat": {"status": 0}, "monitor": {"name": "web-2"}, "msg": "\u00dcn\u00efc\u00f8d\u00e9 \u2713"}	dlq	\N	\N	<ts>	\N	{"Content-Type": "application/json"}	\N	\N	203.0.113.7	0	\N	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
  ⋮
  hookwise:user-sessions:[..] set expiring ["OhC8y2r430-aMBrUptIIh8vPavtwh3oxprczk6MAsCw"]
  hookwise:user-sessions:[..] set expiring ["MWhvYLqcs91atC1oyuaEJ46XxnwGJktwiuxtdjZf5BM"]
  ## queued jobs
- {"args": ["cfg-alpha-0000000000000000000000000000000000000000000000000001", {"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}, "[..]"], "kwargs": {"headers": {"Connection": "close", "Content-Length": "58", "Content-Type": "application/json", "Host": "127.0.0.1:[..]", "User-Agent": "hookwise-harness/1"}, "log_id": "[..]", "source_ip": "127.0.0.1"}, "task": "hookwise.process_webhook"}
+ {"args": ["cfg-alpha-0000000000000000000000000000000000000000000000000001", {"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}, "[..]"], "kwargs": {"headers": {"Accept": "*/*", "Content-Length": "58", "Content-Type": "application/json", "Host": "127.0.0.1:38773", "User-Agent": "hookwise-harness/1"}, "log_id": "[..]", "source_ip": "127.0.0.1"}, "task": "hookwise.process_webhook"}
```

### 244-rotate-viewer

Arguments: `POST /endpoint/rotate-token/cfg-echo-0000000000000000000000000000000000000000000000000000005`

at effects, line 32, column 237, char 2967: expected "….1\",\"headers\":{\"⟨H⟩ost\":\"127.0.0.1:", got "….1\",\"headers\":{\"⟨C⟩ontent-Type\":\"ap…"

effects:

```diff
  ⋮
  <uuid>	Charlie SOC	\N	cfg-charlie-0000000000000000000000000000000000000000000000000003	ACME	fernet(https://soc.example.com/hook)	$.score	5.0	\N	\N	True	<ts>	1	\N	hookwise	\N	$.severity	high	
  ## table customer_webhook_delivery
  ## table delivery_outbox
- <uuid>	<uuid>	hookwise.process_webhook	{"config_id":"cfg-alpha-0000000000000000000000000000000000000000000000000001","data":{"heartbeat":{"status":0},"monitor":{"name":"web-1"}},"request_id":"<uuid>","source_ip":"127.0.0.1","headers":{"Host":"127.0.0.1:[..]","Connection":"close","Content-Type":"application/json","User-Agent":"hookwise-harness/1","Content-Length":"58"},"log_id":"<uuid>"}	dispatched	1	\N	<ts>	<ts>
+ <uuid>	<uuid>	hookwise.process_webhook	{"config_id":"cfg-alpha-0000000000000000000000000000000000000000000000000001","data":{"heartbeat":{"status":0},"monitor":{"name":"web-1"}},"request_id":"<uuid>","source_ip":"127.0.0.1","headers":{"Content-Type":"application/json","User-Agent":"hookwise-harness/1","Accept":"*/*","Host":"127.0.0.1:38773","Content-Length":"58"},"log_id":"<uuid>"}	dispatched	1	\N	<ts>	<ts>
  ## table endpoint_tag
  <uuid>	db	<ts>
  <uuid>	newtag	<ts>
  ⋮
  cfg-delta-000000000000000000000000000000000000000000000000000004	Delta archived	fernet(delta-bearer-token-0004)	\N	\N	\N	\N	\N	\N	\N	heartbeat.status	0	1	\N	\N	\N	\N	\N	\N	<ts>	\N	False	False	\N	\N	False	2	\N	False	True	False	OK	\N	\N	\N	\N	False	24	\N	\N	\N	60	True	5	1	300	False	<ts>	\N	60	\N	False	\N	\N	\N	True	True
  cfg-echo-0000000000000000000000000000000000000000000000000000005	Echo rotate	fernet(zYO5k4z6QX7qvig0rZZFLLSbxCsInqNJ1ogWBGUVR-k)	\N	\N	\N	\N	\N	\N	\N	heartbeat.status	0	1	\N	\N	\N	\N	\N	<ts>	<ts>	\N	True	False	\N	\N	False	0	\N	False	True	False	OK	\N	\N	\N	\N	False	24	\N	\N	<last4-ok>	60	True	5	1	300	False	\N	\N	60	\N	False	\N	\N	\N	True	True
  ## table webhook_log
- <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}	queued	\N	\N	<ts>	\N	{"Host": "127.0.0.1:[..]", "Connection": "close", "Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Content-Length": "58"}	\N	\N	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
- <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"rejected_body_sha256": "cb755fc252d5f15a58e660e781a8099fa5e0f3d84fba9d0f0356f6020a2cdf99", "rejected_body_bytes": 28, "preview": "{\"heartbeat\": {\"status\": 0}}", "preview_truncated": false}	failed	Missing Bearer Token	\N	<ts>	\N	{"Host": "127.0.0.1:[..]", "Connection": "close", "Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Content-Length": "28"}	\N	0.0	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	<ts>	\N	request_rejected	\N	\N	\N	\N	\N
+ <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}	queued	\N	\N	<ts>	\N	{"Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Accept": "*/*", "Host": "127.0.0.1:38773", "Content-Length": "58"}	\N	\N	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
+ <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"rejected_body_sha256": "cb755fc252d5f15a58e660e781a8099fa5e0f3d84fba9d0f0356f6020a2cdf99", "rejected_body_bytes": 28, "preview": "{\"heartbeat\": {\"status\": 0}}", "preview_truncated": false}	failed	Missing Bearer Token	\N	<ts>	\N	{"Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Accept": "*/*", "Host": "127.0.0.1:38773", "Content-Length": "28"}	\N	0.0	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	<ts>	\N	request_rejected	\N	\N	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	req-0000	{"heartbeat": {"status": 0}, "monitor": {"name": "web-0"}, "msg": "\u00dcn\u00efc\u00f8d\u00e9 \u2713"}	processed	\N	1000	<ts>	create	{"Content-Type": "application/json"}	\N	\N	203.0.113.7	0	\N	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	req-0001	{"heartbeat": {"status": 1}, "monitor": {"name": "web-1"}, "msg": "\u00dcn\u00efc\u00f8d\u00e9 \u2713"}	failed	\N	\N	<ts>	\N	{"Content-Type": "application/json"}	\N	\N	203.0.113.7	0	\N	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	req-0002	{"heartbeat": {"status": 0}, "monitor": {"name": "web-2"}, "msg": "\u00dcn\u00efc\u00f8d\u00e9 \u2713"}	dlq	\N	\N	<ts>	\N	{"Content-Type": "application/json"}	\N	\N	203.0.113.7	0	\N	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
  ⋮
  hookwise:user-sessions:[..] set expiring ["OhC8y2r430-aMBrUptIIh8vPavtwh3oxprczk6MAsCw"]
  hookwise:user-sessions:[..] set expiring ["MWhvYLqcs91atC1oyuaEJ46XxnwGJktwiuxtdjZf5BM"]
  ## queued jobs
- {"args": ["cfg-alpha-0000000000000000000000000000000000000000000000000001", {"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}, "[..]"], "kwargs": {"headers": {"Connection": "close", "Content-Length": "58", "Content-Type": "application/json", "Host": "127.0.0.1:[..]", "User-Agent": "hookwise-harness/1"}, "log_id": "[..]", "source_ip": "127.0.0.1"}, "task": "hookwise.process_webhook"}
+ {"args": ["cfg-alpha-0000000000000000000000000000000000000000000000000001", {"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}, "[..]"], "kwargs": {"headers": {"Accept": "*/*", "Content-Length": "58", "Content-Type": "application/json", "Host": "127.0.0.1:38773", "User-Agent": "hookwise-harness/1"}, "log_id": "[..]", "source_ip": "127.0.0.1"}, "task": "hookwise.process_webhook"}
```

### 245-rotate-missing

Arguments: `POST /endpoint/rotate-token/cfg-missing`

at effects, line 32, column 237, char 2967: expected "….1\",\"headers\":{\"⟨H⟩ost\":\"127.0.0.1:", got "….1\",\"headers\":{\"⟨C⟩ontent-Type\":\"ap…"

effects:

```diff
  ⋮
  <uuid>	Charlie SOC	\N	cfg-charlie-0000000000000000000000000000000000000000000000000003	ACME	fernet(https://soc.example.com/hook)	$.score	5.0	\N	\N	True	<ts>	1	\N	hookwise	\N	$.severity	high	
  ## table customer_webhook_delivery
  ## table delivery_outbox
- <uuid>	<uuid>	hookwise.process_webhook	{"config_id":"cfg-alpha-0000000000000000000000000000000000000000000000000001","data":{"heartbeat":{"status":0},"monitor":{"name":"web-1"}},"request_id":"<uuid>","source_ip":"127.0.0.1","headers":{"Host":"127.0.0.1:[..]","Connection":"close","Content-Type":"application/json","User-Agent":"hookwise-harness/1","Content-Length":"58"},"log_id":"<uuid>"}	dispatched	1	\N	<ts>	<ts>
+ <uuid>	<uuid>	hookwise.process_webhook	{"config_id":"cfg-alpha-0000000000000000000000000000000000000000000000000001","data":{"heartbeat":{"status":0},"monitor":{"name":"web-1"}},"request_id":"<uuid>","source_ip":"127.0.0.1","headers":{"Content-Type":"application/json","User-Agent":"hookwise-harness/1","Accept":"*/*","Host":"127.0.0.1:38773","Content-Length":"58"},"log_id":"<uuid>"}	dispatched	1	\N	<ts>	<ts>
  ## table endpoint_tag
  <uuid>	db	<ts>
  <uuid>	newtag	<ts>
  ⋮
  cfg-delta-000000000000000000000000000000000000000000000000000004	Delta archived	fernet(delta-bearer-token-0004)	\N	\N	\N	\N	\N	\N	\N	heartbeat.status	0	1	\N	\N	\N	\N	\N	\N	<ts>	\N	False	False	\N	\N	False	2	\N	False	True	False	OK	\N	\N	\N	\N	False	24	\N	\N	\N	60	True	5	1	300	False	<ts>	\N	60	\N	False	\N	\N	\N	True	True
  cfg-echo-0000000000000000000000000000000000000000000000000000005	Echo rotate	fernet(zYO5k4z6QX7qvig0rZZFLLSbxCsInqNJ1ogWBGUVR-k)	\N	\N	\N	\N	\N	\N	\N	heartbeat.status	0	1	\N	\N	\N	\N	\N	<ts>	<ts>	\N	True	False	\N	\N	False	0	\N	False	True	False	OK	\N	\N	\N	\N	False	24	\N	\N	<last4-ok>	60	True	5	1	300	False	\N	\N	60	\N	False	\N	\N	\N	True	True
  ## table webhook_log
- <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}	queued	\N	\N	<ts>	\N	{"Host": "127.0.0.1:[..]", "Connection": "close", "Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Content-Length": "58"}	\N	\N	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
- <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"rejected_body_sha256": "cb755fc252d5f15a58e660e781a8099fa5e0f3d84fba9d0f0356f6020a2cdf99", "rejected_body_bytes": 28, "preview": "{\"heartbeat\": {\"status\": 0}}", "preview_truncated": false}	failed	Missing Bearer Token	\N	<ts>	\N	{"Host": "127.0.0.1:[..]", "Connection": "close", "Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Content-Length": "28"}	\N	0.0	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	<ts>	\N	request_rejected	\N	\N	\N	\N	\N
+ <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}	queued	\N	\N	<ts>	\N	{"Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Accept": "*/*", "Host": "127.0.0.1:38773", "Content-Length": "58"}	\N	\N	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
+ <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"rejected_body_sha256": "cb755fc252d5f15a58e660e781a8099fa5e0f3d84fba9d0f0356f6020a2cdf99", "rejected_body_bytes": 28, "preview": "{\"heartbeat\": {\"status\": 0}}", "preview_truncated": false}	failed	Missing Bearer Token	\N	<ts>	\N	{"Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Accept": "*/*", "Host": "127.0.0.1:38773", "Content-Length": "28"}	\N	0.0	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	<ts>	\N	request_rejected	\N	\N	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	req-0000	{"heartbeat": {"status": 0}, "monitor": {"name": "web-0"}, "msg": "\u00dcn\u00efc\u00f8d\u00e9 \u2713"}	processed	\N	1000	<ts>	create	{"Content-Type": "application/json"}	\N	\N	203.0.113.7	0	\N	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	req-0001	{"heartbeat": {"status": 1}, "monitor": {"name": "web-1"}, "msg": "\u00dcn\u00efc\u00f8d\u00e9 \u2713"}	failed	\N	\N	<ts>	\N	{"Content-Type": "application/json"}	\N	\N	203.0.113.7	0	\N	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	req-0002	{"heartbeat": {"status": 0}, "monitor": {"name": "web-2"}, "msg": "\u00dcn\u00efc\u00f8d\u00e9 \u2713"}	dlq	\N	\N	<ts>	\N	{"Content-Type": "application/json"}	\N	\N	203.0.113.7	0	\N	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
  ⋮
  hookwise:user-sessions:[..] set expiring ["OhC8y2r430-aMBrUptIIh8vPavtwh3oxprczk6MAsCw"]
  hookwise:user-sessions:[..] set expiring ["MWhvYLqcs91atC1oyuaEJ46XxnwGJktwiuxtdjZf5BM"]
  ## queued jobs
- {"args": ["cfg-alpha-0000000000000000000000000000000000000000000000000001", {"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}, "[..]"], "kwargs": {"headers": {"Connection": "close", "Content-Length": "58", "Content-Type": "application/json", "Host": "127.0.0.1:[..]", "User-Agent": "hookwise-harness/1"}, "log_id": "[..]", "source_ip": "127.0.0.1"}, "task": "hookwise.process_webhook"}
+ {"args": ["cfg-alpha-0000000000000000000000000000000000000000000000000001", {"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}, "[..]"], "kwargs": {"headers": {"Accept": "*/*", "Content-Length": "58", "Content-Type": "application/json", "Host": "127.0.0.1:38773", "User-Agent": "hookwise-harness/1"}, "log_id": "[..]", "source_ip": "127.0.0.1"}, "task": "hookwise.process_webhook"}
```

### 246-quick-name

Arguments: `POST /endpoint/quick-update/cfg-charlie-0000000000000000000000000000000000000000000000000003`

at effects, line 33, column 237, char 3141: expected "….1\",\"headers\":{\"⟨H⟩ost\":\"127.0.0.1:", got "….1\",\"headers\":{\"⟨C⟩ontent-Type\":\"ap…"

effects:

```diff
  ⋮
  <uuid>	Charlie SOC	\N	cfg-charlie-0000000000000000000000000000000000000000000000000003	ACME	fernet(https://soc.example.com/hook)	$.score	5.0	\N	\N	True	<ts>	1	\N	hookwise	\N	$.severity	high	
  ## table customer_webhook_delivery
  ## table delivery_outbox
- <uuid>	<uuid>	hookwise.process_webhook	{"config_id":"cfg-alpha-0000000000000000000000000000000000000000000000000001","data":{"heartbeat":{"status":0},"monitor":{"name":"web-1"}},"request_id":"<uuid>","source_ip":"127.0.0.1","headers":{"Host":"127.0.0.1:[..]","Connection":"close","Content-Type":"application/json","User-Agent":"hookwise-harness/1","Content-Length":"58"},"log_id":"<uuid>"}	dispatched	1	\N	<ts>	<ts>
+ <uuid>	<uuid>	hookwise.process_webhook	{"config_id":"cfg-alpha-0000000000000000000000000000000000000000000000000001","data":{"heartbeat":{"status":0},"monitor":{"name":"web-1"}},"request_id":"<uuid>","source_ip":"127.0.0.1","headers":{"Content-Type":"application/json","User-Agent":"hookwise-harness/1","Accept":"*/*","Host":"127.0.0.1:38773","Content-Length":"58"},"log_id":"<uuid>"}	dispatched	1	\N	<ts>	<ts>
  ## table endpoint_tag
  <uuid>	db	<ts>
  <uuid>	newtag	<ts>
  ⋮
  cfg-delta-000000000000000000000000000000000000000000000000000004	Delta archived	fernet(delta-bearer-token-0004)	\N	\N	\N	\N	\N	\N	\N	heartbeat.status	0	1	\N	\N	\N	\N	\N	\N	<ts>	\N	False	False	\N	\N	False	2	\N	False	True	False	OK	\N	\N	\N	\N	False	24	\N	\N	\N	60	True	5	1	300	False	<ts>	\N	60	\N	False	\N	\N	\N	True	True
  cfg-echo-0000000000000000000000000000000000000000000000000000005	Echo rotate	fernet(zYO5k4z6QX7qvig0rZZFLLSbxCsInqNJ1ogWBGUVR-k)	\N	\N	\N	\N	\N	\N	\N	heartbeat.status	0	1	\N	\N	\N	\N	\N	<ts>	<ts>	\N	True	False	\N	\N	False	0	\N	False	True	False	OK	\N	\N	\N	\N	False	24	\N	\N	<last4-ok>	60	True	5	1	300	False	\N	\N	60	\N	False	\N	\N	\N	True	True
  ## table webhook_log
- <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}	queued	\N	\N	<ts>	\N	{"Host": "127.0.0.1:[..]", "Connection": "close", "Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Content-Length": "58"}	\N	\N	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
- <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"rejected_body_sha256": "cb755fc252d5f15a58e660e781a8099fa5e0f3d84fba9d0f0356f6020a2cdf99", "rejected_body_bytes": 28, "preview": "{\"heartbeat\": {\"status\": 0}}", "preview_truncated": false}	failed	Missing Bearer Token	\N	<ts>	\N	{"Host": "127.0.0.1:[..]", "Connection": "close", "Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Content-Length": "28"}	\N	0.0	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	<ts>	\N	request_rejected	\N	\N	\N	\N	\N
+ <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}	queued	\N	\N	<ts>	\N	{"Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Accept": "*/*", "Host": "127.0.0.1:38773", "Content-Length": "58"}	\N	\N	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
+ <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"rejected_body_sha256": "cb755fc252d5f15a58e660e781a8099fa5e0f3d84fba9d0f0356f6020a2cdf99", "rejected_body_bytes": 28, "preview": "{\"heartbeat\": {\"status\": 0}}", "preview_truncated": false}	failed	Missing Bearer Token	\N	<ts>	\N	{"Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Accept": "*/*", "Host": "127.0.0.1:38773", "Content-Length": "28"}	\N	0.0	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	<ts>	\N	request_rejected	\N	\N	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	req-0000	{"heartbeat": {"status": 0}, "monitor": {"name": "web-0"}, "msg": "\u00dcn\u00efc\u00f8d\u00e9 \u2713"}	processed	\N	1000	<ts>	create	{"Content-Type": "application/json"}	\N	\N	203.0.113.7	0	\N	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	req-0001	{"heartbeat": {"status": 1}, "monitor": {"name": "web-1"}, "msg": "\u00dcn\u00efc\u00f8d\u00e9 \u2713"}	failed	\N	\N	<ts>	\N	{"Content-Type": "application/json"}	\N	\N	203.0.113.7	0	\N	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	req-0002	{"heartbeat": {"status": 0}, "monitor": {"name": "web-2"}, "msg": "\u00dcn\u00efc\u00f8d\u00e9 \u2713"}	dlq	\N	\N	<ts>	\N	{"Content-Type": "application/json"}	\N	\N	203.0.113.7	0	\N	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
  ⋮
  hookwise:user-sessions:[..] set expiring ["OhC8y2r430-aMBrUptIIh8vPavtwh3oxprczk6MAsCw"]
  hookwise:user-sessions:[..] set expiring ["MWhvYLqcs91atC1oyuaEJ46XxnwGJktwiuxtdjZf5BM"]
  ## queued jobs
- {"args": ["cfg-alpha-0000000000000000000000000000000000000000000000000001", {"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}, "[..]"], "kwargs": {"headers": {"Connection": "close", "Content-Length": "58", "Content-Type": "application/json", "Host": "127.0.0.1:[..]", "User-Agent": "hookwise-harness/1"}, "log_id": "[..]", "source_ip": "127.0.0.1"}, "task": "hookwise.process_webhook"}
+ {"args": ["cfg-alpha-0000000000000000000000000000000000000000000000000001", {"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}, "[..]"], "kwargs": {"headers": {"Accept": "*/*", "Content-Length": "58", "Content-Type": "application/json", "Host": "127.0.0.1:38773", "User-Agent": "hookwise-harness/1"}, "log_id": "[..]", "source_ip": "127.0.0.1"}, "task": "hookwise.process_webhook"}
```

### 247-quick-name-empty

Arguments: `POST /endpoint/quick-update/cfg-charlie-0000000000000000000000000000000000000000000000000003`

at effects, line 33, column 237, char 3141: expected "….1\",\"headers\":{\"⟨H⟩ost\":\"127.0.0.1:", got "….1\",\"headers\":{\"⟨C⟩ontent-Type\":\"ap…"

effects:

```diff
  ⋮
  <uuid>	Charlie SOC	\N	cfg-charlie-0000000000000000000000000000000000000000000000000003	ACME	fernet(https://soc.example.com/hook)	$.score	5.0	\N	\N	True	<ts>	1	\N	hookwise	\N	$.severity	high	
  ## table customer_webhook_delivery
  ## table delivery_outbox
- <uuid>	<uuid>	hookwise.process_webhook	{"config_id":"cfg-alpha-0000000000000000000000000000000000000000000000000001","data":{"heartbeat":{"status":0},"monitor":{"name":"web-1"}},"request_id":"<uuid>","source_ip":"127.0.0.1","headers":{"Host":"127.0.0.1:[..]","Connection":"close","Content-Type":"application/json","User-Agent":"hookwise-harness/1","Content-Length":"58"},"log_id":"<uuid>"}	dispatched	1	\N	<ts>	<ts>
+ <uuid>	<uuid>	hookwise.process_webhook	{"config_id":"cfg-alpha-0000000000000000000000000000000000000000000000000001","data":{"heartbeat":{"status":0},"monitor":{"name":"web-1"}},"request_id":"<uuid>","source_ip":"127.0.0.1","headers":{"Content-Type":"application/json","User-Agent":"hookwise-harness/1","Accept":"*/*","Host":"127.0.0.1:38773","Content-Length":"58"},"log_id":"<uuid>"}	dispatched	1	\N	<ts>	<ts>
  ## table endpoint_tag
  <uuid>	db	<ts>
  <uuid>	newtag	<ts>
  ⋮
  cfg-delta-000000000000000000000000000000000000000000000000000004	Delta archived	fernet(delta-bearer-token-0004)	\N	\N	\N	\N	\N	\N	\N	heartbeat.status	0	1	\N	\N	\N	\N	\N	\N	<ts>	\N	False	False	\N	\N	False	2	\N	False	True	False	OK	\N	\N	\N	\N	False	24	\N	\N	\N	60	True	5	1	300	False	<ts>	\N	60	\N	False	\N	\N	\N	True	True
  cfg-echo-0000000000000000000000000000000000000000000000000000005	Echo rotate	fernet(zYO5k4z6QX7qvig0rZZFLLSbxCsInqNJ1ogWBGUVR-k)	\N	\N	\N	\N	\N	\N	\N	heartbeat.status	0	1	\N	\N	\N	\N	\N	<ts>	<ts>	\N	True	False	\N	\N	False	0	\N	False	True	False	OK	\N	\N	\N	\N	False	24	\N	\N	<last4-ok>	60	True	5	1	300	False	\N	\N	60	\N	False	\N	\N	\N	True	True
  ## table webhook_log
- <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}	queued	\N	\N	<ts>	\N	{"Host": "127.0.0.1:[..]", "Connection": "close", "Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Content-Length": "58"}	\N	\N	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
- <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"rejected_body_sha256": "cb755fc252d5f15a58e660e781a8099fa5e0f3d84fba9d0f0356f6020a2cdf99", "rejected_body_bytes": 28, "preview": "{\"heartbeat\": {\"status\": 0}}", "preview_truncated": false}	failed	Missing Bearer Token	\N	<ts>	\N	{"Host": "127.0.0.1:[..]", "Connection": "close", "Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Content-Length": "28"}	\N	0.0	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	<ts>	\N	request_rejected	\N	\N	\N	\N	\N
+ <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}	queued	\N	\N	<ts>	\N	{"Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Accept": "*/*", "Host": "127.0.0.1:38773", "Content-Length": "58"}	\N	\N	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
+ <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"rejected_body_sha256": "cb755fc252d5f15a58e660e781a8099fa5e0f3d84fba9d0f0356f6020a2cdf99", "rejected_body_bytes": 28, "preview": "{\"heartbeat\": {\"status\": 0}}", "preview_truncated": false}	failed	Missing Bearer Token	\N	<ts>	\N	{"Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Accept": "*/*", "Host": "127.0.0.1:38773", "Content-Length": "28"}	\N	0.0	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	<ts>	\N	request_rejected	\N	\N	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	req-0000	{"heartbeat": {"status": 0}, "monitor": {"name": "web-0"}, "msg": "\u00dcn\u00efc\u00f8d\u00e9 \u2713"}	processed	\N	1000	<ts>	create	{"Content-Type": "application/json"}	\N	\N	203.0.113.7	0	\N	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	req-0001	{"heartbeat": {"status": 1}, "monitor": {"name": "web-1"}, "msg": "\u00dcn\u00efc\u00f8d\u00e9 \u2713"}	failed	\N	\N	<ts>	\N	{"Content-Type": "application/json"}	\N	\N	203.0.113.7	0	\N	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	req-0002	{"heartbeat": {"status": 0}, "monitor": {"name": "web-2"}, "msg": "\u00dcn\u00efc\u00f8d\u00e9 \u2713"}	dlq	\N	\N	<ts>	\N	{"Content-Type": "application/json"}	\N	\N	203.0.113.7	0	\N	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
  ⋮
  hookwise:user-sessions:[..] set expiring ["OhC8y2r430-aMBrUptIIh8vPavtwh3oxprczk6MAsCw"]
  hookwise:user-sessions:[..] set expiring ["MWhvYLqcs91atC1oyuaEJ46XxnwGJktwiuxtdjZf5BM"]
  ## queued jobs
- {"args": ["cfg-alpha-0000000000000000000000000000000000000000000000000001", {"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}, "[..]"], "kwargs": {"headers": {"Connection": "close", "Content-Length": "58", "Content-Type": "application/json", "Host": "127.0.0.1:[..]", "User-Agent": "hookwise-harness/1"}, "log_id": "[..]", "source_ip": "127.0.0.1"}, "task": "hookwise.process_webhook"}
+ {"args": ["cfg-alpha-0000000000000000000000000000000000000000000000000001", {"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}, "[..]"], "kwargs": {"headers": {"Accept": "*/*", "Content-Length": "58", "Content-Type": "application/json", "Host": "127.0.0.1:38773", "User-Agent": "hookwise-harness/1"}, "log_id": "[..]", "source_ip": "127.0.0.1"}, "task": "hookwise.process_webhook"}
```

### 248-quick-name-long

Arguments: `POST /endpoint/quick-update/cfg-charlie-0000000000000000000000000000000000000000000000000003`

at effects, line 33, column 237, char 3141: expected "….1\",\"headers\":{\"⟨H⟩ost\":\"127.0.0.1:", got "….1\",\"headers\":{\"⟨C⟩ontent-Type\":\"ap…"

effects:

```diff
  ⋮
  <uuid>	Charlie SOC	\N	cfg-charlie-0000000000000000000000000000000000000000000000000003	ACME	fernet(https://soc.example.com/hook)	$.score	5.0	\N	\N	True	<ts>	1	\N	hookwise	\N	$.severity	high	
  ## table customer_webhook_delivery
  ## table delivery_outbox
- <uuid>	<uuid>	hookwise.process_webhook	{"config_id":"cfg-alpha-0000000000000000000000000000000000000000000000000001","data":{"heartbeat":{"status":0},"monitor":{"name":"web-1"}},"request_id":"<uuid>","source_ip":"127.0.0.1","headers":{"Host":"127.0.0.1:[..]","Connection":"close","Content-Type":"application/json","User-Agent":"hookwise-harness/1","Content-Length":"58"},"log_id":"<uuid>"}	dispatched	1	\N	<ts>	<ts>
+ <uuid>	<uuid>	hookwise.process_webhook	{"config_id":"cfg-alpha-0000000000000000000000000000000000000000000000000001","data":{"heartbeat":{"status":0},"monitor":{"name":"web-1"}},"request_id":"<uuid>","source_ip":"127.0.0.1","headers":{"Content-Type":"application/json","User-Agent":"hookwise-harness/1","Accept":"*/*","Host":"127.0.0.1:38773","Content-Length":"58"},"log_id":"<uuid>"}	dispatched	1	\N	<ts>	<ts>
  ## table endpoint_tag
  <uuid>	db	<ts>
  <uuid>	newtag	<ts>
  ⋮
  cfg-delta-000000000000000000000000000000000000000000000000000004	Delta archived	fernet(delta-bearer-token-0004)	\N	\N	\N	\N	\N	\N	\N	heartbeat.status	0	1	\N	\N	\N	\N	\N	\N	<ts>	\N	False	False	\N	\N	False	2	\N	False	True	False	OK	\N	\N	\N	\N	False	24	\N	\N	\N	60	True	5	1	300	False	<ts>	\N	60	\N	False	\N	\N	\N	True	True
  cfg-echo-0000000000000000000000000000000000000000000000000000005	Echo rotate	fernet(zYO5k4z6QX7qvig0rZZFLLSbxCsInqNJ1ogWBGUVR-k)	\N	\N	\N	\N	\N	\N	\N	heartbeat.status	0	1	\N	\N	\N	\N	\N	<ts>	<ts>	\N	True	False	\N	\N	False	0	\N	False	True	False	OK	\N	\N	\N	\N	False	24	\N	\N	<last4-ok>	60	True	5	1	300	False	\N	\N	60	\N	False	\N	\N	\N	True	True
  ## table webhook_log
- <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}	queued	\N	\N	<ts>	\N	{"Host": "127.0.0.1:[..]", "Connection": "close", "Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Content-Length": "58"}	\N	\N	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
- <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"rejected_body_sha256": "cb755fc252d5f15a58e660e781a8099fa5e0f3d84fba9d0f0356f6020a2cdf99", "rejected_body_bytes": 28, "preview": "{\"heartbeat\": {\"status\": 0}}", "preview_truncated": false}	failed	Missing Bearer Token	\N	<ts>	\N	{"Host": "127.0.0.1:[..]", "Connection": "close", "Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Content-Length": "28"}	\N	0.0	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	<ts>	\N	request_rejected	\N	\N	\N	\N	\N
+ <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}	queued	\N	\N	<ts>	\N	{"Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Accept": "*/*", "Host": "127.0.0.1:38773", "Content-Length": "58"}	\N	\N	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
+ <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"rejected_body_sha256": "cb755fc252d5f15a58e660e781a8099fa5e0f3d84fba9d0f0356f6020a2cdf99", "rejected_body_bytes": 28, "preview": "{\"heartbeat\": {\"status\": 0}}", "preview_truncated": false}	failed	Missing Bearer Token	\N	<ts>	\N	{"Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Accept": "*/*", "Host": "127.0.0.1:38773", "Content-Length": "28"}	\N	0.0	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	<ts>	\N	request_rejected	\N	\N	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	req-0000	{"heartbeat": {"status": 0}, "monitor": {"name": "web-0"}, "msg": "\u00dcn\u00efc\u00f8d\u00e9 \u2713"}	processed	\N	1000	<ts>	create	{"Content-Type": "application/json"}	\N	\N	203.0.113.7	0	\N	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	req-0001	{"heartbeat": {"status": 1}, "monitor": {"name": "web-1"}, "msg": "\u00dcn\u00efc\u00f8d\u00e9 \u2713"}	failed	\N	\N	<ts>	\N	{"Content-Type": "application/json"}	\N	\N	203.0.113.7	0	\N	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	req-0002	{"heartbeat": {"status": 0}, "monitor": {"name": "web-2"}, "msg": "\u00dcn\u00efc\u00f8d\u00e9 \u2713"}	dlq	\N	\N	<ts>	\N	{"Content-Type": "application/json"}	\N	\N	203.0.113.7	0	\N	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
  ⋮
  hookwise:user-sessions:[..] set expiring ["OhC8y2r430-aMBrUptIIh8vPavtwh3oxprczk6MAsCw"]
  hookwise:user-sessions:[..] set expiring ["MWhvYLqcs91atC1oyuaEJ46XxnwGJktwiuxtdjZf5BM"]
  ## queued jobs
- {"args": ["cfg-alpha-0000000000000000000000000000000000000000000000000001", {"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}, "[..]"], "kwargs": {"headers": {"Connection": "close", "Content-Length": "58", "Content-Type": "application/json", "Host": "127.0.0.1:[..]", "User-Agent": "hookwise-harness/1"}, "log_id": "[..]", "source_ip": "127.0.0.1"}, "task": "hookwise.process_webhook"}
+ {"args": ["cfg-alpha-0000000000000000000000000000000000000000000000000001", {"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}, "[..]"], "kwargs": {"headers": {"Accept": "*/*", "Content-Length": "58", "Content-Type": "application/json", "Host": "127.0.0.1:38773", "User-Agent": "hookwise-harness/1"}, "log_id": "[..]", "source_ip": "127.0.0.1"}, "task": "hookwise.process_webhook"}
```

### 249-quick-bad-field

Arguments: `POST /endpoint/quick-update/cfg-charlie-0000000000000000000000000000000000000000000000000003`

at effects, line 33, column 237, char 3141: expected "….1\",\"headers\":{\"⟨H⟩ost\":\"127.0.0.1:", got "….1\",\"headers\":{\"⟨C⟩ontent-Type\":\"ap…"

effects:

```diff
  ⋮
  <uuid>	Charlie SOC	\N	cfg-charlie-0000000000000000000000000000000000000000000000000003	ACME	fernet(https://soc.example.com/hook)	$.score	5.0	\N	\N	True	<ts>	1	\N	hookwise	\N	$.severity	high	
  ## table customer_webhook_delivery
  ## table delivery_outbox
- <uuid>	<uuid>	hookwise.process_webhook	{"config_id":"cfg-alpha-0000000000000000000000000000000000000000000000000001","data":{"heartbeat":{"status":0},"monitor":{"name":"web-1"}},"request_id":"<uuid>","source_ip":"127.0.0.1","headers":{"Host":"127.0.0.1:[..]","Connection":"close","Content-Type":"application/json","User-Agent":"hookwise-harness/1","Content-Length":"58"},"log_id":"<uuid>"}	dispatched	1	\N	<ts>	<ts>
+ <uuid>	<uuid>	hookwise.process_webhook	{"config_id":"cfg-alpha-0000000000000000000000000000000000000000000000000001","data":{"heartbeat":{"status":0},"monitor":{"name":"web-1"}},"request_id":"<uuid>","source_ip":"127.0.0.1","headers":{"Content-Type":"application/json","User-Agent":"hookwise-harness/1","Accept":"*/*","Host":"127.0.0.1:38773","Content-Length":"58"},"log_id":"<uuid>"}	dispatched	1	\N	<ts>	<ts>
  ## table endpoint_tag
  <uuid>	db	<ts>
  <uuid>	newtag	<ts>
  ⋮
  cfg-delta-000000000000000000000000000000000000000000000000000004	Delta archived	fernet(delta-bearer-token-0004)	\N	\N	\N	\N	\N	\N	\N	heartbeat.status	0	1	\N	\N	\N	\N	\N	\N	<ts>	\N	False	False	\N	\N	False	2	\N	False	True	False	OK	\N	\N	\N	\N	False	24	\N	\N	\N	60	True	5	1	300	False	<ts>	\N	60	\N	False	\N	\N	\N	True	True
  cfg-echo-0000000000000000000000000000000000000000000000000000005	Echo rotate	fernet(zYO5k4z6QX7qvig0rZZFLLSbxCsInqNJ1ogWBGUVR-k)	\N	\N	\N	\N	\N	\N	\N	heartbeat.status	0	1	\N	\N	\N	\N	\N	<ts>	<ts>	\N	True	False	\N	\N	False	0	\N	False	True	False	OK	\N	\N	\N	\N	False	24	\N	\N	<last4-ok>	60	True	5	1	300	False	\N	\N	60	\N	False	\N	\N	\N	True	True
  ## table webhook_log
- <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}	queued	\N	\N	<ts>	\N	{"Host": "127.0.0.1:[..]", "Connection": "close", "Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Content-Length": "58"}	\N	\N	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
- <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"rejected_body_sha256": "cb755fc252d5f15a58e660e781a8099fa5e0f3d84fba9d0f0356f6020a2cdf99", "rejected_body_bytes": 28, "preview": "{\"heartbeat\": {\"status\": 0}}", "preview_truncated": false}	failed	Missing Bearer Token	\N	<ts>	\N	{"Host": "127.0.0.1:[..]", "Connection": "close", "Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Content-Length": "28"}	\N	0.0	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	<ts>	\N	request_rejected	\N	\N	\N	\N	\N
+ <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}	queued	\N	\N	<ts>	\N	{"Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Accept": "*/*", "Host": "127.0.0.1:38773", "Content-Length": "58"}	\N	\N	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
+ <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"rejected_body_sha256": "cb755fc252d5f15a58e660e781a8099fa5e0f3d84fba9d0f0356f6020a2cdf99", "rejected_body_bytes": 28, "preview": "{\"heartbeat\": {\"status\": 0}}", "preview_truncated": false}	failed	Missing Bearer Token	\N	<ts>	\N	{"Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Accept": "*/*", "Host": "127.0.0.1:38773", "Content-Length": "28"}	\N	0.0	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	<ts>	\N	request_rejected	\N	\N	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	req-0000	{"heartbeat": {"status": 0}, "monitor": {"name": "web-0"}, "msg": "\u00dcn\u00efc\u00f8d\u00e9 \u2713"}	processed	\N	1000	<ts>	create	{"Content-Type": "application/json"}	\N	\N	203.0.113.7	0	\N	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	req-0001	{"heartbeat": {"status": 1}, "monitor": {"name": "web-1"}, "msg": "\u00dcn\u00efc\u00f8d\u00e9 \u2713"}	failed	\N	\N	<ts>	\N	{"Content-Type": "application/json"}	\N	\N	203.0.113.7	0	\N	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	req-0002	{"heartbeat": {"status": 0}, "monitor": {"name": "web-2"}, "msg": "\u00dcn\u00efc\u00f8d\u00e9 \u2713"}	dlq	\N	\N	<ts>	\N	{"Content-Type": "application/json"}	\N	\N	203.0.113.7	0	\N	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
  ⋮
  hookwise:user-sessions:[..] set expiring ["OhC8y2r430-aMBrUptIIh8vPavtwh3oxprczk6MAsCw"]
  hookwise:user-sessions:[..] set expiring ["MWhvYLqcs91atC1oyuaEJ46XxnwGJktwiuxtdjZf5BM"]
  ## queued jobs
- {"args": ["cfg-alpha-0000000000000000000000000000000000000000000000000001", {"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}, "[..]"], "kwargs": {"headers": {"Connection": "close", "Content-Length": "58", "Content-Type": "application/json", "Host": "127.0.0.1:[..]", "User-Agent": "hookwise-harness/1"}, "log_id": "[..]", "source_ip": "127.0.0.1"}, "task": "hookwise.process_webhook"}
+ {"args": ["cfg-alpha-0000000000000000000000000000000000000000000000000001", {"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}, "[..]"], "kwargs": {"headers": {"Accept": "*/*", "Content-Length": "58", "Content-Type": "application/json", "Host": "127.0.0.1:38773", "User-Agent": "hookwise-harness/1"}, "log_id": "[..]", "source_ip": "127.0.0.1"}, "task": "hookwise.process_webhook"}
```

### 250-quick-board-null

Arguments: `POST /endpoint/quick-update/cfg-charlie-0000000000000000000000000000000000000000000000000003`

at effects, line 34, column 237, char 3307: expected "….1\",\"headers\":{\"⟨H⟩ost\":\"127.0.0.1:", got "….1\",\"headers\":{\"⟨C⟩ontent-Type\":\"ap…"

effects:

```diff
  ⋮
  <uuid>	Charlie SOC	\N	cfg-charlie-0000000000000000000000000000000000000000000000000003	ACME	fernet(https://soc.example.com/hook)	$.score	5.0	\N	\N	True	<ts>	1	\N	hookwise	\N	$.severity	high	
  ## table customer_webhook_delivery
  ## table delivery_outbox
- <uuid>	<uuid>	hookwise.process_webhook	{"config_id":"cfg-alpha-0000000000000000000000000000000000000000000000000001","data":{"heartbeat":{"status":0},"monitor":{"name":"web-1"}},"request_id":"<uuid>","source_ip":"127.0.0.1","headers":{"Host":"127.0.0.1:[..]","Connection":"close","Content-Type":"application/json","User-Agent":"hookwise-harness/1","Content-Length":"58"},"log_id":"<uuid>"}	dispatched	1	\N	<ts>	<ts>
+ <uuid>	<uuid>	hookwise.process_webhook	{"config_id":"cfg-alpha-0000000000000000000000000000000000000000000000000001","data":{"heartbeat":{"status":0},"monitor":{"name":"web-1"}},"request_id":"<uuid>","source_ip":"127.0.0.1","headers":{"Content-Type":"application/json","User-Agent":"hookwise-harness/1","Accept":"*/*","Host":"127.0.0.1:38773","Content-Length":"58"},"log_id":"<uuid>"}	dispatched	1	\N	<ts>	<ts>
  ## table endpoint_tag
  <uuid>	db	<ts>
  <uuid>	newtag	<ts>
  ⋮
  cfg-delta-000000000000000000000000000000000000000000000000000004	Delta archived	fernet(delta-bearer-token-0004)	\N	\N	\N	\N	\N	\N	\N	heartbeat.status	0	1	\N	\N	\N	\N	\N	\N	<ts>	\N	False	False	\N	\N	False	2	\N	False	True	False	OK	\N	\N	\N	\N	False	24	\N	\N	\N	60	True	5	1	300	False	<ts>	\N	60	\N	False	\N	\N	\N	True	True
  cfg-echo-0000000000000000000000000000000000000000000000000000005	Echo rotate	fernet(zYO5k4z6QX7qvig0rZZFLLSbxCsInqNJ1ogWBGUVR-k)	\N	\N	\N	\N	\N	\N	\N	heartbeat.status	0	1	\N	\N	\N	\N	\N	<ts>	<ts>	\N	True	False	\N	\N	False	0	\N	False	True	False	OK	\N	\N	\N	\N	False	24	\N	\N	<last4-ok>	60	True	5	1	300	False	\N	\N	60	\N	False	\N	\N	\N	True	True
  ## table webhook_log
- <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}	queued	\N	\N	<ts>	\N	{"Host": "127.0.0.1:[..]", "Connection": "close", "Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Content-Length": "58"}	\N	\N	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
- <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"rejected_body_sha256": "cb755fc252d5f15a58e660e781a8099fa5e0f3d84fba9d0f0356f6020a2cdf99", "rejected_body_bytes": 28, "preview": "{\"heartbeat\": {\"status\": 0}}", "preview_truncated": false}	failed	Missing Bearer Token	\N	<ts>	\N	{"Host": "127.0.0.1:[..]", "Connection": "close", "Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Content-Length": "28"}	\N	0.0	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	<ts>	\N	request_rejected	\N	\N	\N	\N	\N
+ <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}	queued	\N	\N	<ts>	\N	{"Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Accept": "*/*", "Host": "127.0.0.1:38773", "Content-Length": "58"}	\N	\N	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
+ <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"rejected_body_sha256": "cb755fc252d5f15a58e660e781a8099fa5e0f3d84fba9d0f0356f6020a2cdf99", "rejected_body_bytes": 28, "preview": "{\"heartbeat\": {\"status\": 0}}", "preview_truncated": false}	failed	Missing Bearer Token	\N	<ts>	\N	{"Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Accept": "*/*", "Host": "127.0.0.1:38773", "Content-Length": "28"}	\N	0.0	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	<ts>	\N	request_rejected	\N	\N	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	req-0000	{"heartbeat": {"status": 0}, "monitor": {"name": "web-0"}, "msg": "\u00dcn\u00efc\u00f8d\u00e9 \u2713"}	processed	\N	1000	<ts>	create	{"Content-Type": "application/json"}	\N	\N	203.0.113.7	0	\N	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	req-0001	{"heartbeat": {"status": 1}, "monitor": {"name": "web-1"}, "msg": "\u00dcn\u00efc\u00f8d\u00e9 \u2713"}	failed	\N	\N	<ts>	\N	{"Content-Type": "application/json"}	\N	\N	203.0.113.7	0	\N	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	req-0002	{"heartbeat": {"status": 0}, "monitor": {"name": "web-2"}, "msg": "\u00dcn\u00efc\u00f8d\u00e9 \u2713"}	dlq	\N	\N	<ts>	\N	{"Content-Type": "application/json"}	\N	\N	203.0.113.7	0	\N	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
  ⋮
  hookwise:user-sessions:[..] set expiring ["OhC8y2r430-aMBrUptIIh8vPavtwh3oxprczk6MAsCw"]
  hookwise:user-sessions:[..] set expiring ["MWhvYLqcs91atC1oyuaEJ46XxnwGJktwiuxtdjZf5BM"]
  ## queued jobs
- {"args": ["cfg-alpha-0000000000000000000000000000000000000000000000000001", {"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}, "[..]"], "kwargs": {"headers": {"Connection": "close", "Content-Length": "58", "Content-Type": "application/json", "Host": "127.0.0.1:[..]", "User-Agent": "hookwise-harness/1"}, "log_id": "[..]", "source_ip": "127.0.0.1"}, "task": "hookwise.process_webhook"}
+ {"args": ["cfg-alpha-0000000000000000000000000000000000000000000000000001", {"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}, "[..]"], "kwargs": {"headers": {"Accept": "*/*", "Content-Length": "58", "Content-Type": "application/json", "Host": "127.0.0.1:38773", "User-Agent": "hookwise-harness/1"}, "log_id": "[..]", "source_ip": "127.0.0.1"}, "task": "hookwise.process_webhook"}
```

### 251-quick-same-value

Arguments: `POST /endpoint/quick-update/cfg-charlie-0000000000000000000000000000000000000000000000000003`

at effects, line 35, column 237, char 3478: expected "….1\",\"headers\":{\"⟨H⟩ost\":\"127.0.0.1:", got "….1\",\"headers\":{\"⟨C⟩ontent-Type\":\"ap…"

effects:

```diff
  ⋮
  <uuid>	Charlie SOC	\N	cfg-charlie-0000000000000000000000000000000000000000000000000003	ACME	fernet(https://soc.example.com/hook)	$.score	5.0	\N	\N	True	<ts>	1	\N	hookwise	\N	$.severity	high	
  ## table customer_webhook_delivery
  ## table delivery_outbox
- <uuid>	<uuid>	hookwise.process_webhook	{"config_id":"cfg-alpha-0000000000000000000000000000000000000000000000000001","data":{"heartbeat":{"status":0},"monitor":{"name":"web-1"}},"request_id":"<uuid>","source_ip":"127.0.0.1","headers":{"Host":"127.0.0.1:[..]","Connection":"close","Content-Type":"application/json","User-Agent":"hookwise-harness/1","Content-Length":"58"},"log_id":"<uuid>"}	dispatched	1	\N	<ts>	<ts>
+ <uuid>	<uuid>	hookwise.process_webhook	{"config_id":"cfg-alpha-0000000000000000000000000000000000000000000000000001","data":{"heartbeat":{"status":0},"monitor":{"name":"web-1"}},"request_id":"<uuid>","source_ip":"127.0.0.1","headers":{"Content-Type":"application/json","User-Agent":"hookwise-harness/1","Accept":"*/*","Host":"127.0.0.1:38773","Content-Length":"58"},"log_id":"<uuid>"}	dispatched	1	\N	<ts>	<ts>
  ## table endpoint_tag
  <uuid>	db	<ts>
  <uuid>	newtag	<ts>
  ⋮
  cfg-delta-000000000000000000000000000000000000000000000000000004	Delta archived	fernet(delta-bearer-token-0004)	\N	\N	\N	\N	\N	\N	\N	heartbeat.status	0	1	\N	\N	\N	\N	\N	\N	<ts>	\N	False	False	\N	\N	False	2	\N	False	True	False	OK	\N	\N	\N	\N	False	24	\N	\N	\N	60	True	5	1	300	False	<ts>	\N	60	\N	False	\N	\N	\N	True	True
  cfg-echo-0000000000000000000000000000000000000000000000000000005	Echo rotate	fernet(zYO5k4z6QX7qvig0rZZFLLSbxCsInqNJ1ogWBGUVR-k)	\N	\N	\N	\N	\N	\N	\N	heartbeat.status	0	1	\N	\N	\N	\N	\N	<ts>	<ts>	\N	True	False	\N	\N	False	0	\N	False	True	False	OK	\N	\N	\N	\N	False	24	\N	\N	<last4-ok>	60	True	5	1	300	False	\N	\N	60	\N	False	\N	\N	\N	True	True
  ## table webhook_log
- <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}	queued	\N	\N	<ts>	\N	{"Host": "127.0.0.1:[..]", "Connection": "close", "Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Content-Length": "58"}	\N	\N	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
- <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"rejected_body_sha256": "cb755fc252d5f15a58e660e781a8099fa5e0f3d84fba9d0f0356f6020a2cdf99", "rejected_body_bytes": 28, "preview": "{\"heartbeat\": {\"status\": 0}}", "preview_truncated": false}	failed	Missing Bearer Token	\N	<ts>	\N	{"Host": "127.0.0.1:[..]", "Connection": "close", "Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Content-Length": "28"}	\N	0.0	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	<ts>	\N	request_rejected	\N	\N	\N	\N	\N
+ <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}	queued	\N	\N	<ts>	\N	{"Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Accept": "*/*", "Host": "127.0.0.1:38773", "Content-Length": "58"}	\N	\N	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
+ <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"rejected_body_sha256": "cb755fc252d5f15a58e660e781a8099fa5e0f3d84fba9d0f0356f6020a2cdf99", "rejected_body_bytes": 28, "preview": "{\"heartbeat\": {\"status\": 0}}", "preview_truncated": false}	failed	Missing Bearer Token	\N	<ts>	\N	{"Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Accept": "*/*", "Host": "127.0.0.1:38773", "Content-Length": "28"}	\N	0.0	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	<ts>	\N	request_rejected	\N	\N	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	req-0000	{"heartbeat": {"status": 0}, "monitor": {"name": "web-0"}, "msg": "\u00dcn\u00efc\u00f8d\u00e9 \u2713"}	processed	\N	1000	<ts>	create	{"Content-Type": "application/json"}	\N	\N	203.0.113.7	0	\N	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	req-0001	{"heartbeat": {"status": 1}, "monitor": {"name": "web-1"}, "msg": "\u00dcn\u00efc\u00f8d\u00e9 \u2713"}	failed	\N	\N	<ts>	\N	{"Content-Type": "application/json"}	\N	\N	203.0.113.7	0	\N	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	req-0002	{"heartbeat": {"status": 0}, "monitor": {"name": "web-2"}, "msg": "\u00dcn\u00efc\u00f8d\u00e9 \u2713"}	dlq	\N	\N	<ts>	\N	{"Content-Type": "application/json"}	\N	\N	203.0.113.7	0	\N	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
  ⋮
  hookwise:user-sessions:[..] set expiring ["OhC8y2r430-aMBrUptIIh8vPavtwh3oxprczk6MAsCw"]
  hookwise:user-sessions:[..] set expiring ["MWhvYLqcs91atC1oyuaEJ46XxnwGJktwiuxtdjZf5BM"]
  ## queued jobs
- {"args": ["cfg-alpha-0000000000000000000000000000000000000000000000000001", {"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}, "[..]"], "kwargs": {"headers": {"Connection": "close", "Content-Length": "58", "Content-Type": "application/json", "Host": "127.0.0.1:[..]", "User-Agent": "hookwise-harness/1"}, "log_id": "[..]", "source_ip": "127.0.0.1"}, "task": "hookwise.process_webhook"}
+ {"args": ["cfg-alpha-0000000000000000000000000000000000000000000000000001", {"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}, "[..]"], "kwargs": {"headers": {"Accept": "*/*", "Content-Length": "58", "Content-Type": "application/json", "Host": "127.0.0.1:38773", "User-Agent": "hookwise-harness/1"}, "log_id": "[..]", "source_ip": "127.0.0.1"}, "task": "hookwise.process_webhook"}
```

### 252-quick-int-value

Arguments: `POST /endpoint/quick-update/cfg-charlie-0000000000000000000000000000000000000000000000000003`

at effects, line 36, column 237, char 3629: expected "….1\",\"headers\":{\"⟨H⟩ost\":\"127.0.0.1:", got "….1\",\"headers\":{\"⟨C⟩ontent-Type\":\"ap…"

effects:

```diff
  ⋮
  <uuid>	Charlie SOC	\N	cfg-charlie-0000000000000000000000000000000000000000000000000003	ACME	fernet(https://soc.example.com/hook)	$.score	5.0	\N	\N	True	<ts>	1	\N	hookwise	\N	$.severity	high	
  ## table customer_webhook_delivery
  ## table delivery_outbox
- <uuid>	<uuid>	hookwise.process_webhook	{"config_id":"cfg-alpha-0000000000000000000000000000000000000000000000000001","data":{"heartbeat":{"status":0},"monitor":{"name":"web-1"}},"request_id":"<uuid>","source_ip":"127.0.0.1","headers":{"Host":"127.0.0.1:[..]","Connection":"close","Content-Type":"application/json","User-Agent":"hookwise-harness/1","Content-Length":"58"},"log_id":"<uuid>"}	dispatched	1	\N	<ts>	<ts>
+ <uuid>	<uuid>	hookwise.process_webhook	{"config_id":"cfg-alpha-0000000000000000000000000000000000000000000000000001","data":{"heartbeat":{"status":0},"monitor":{"name":"web-1"}},"request_id":"<uuid>","source_ip":"127.0.0.1","headers":{"Content-Type":"application/json","User-Agent":"hookwise-harness/1","Accept":"*/*","Host":"127.0.0.1:38773","Content-Length":"58"},"log_id":"<uuid>"}	dispatched	1	\N	<ts>	<ts>
  ## table endpoint_tag
  <uuid>	db	<ts>
  <uuid>	newtag	<ts>
  ⋮
  cfg-delta-000000000000000000000000000000000000000000000000000004	Delta archived	fernet(delta-bearer-token-0004)	\N	\N	\N	\N	\N	\N	\N	heartbeat.status	0	1	\N	\N	\N	\N	\N	\N	<ts>	\N	False	False	\N	\N	False	2	\N	False	True	False	OK	\N	\N	\N	\N	False	24	\N	\N	\N	60	True	5	1	300	False	<ts>	\N	60	\N	False	\N	\N	\N	True	True
  cfg-echo-0000000000000000000000000000000000000000000000000000005	Echo rotate	fernet(zYO5k4z6QX7qvig0rZZFLLSbxCsInqNJ1ogWBGUVR-k)	\N	\N	\N	\N	\N	\N	\N	heartbeat.status	0	1	\N	\N	\N	\N	\N	<ts>	<ts>	\N	True	False	\N	\N	False	0	\N	False	True	False	OK	\N	\N	\N	\N	False	24	\N	\N	<last4-ok>	60	True	5	1	300	False	\N	\N	60	\N	False	\N	\N	\N	True	True
  ## table webhook_log
- <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}	queued	\N	\N	<ts>	\N	{"Host": "127.0.0.1:[..]", "Connection": "close", "Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Content-Length": "58"}	\N	\N	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
- <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"rejected_body_sha256": "cb755fc252d5f15a58e660e781a8099fa5e0f3d84fba9d0f0356f6020a2cdf99", "rejected_body_bytes": 28, "preview": "{\"heartbeat\": {\"status\": 0}}", "preview_truncated": false}	failed	Missing Bearer Token	\N	<ts>	\N	{"Host": "127.0.0.1:[..]", "Connection": "close", "Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Content-Length": "28"}	\N	0.0	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	<ts>	\N	request_rejected	\N	\N	\N	\N	\N
+ <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}	queued	\N	\N	<ts>	\N	{"Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Accept": "*/*", "Host": "127.0.0.1:38773", "Content-Length": "58"}	\N	\N	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
+ <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"rejected_body_sha256": "cb755fc252d5f15a58e660e781a8099fa5e0f3d84fba9d0f0356f6020a2cdf99", "rejected_body_bytes": 28, "preview": "{\"heartbeat\": {\"status\": 0}}", "preview_truncated": false}	failed	Missing Bearer Token	\N	<ts>	\N	{"Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Accept": "*/*", "Host": "127.0.0.1:38773", "Content-Length": "28"}	\N	0.0	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	<ts>	\N	request_rejected	\N	\N	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	req-0000	{"heartbeat": {"status": 0}, "monitor": {"name": "web-0"}, "msg": "\u00dcn\u00efc\u00f8d\u00e9 \u2713"}	processed	\N	1000	<ts>	create	{"Content-Type": "application/json"}	\N	\N	203.0.113.7	0	\N	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	req-0001	{"heartbeat": {"status": 1}, "monitor": {"name": "web-1"}, "msg": "\u00dcn\u00efc\u00f8d\u00e9 \u2713"}	failed	\N	\N	<ts>	\N	{"Content-Type": "application/json"}	\N	\N	203.0.113.7	0	\N	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	req-0002	{"heartbeat": {"status": 0}, "monitor": {"name": "web-2"}, "msg": "\u00dcn\u00efc\u00f8d\u00e9 \u2713"}	dlq	\N	\N	<ts>	\N	{"Content-Type": "application/json"}	\N	\N	203.0.113.7	0	\N	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
  ⋮
  hookwise:user-sessions:[..] set expiring ["OhC8y2r430-aMBrUptIIh8vPavtwh3oxprczk6MAsCw"]
  hookwise:user-sessions:[..] set expiring ["MWhvYLqcs91atC1oyuaEJ46XxnwGJktwiuxtdjZf5BM"]
  ## queued jobs
- {"args": ["cfg-alpha-0000000000000000000000000000000000000000000000000001", {"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}, "[..]"], "kwargs": {"headers": {"Connection": "close", "Content-Length": "58", "Content-Type": "application/json", "Host": "127.0.0.1:[..]", "User-Agent": "hookwise-harness/1"}, "log_id": "[..]", "source_ip": "127.0.0.1"}, "task": "hookwise.process_webhook"}
+ {"args": ["cfg-alpha-0000000000000000000000000000000000000000000000000001", {"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}, "[..]"], "kwargs": {"headers": {"Accept": "*/*", "Content-Length": "58", "Content-Type": "application/json", "Host": "127.0.0.1:38773", "User-Agent": "hookwise-harness/1"}, "log_id": "[..]", "source_ip": "127.0.0.1"}, "task": "hookwise.process_webhook"}
```

### 253-quick-form-body

Arguments: `POST /endpoint/quick-update/cfg-charlie-0000000000000000000000000000000000000000000000000003`

at effects, line 36, column 237, char 3629: expected "….1\",\"headers\":{\"⟨H⟩ost\":\"127.0.0.1:", got "….1\",\"headers\":{\"⟨C⟩ontent-Type\":\"ap…"

effects:

```diff
  ⋮
  <uuid>	Charlie SOC	\N	cfg-charlie-0000000000000000000000000000000000000000000000000003	ACME	fernet(https://soc.example.com/hook)	$.score	5.0	\N	\N	True	<ts>	1	\N	hookwise	\N	$.severity	high	
  ## table customer_webhook_delivery
  ## table delivery_outbox
- <uuid>	<uuid>	hookwise.process_webhook	{"config_id":"cfg-alpha-0000000000000000000000000000000000000000000000000001","data":{"heartbeat":{"status":0},"monitor":{"name":"web-1"}},"request_id":"<uuid>","source_ip":"127.0.0.1","headers":{"Host":"127.0.0.1:[..]","Connection":"close","Content-Type":"application/json","User-Agent":"hookwise-harness/1","Content-Length":"58"},"log_id":"<uuid>"}	dispatched	1	\N	<ts>	<ts>
+ <uuid>	<uuid>	hookwise.process_webhook	{"config_id":"cfg-alpha-0000000000000000000000000000000000000000000000000001","data":{"heartbeat":{"status":0},"monitor":{"name":"web-1"}},"request_id":"<uuid>","source_ip":"127.0.0.1","headers":{"Content-Type":"application/json","User-Agent":"hookwise-harness/1","Accept":"*/*","Host":"127.0.0.1:38773","Content-Length":"58"},"log_id":"<uuid>"}	dispatched	1	\N	<ts>	<ts>
  ## table endpoint_tag
  <uuid>	db	<ts>
  <uuid>	newtag	<ts>
  ⋮
  cfg-delta-000000000000000000000000000000000000000000000000000004	Delta archived	fernet(delta-bearer-token-0004)	\N	\N	\N	\N	\N	\N	\N	heartbeat.status	0	1	\N	\N	\N	\N	\N	\N	<ts>	\N	False	False	\N	\N	False	2	\N	False	True	False	OK	\N	\N	\N	\N	False	24	\N	\N	\N	60	True	5	1	300	False	<ts>	\N	60	\N	False	\N	\N	\N	True	True
  cfg-echo-0000000000000000000000000000000000000000000000000000005	Echo rotate	fernet(zYO5k4z6QX7qvig0rZZFLLSbxCsInqNJ1ogWBGUVR-k)	\N	\N	\N	\N	\N	\N	\N	heartbeat.status	0	1	\N	\N	\N	\N	\N	<ts>	<ts>	\N	True	False	\N	\N	False	0	\N	False	True	False	OK	\N	\N	\N	\N	False	24	\N	\N	<last4-ok>	60	True	5	1	300	False	\N	\N	60	\N	False	\N	\N	\N	True	True
  ## table webhook_log
- <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}	queued	\N	\N	<ts>	\N	{"Host": "127.0.0.1:[..]", "Connection": "close", "Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Content-Length": "58"}	\N	\N	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
- <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"rejected_body_sha256": "cb755fc252d5f15a58e660e781a8099fa5e0f3d84fba9d0f0356f6020a2cdf99", "rejected_body_bytes": 28, "preview": "{\"heartbeat\": {\"status\": 0}}", "preview_truncated": false}	failed	Missing Bearer Token	\N	<ts>	\N	{"Host": "127.0.0.1:[..]", "Connection": "close", "Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Content-Length": "28"}	\N	0.0	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	<ts>	\N	request_rejected	\N	\N	\N	\N	\N
+ <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}	queued	\N	\N	<ts>	\N	{"Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Accept": "*/*", "Host": "127.0.0.1:38773", "Content-Length": "58"}	\N	\N	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
+ <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"rejected_body_sha256": "cb755fc252d5f15a58e660e781a8099fa5e0f3d84fba9d0f0356f6020a2cdf99", "rejected_body_bytes": 28, "preview": "{\"heartbeat\": {\"status\": 0}}", "preview_truncated": false}	failed	Missing Bearer Token	\N	<ts>	\N	{"Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Accept": "*/*", "Host": "127.0.0.1:38773", "Content-Length": "28"}	\N	0.0	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	<ts>	\N	request_rejected	\N	\N	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	req-0000	{"heartbeat": {"status": 0}, "monitor": {"name": "web-0"}, "msg": "\u00dcn\u00efc\u00f8d\u00e9 \u2713"}	processed	\N	1000	<ts>	create	{"Content-Type": "application/json"}	\N	\N	203.0.113.7	0	\N	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	req-0001	{"heartbeat": {"status": 1}, "monitor": {"name": "web-1"}, "msg": "\u00dcn\u00efc\u00f8d\u00e9 \u2713"}	failed	\N	\N	<ts>	\N	{"Content-Type": "application/json"}	\N	\N	203.0.113.7	0	\N	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	req-0002	{"heartbeat": {"status": 0}, "monitor": {"name": "web-2"}, "msg": "\u00dcn\u00efc\u00f8d\u00e9 \u2713"}	dlq	\N	\N	<ts>	\N	{"Content-Type": "application/json"}	\N	\N	203.0.113.7	0	\N	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
  ⋮
  hookwise:user-sessions:[..] set expiring ["OhC8y2r430-aMBrUptIIh8vPavtwh3oxprczk6MAsCw"]
  hookwise:user-sessions:[..] set expiring ["MWhvYLqcs91atC1oyuaEJ46XxnwGJktwiuxtdjZf5BM"]
  ## queued jobs
- {"args": ["cfg-alpha-0000000000000000000000000000000000000000000000000001", {"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}, "[..]"], "kwargs": {"headers": {"Connection": "close", "Content-Length": "58", "Content-Type": "application/json", "Host": "127.0.0.1:[..]", "User-Agent": "hookwise-harness/1"}, "log_id": "[..]", "source_ip": "127.0.0.1"}, "task": "hookwise.process_webhook"}
+ {"args": ["cfg-alpha-0000000000000000000000000000000000000000000000000001", {"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}, "[..]"], "kwargs": {"headers": {"Accept": "*/*", "Content-Length": "58", "Content-Type": "application/json", "Host": "127.0.0.1:38773", "User-Agent": "hookwise-harness/1"}, "log_id": "[..]", "source_ip": "127.0.0.1"}, "task": "hookwise.process_webhook"}
```

### 254-quick-missing

Arguments: `POST /endpoint/quick-update/cfg-missing`

at effects, line 36, column 237, char 3629: expected "….1\",\"headers\":{\"⟨H⟩ost\":\"127.0.0.1:", got "….1\",\"headers\":{\"⟨C⟩ontent-Type\":\"ap…"

effects:

```diff
  ⋮
  <uuid>	Charlie SOC	\N	cfg-charlie-0000000000000000000000000000000000000000000000000003	ACME	fernet(https://soc.example.com/hook)	$.score	5.0	\N	\N	True	<ts>	1	\N	hookwise	\N	$.severity	high	
  ## table customer_webhook_delivery
  ## table delivery_outbox
- <uuid>	<uuid>	hookwise.process_webhook	{"config_id":"cfg-alpha-0000000000000000000000000000000000000000000000000001","data":{"heartbeat":{"status":0},"monitor":{"name":"web-1"}},"request_id":"<uuid>","source_ip":"127.0.0.1","headers":{"Host":"127.0.0.1:[..]","Connection":"close","Content-Type":"application/json","User-Agent":"hookwise-harness/1","Content-Length":"58"},"log_id":"<uuid>"}	dispatched	1	\N	<ts>	<ts>
+ <uuid>	<uuid>	hookwise.process_webhook	{"config_id":"cfg-alpha-0000000000000000000000000000000000000000000000000001","data":{"heartbeat":{"status":0},"monitor":{"name":"web-1"}},"request_id":"<uuid>","source_ip":"127.0.0.1","headers":{"Content-Type":"application/json","User-Agent":"hookwise-harness/1","Accept":"*/*","Host":"127.0.0.1:38773","Content-Length":"58"},"log_id":"<uuid>"}	dispatched	1	\N	<ts>	<ts>
  ## table endpoint_tag
  <uuid>	db	<ts>
  <uuid>	newtag	<ts>
  ⋮
  cfg-delta-000000000000000000000000000000000000000000000000000004	Delta archived	fernet(delta-bearer-token-0004)	\N	\N	\N	\N	\N	\N	\N	heartbeat.status	0	1	\N	\N	\N	\N	\N	\N	<ts>	\N	False	False	\N	\N	False	2	\N	False	True	False	OK	\N	\N	\N	\N	False	24	\N	\N	\N	60	True	5	1	300	False	<ts>	\N	60	\N	False	\N	\N	\N	True	True
  cfg-echo-0000000000000000000000000000000000000000000000000000005	Echo rotate	fernet(zYO5k4z6QX7qvig0rZZFLLSbxCsInqNJ1ogWBGUVR-k)	\N	\N	\N	\N	\N	\N	\N	heartbeat.status	0	1	\N	\N	\N	\N	\N	<ts>	<ts>	\N	True	False	\N	\N	False	0	\N	False	True	False	OK	\N	\N	\N	\N	False	24	\N	\N	<last4-ok>	60	True	5	1	300	False	\N	\N	60	\N	False	\N	\N	\N	True	True
  ## table webhook_log
- <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}	queued	\N	\N	<ts>	\N	{"Host": "127.0.0.1:[..]", "Connection": "close", "Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Content-Length": "58"}	\N	\N	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
- <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"rejected_body_sha256": "cb755fc252d5f15a58e660e781a8099fa5e0f3d84fba9d0f0356f6020a2cdf99", "rejected_body_bytes": 28, "preview": "{\"heartbeat\": {\"status\": 0}}", "preview_truncated": false}	failed	Missing Bearer Token	\N	<ts>	\N	{"Host": "127.0.0.1:[..]", "Connection": "close", "Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Content-Length": "28"}	\N	0.0	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	<ts>	\N	request_rejected	\N	\N	\N	\N	\N
+ <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}	queued	\N	\N	<ts>	\N	{"Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Accept": "*/*", "Host": "127.0.0.1:38773", "Content-Length": "58"}	\N	\N	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
+ <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"rejected_body_sha256": "cb755fc252d5f15a58e660e781a8099fa5e0f3d84fba9d0f0356f6020a2cdf99", "rejected_body_bytes": 28, "preview": "{\"heartbeat\": {\"status\": 0}}", "preview_truncated": false}	failed	Missing Bearer Token	\N	<ts>	\N	{"Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Accept": "*/*", "Host": "127.0.0.1:38773", "Content-Length": "28"}	\N	0.0	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	<ts>	\N	request_rejected	\N	\N	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	req-0000	{"heartbeat": {"status": 0}, "monitor": {"name": "web-0"}, "msg": "\u00dcn\u00efc\u00f8d\u00e9 \u2713"}	processed	\N	1000	<ts>	create	{"Content-Type": "application/json"}	\N	\N	203.0.113.7	0	\N	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	req-0001	{"heartbeat": {"status": 1}, "monitor": {"name": "web-1"}, "msg": "\u00dcn\u00efc\u00f8d\u00e9 \u2713"}	failed	\N	\N	<ts>	\N	{"Content-Type": "application/json"}	\N	\N	203.0.113.7	0	\N	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	req-0002	{"heartbeat": {"status": 0}, "monitor": {"name": "web-2"}, "msg": "\u00dcn\u00efc\u00f8d\u00e9 \u2713"}	dlq	\N	\N	<ts>	\N	{"Content-Type": "application/json"}	\N	\N	203.0.113.7	0	\N	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
  ⋮
  hookwise:user-sessions:[..] set expiring ["OhC8y2r430-aMBrUptIIh8vPavtwh3oxprczk6MAsCw"]
  hookwise:user-sessions:[..] set expiring ["MWhvYLqcs91atC1oyuaEJ46XxnwGJktwiuxtdjZf5BM"]
  ## queued jobs
- {"args": ["cfg-alpha-0000000000000000000000000000000000000000000000000001", {"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}, "[..]"], "kwargs": {"headers": {"Connection": "close", "Content-Length": "58", "Content-Type": "application/json", "Host": "127.0.0.1:[..]", "User-Agent": "hookwise-harness/1"}, "log_id": "[..]", "source_ip": "127.0.0.1"}, "task": "hookwise.process_webhook"}
+ {"args": ["cfg-alpha-0000000000000000000000000000000000000000000000000001", {"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}, "[..]"], "kwargs": {"headers": {"Accept": "*/*", "Content-Length": "58", "Content-Type": "application/json", "Host": "127.0.0.1:38773", "User-Agent": "hookwise-harness/1"}, "log_id": "[..]", "source_ip": "127.0.0.1"}, "task": "hookwise.process_webhook"}
```

### 255-quick-viewer

Arguments: `POST /endpoint/quick-update/cfg-charlie-0000000000000000000000000000000000000000000000000003`

at effects, line 37, column 237, char 3783: expected "….1\",\"headers\":{\"⟨H⟩ost\":\"127.0.0.1:", got "….1\",\"headers\":{\"⟨C⟩ontent-Type\":\"ap…"

effects:

```diff
  ⋮
  <uuid>	Charlie SOC	\N	cfg-charlie-0000000000000000000000000000000000000000000000000003	ACME	fernet(https://soc.example.com/hook)	$.score	5.0	\N	\N	True	<ts>	1	\N	hookwise	\N	$.severity	high	
  ## table customer_webhook_delivery
  ## table delivery_outbox
- <uuid>	<uuid>	hookwise.process_webhook	{"config_id":"cfg-alpha-0000000000000000000000000000000000000000000000000001","data":{"heartbeat":{"status":0},"monitor":{"name":"web-1"}},"request_id":"<uuid>","source_ip":"127.0.0.1","headers":{"Host":"127.0.0.1:[..]","Connection":"close","Content-Type":"application/json","User-Agent":"hookwise-harness/1","Content-Length":"58"},"log_id":"<uuid>"}	dispatched	1	\N	<ts>	<ts>
+ <uuid>	<uuid>	hookwise.process_webhook	{"config_id":"cfg-alpha-0000000000000000000000000000000000000000000000000001","data":{"heartbeat":{"status":0},"monitor":{"name":"web-1"}},"request_id":"<uuid>","source_ip":"127.0.0.1","headers":{"Content-Type":"application/json","User-Agent":"hookwise-harness/1","Accept":"*/*","Host":"127.0.0.1:38773","Content-Length":"58"},"log_id":"<uuid>"}	dispatched	1	\N	<ts>	<ts>
  ## table endpoint_tag
  <uuid>	db	<ts>
  <uuid>	newtag	<ts>
  ⋮
  cfg-delta-000000000000000000000000000000000000000000000000000004	Delta archived	fernet(delta-bearer-token-0004)	\N	\N	\N	\N	\N	\N	\N	heartbeat.status	0	1	\N	\N	\N	\N	\N	\N	<ts>	\N	False	False	\N	\N	False	2	\N	False	True	False	OK	\N	\N	\N	\N	False	24	\N	\N	\N	60	True	5	1	300	False	<ts>	\N	60	\N	False	\N	\N	\N	True	True
  cfg-echo-0000000000000000000000000000000000000000000000000000005	Echo rotate	fernet(zYO5k4z6QX7qvig0rZZFLLSbxCsInqNJ1ogWBGUVR-k)	\N	\N	\N	\N	\N	\N	\N	heartbeat.status	0	1	\N	\N	\N	\N	\N	<ts>	<ts>	\N	True	False	\N	\N	False	0	\N	False	True	False	OK	\N	\N	\N	\N	False	24	\N	\N	<last4-ok>	60	True	5	1	300	False	\N	\N	60	\N	False	\N	\N	\N	True	True
  ## table webhook_log
- <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}	queued	\N	\N	<ts>	\N	{"Host": "127.0.0.1:[..]", "Connection": "close", "Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Content-Length": "58"}	\N	\N	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
- <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"rejected_body_sha256": "cb755fc252d5f15a58e660e781a8099fa5e0f3d84fba9d0f0356f6020a2cdf99", "rejected_body_bytes": 28, "preview": "{\"heartbeat\": {\"status\": 0}}", "preview_truncated": false}	failed	Missing Bearer Token	\N	<ts>	\N	{"Host": "127.0.0.1:[..]", "Connection": "close", "Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Content-Length": "28"}	\N	0.0	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	<ts>	\N	request_rejected	\N	\N	\N	\N	\N
+ <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}	queued	\N	\N	<ts>	\N	{"Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Accept": "*/*", "Host": "127.0.0.1:38773", "Content-Length": "58"}	\N	\N	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
+ <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"rejected_body_sha256": "cb755fc252d5f15a58e660e781a8099fa5e0f3d84fba9d0f0356f6020a2cdf99", "rejected_body_bytes": 28, "preview": "{\"heartbeat\": {\"status\": 0}}", "preview_truncated": false}	failed	Missing Bearer Token	\N	<ts>	\N	{"Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Accept": "*/*", "Host": "127.0.0.1:38773", "Content-Length": "28"}	\N	0.0	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	<ts>	\N	request_rejected	\N	\N	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	req-0000	{"heartbeat": {"status": 0}, "monitor": {"name": "web-0"}, "msg": "\u00dcn\u00efc\u00f8d\u00e9 \u2713"}	processed	\N	1000	<ts>	create	{"Content-Type": "application/json"}	\N	\N	203.0.113.7	0	\N	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	req-0001	{"heartbeat": {"status": 1}, "monitor": {"name": "web-1"}, "msg": "\u00dcn\u00efc\u00f8d\u00e9 \u2713"}	failed	\N	\N	<ts>	\N	{"Content-Type": "application/json"}	\N	\N	203.0.113.7	0	\N	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	req-0002	{"heartbeat": {"status": 0}, "monitor": {"name": "web-2"}, "msg": "\u00dcn\u00efc\u00f8d\u00e9 \u2713"}	dlq	\N	\N	<ts>	\N	{"Content-Type": "application/json"}	\N	\N	203.0.113.7	0	\N	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
  ⋮
  hookwise:user-sessions:[..] set expiring ["OhC8y2r430-aMBrUptIIh8vPavtwh3oxprczk6MAsCw"]
  hookwise:user-sessions:[..] set expiring ["MWhvYLqcs91atC1oyuaEJ46XxnwGJktwiuxtdjZf5BM"]
  ## queued jobs
- {"args": ["cfg-alpha-0000000000000000000000000000000000000000000000000001", {"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}, "[..]"], "kwargs": {"headers": {"Connection": "close", "Content-Length": "58", "Content-Type": "application/json", "Host": "127.0.0.1:[..]", "User-Agent": "hookwise-harness/1"}, "log_id": "[..]", "source_ip": "127.0.0.1"}, "task": "hookwise.process_webhook"}
+ {"args": ["cfg-alpha-0000000000000000000000000000000000000000000000000001", {"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}, "[..]"], "kwargs": {"headers": {"Accept": "*/*", "Content-Length": "58", "Content-Type": "application/json", "Host": "127.0.0.1:38773", "User-Agent": "hookwise-harness/1"}, "log_id": "[..]", "source_ip": "127.0.0.1"}, "task": "hookwise.process_webhook"}
```

### 256-quick-unicode

Arguments: `POST /endpoint/quick-update/cfg-charlie-0000000000000000000000000000000000000000000000000003`

at effects, line 38, column 237, char 3956: expected "….1\",\"headers\":{\"⟨H⟩ost\":\"127.0.0.1:", got "….1\",\"headers\":{\"⟨C⟩ontent-Type\":\"ap…"

effects:

```diff
  ⋮
  <uuid>	Charlie SOC	\N	cfg-charlie-0000000000000000000000000000000000000000000000000003	ACME	fernet(https://soc.example.com/hook)	$.score	5.0	\N	\N	True	<ts>	1	\N	hookwise	\N	$.severity	high	
  ## table customer_webhook_delivery
  ## table delivery_outbox
- <uuid>	<uuid>	hookwise.process_webhook	{"config_id":"cfg-alpha-0000000000000000000000000000000000000000000000000001","data":{"heartbeat":{"status":0},"monitor":{"name":"web-1"}},"request_id":"<uuid>","source_ip":"127.0.0.1","headers":{"Host":"127.0.0.1:[..]","Connection":"close","Content-Type":"application/json","User-Agent":"hookwise-harness/1","Content-Length":"58"},"log_id":"<uuid>"}	dispatched	1	\N	<ts>	<ts>
+ <uuid>	<uuid>	hookwise.process_webhook	{"config_id":"cfg-alpha-0000000000000000000000000000000000000000000000000001","data":{"heartbeat":{"status":0},"monitor":{"name":"web-1"}},"request_id":"<uuid>","source_ip":"127.0.0.1","headers":{"Content-Type":"application/json","User-Agent":"hookwise-harness/1","Accept":"*/*","Host":"127.0.0.1:38773","Content-Length":"58"},"log_id":"<uuid>"}	dispatched	1	\N	<ts>	<ts>
  ## table endpoint_tag
  <uuid>	db	<ts>
  <uuid>	newtag	<ts>
  ⋮
  cfg-delta-000000000000000000000000000000000000000000000000000004	Delta archived	fernet(delta-bearer-token-0004)	\N	\N	\N	\N	\N	\N	\N	heartbeat.status	0	1	\N	\N	\N	\N	\N	\N	<ts>	\N	False	False	\N	\N	False	2	\N	False	True	False	OK	\N	\N	\N	\N	False	24	\N	\N	\N	60	True	5	1	300	False	<ts>	\N	60	\N	False	\N	\N	\N	True	True
  cfg-echo-0000000000000000000000000000000000000000000000000000005	Echo rotate	fernet(zYO5k4z6QX7qvig0rZZFLLSbxCsInqNJ1ogWBGUVR-k)	\N	\N	\N	\N	\N	\N	\N	heartbeat.status	0	1	\N	\N	\N	\N	\N	<ts>	<ts>	\N	True	False	\N	\N	False	0	\N	False	True	False	OK	\N	\N	\N	\N	False	24	\N	\N	<last4-ok>	60	True	5	1	300	False	\N	\N	60	\N	False	\N	\N	\N	True	True
  ## table webhook_log
- <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}	queued	\N	\N	<ts>	\N	{"Host": "127.0.0.1:[..]", "Connection": "close", "Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Content-Length": "58"}	\N	\N	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
- <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"rejected_body_sha256": "cb755fc252d5f15a58e660e781a8099fa5e0f3d84fba9d0f0356f6020a2cdf99", "rejected_body_bytes": 28, "preview": "{\"heartbeat\": {\"status\": 0}}", "preview_truncated": false}	failed	Missing Bearer Token	\N	<ts>	\N	{"Host": "127.0.0.1:[..]", "Connection": "close", "Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Content-Length": "28"}	\N	0.0	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	<ts>	\N	request_rejected	\N	\N	\N	\N	\N
+ <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}	queued	\N	\N	<ts>	\N	{"Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Accept": "*/*", "Host": "127.0.0.1:38773", "Content-Length": "58"}	\N	\N	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
+ <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"rejected_body_sha256": "cb755fc252d5f15a58e660e781a8099fa5e0f3d84fba9d0f0356f6020a2cdf99", "rejected_body_bytes": 28, "preview": "{\"heartbeat\": {\"status\": 0}}", "preview_truncated": false}	failed	Missing Bearer Token	\N	<ts>	\N	{"Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Accept": "*/*", "Host": "127.0.0.1:38773", "Content-Length": "28"}	\N	0.0	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	<ts>	\N	request_rejected	\N	\N	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	req-0000	{"heartbeat": {"status": 0}, "monitor": {"name": "web-0"}, "msg": "\u00dcn\u00efc\u00f8d\u00e9 \u2713"}	processed	\N	1000	<ts>	create	{"Content-Type": "application/json"}	\N	\N	203.0.113.7	0	\N	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	req-0001	{"heartbeat": {"status": 1}, "monitor": {"name": "web-1"}, "msg": "\u00dcn\u00efc\u00f8d\u00e9 \u2713"}	failed	\N	\N	<ts>	\N	{"Content-Type": "application/json"}	\N	\N	203.0.113.7	0	\N	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	req-0002	{"heartbeat": {"status": 0}, "monitor": {"name": "web-2"}, "msg": "\u00dcn\u00efc\u00f8d\u00e9 \u2713"}	dlq	\N	\N	<ts>	\N	{"Content-Type": "application/json"}	\N	\N	203.0.113.7	0	\N	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
  ⋮
  hookwise:user-sessions:[..] set expiring ["OhC8y2r430-aMBrUptIIh8vPavtwh3oxprczk6MAsCw"]
  hookwise:user-sessions:[..] set expiring ["MWhvYLqcs91atC1oyuaEJ46XxnwGJktwiuxtdjZf5BM"]
  ## queued jobs
- {"args": ["cfg-alpha-0000000000000000000000000000000000000000000000000001", {"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}, "[..]"], "kwargs": {"headers": {"Connection": "close", "Content-Length": "58", "Content-Type": "application/json", "Host": "127.0.0.1:[..]", "User-Agent": "hookwise-harness/1"}, "log_id": "[..]", "source_ip": "127.0.0.1"}, "task": "hookwise.process_webhook"}
+ {"args": ["cfg-alpha-0000000000000000000000000000000000000000000000000001", {"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}, "[..]"], "kwargs": {"headers": {"Accept": "*/*", "Content-Length": "58", "Content-Type": "application/json", "Host": "127.0.0.1:38773", "User-Agent": "hookwise-harness/1"}, "log_id": "[..]", "source_ip": "127.0.0.1"}, "task": "hookwise.process_webhook"}
```

### 257-export-tags

Arguments: `GET /endpoint/export/cfg-charlie-0000000000000000000000000000000000000000000000000003`

at effects, line 38, column 237, char 3956: expected "….1\",\"headers\":{\"⟨H⟩ost\":\"127.0.0.1:", got "….1\",\"headers\":{\"⟨C⟩ontent-Type\":\"ap…"

effects:

```diff
  ⋮
  <uuid>	Charlie SOC	\N	cfg-charlie-0000000000000000000000000000000000000000000000000003	ACME	fernet(https://soc.example.com/hook)	$.score	5.0	\N	\N	True	<ts>	1	\N	hookwise	\N	$.severity	high	
  ## table customer_webhook_delivery
  ## table delivery_outbox
- <uuid>	<uuid>	hookwise.process_webhook	{"config_id":"cfg-alpha-0000000000000000000000000000000000000000000000000001","data":{"heartbeat":{"status":0},"monitor":{"name":"web-1"}},"request_id":"<uuid>","source_ip":"127.0.0.1","headers":{"Host":"127.0.0.1:[..]","Connection":"close","Content-Type":"application/json","User-Agent":"hookwise-harness/1","Content-Length":"58"},"log_id":"<uuid>"}	dispatched	1	\N	<ts>	<ts>
+ <uuid>	<uuid>	hookwise.process_webhook	{"config_id":"cfg-alpha-0000000000000000000000000000000000000000000000000001","data":{"heartbeat":{"status":0},"monitor":{"name":"web-1"}},"request_id":"<uuid>","source_ip":"127.0.0.1","headers":{"Content-Type":"application/json","User-Agent":"hookwise-harness/1","Accept":"*/*","Host":"127.0.0.1:38773","Content-Length":"58"},"log_id":"<uuid>"}	dispatched	1	\N	<ts>	<ts>
  ## table endpoint_tag
  <uuid>	db	<ts>
  <uuid>	newtag	<ts>
  ⋮
  cfg-delta-000000000000000000000000000000000000000000000000000004	Delta archived	fernet(delta-bearer-token-0004)	\N	\N	\N	\N	\N	\N	\N	heartbeat.status	0	1	\N	\N	\N	\N	\N	\N	<ts>	\N	False	False	\N	\N	False	2	\N	False	True	False	OK	\N	\N	\N	\N	False	24	\N	\N	\N	60	True	5	1	300	False	<ts>	\N	60	\N	False	\N	\N	\N	True	True
  cfg-echo-0000000000000000000000000000000000000000000000000000005	Echo rotate	fernet(zYO5k4z6QX7qvig0rZZFLLSbxCsInqNJ1ogWBGUVR-k)	\N	\N	\N	\N	\N	\N	\N	heartbeat.status	0	1	\N	\N	\N	\N	\N	<ts>	<ts>	\N	True	False	\N	\N	False	0	\N	False	True	False	OK	\N	\N	\N	\N	False	24	\N	\N	<last4-ok>	60	True	5	1	300	False	\N	\N	60	\N	False	\N	\N	\N	True	True
  ## table webhook_log
- <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}	queued	\N	\N	<ts>	\N	{"Host": "127.0.0.1:[..]", "Connection": "close", "Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Content-Length": "58"}	\N	\N	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
- <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"rejected_body_sha256": "cb755fc252d5f15a58e660e781a8099fa5e0f3d84fba9d0f0356f6020a2cdf99", "rejected_body_bytes": 28, "preview": "{\"heartbeat\": {\"status\": 0}}", "preview_truncated": false}	failed	Missing Bearer Token	\N	<ts>	\N	{"Host": "127.0.0.1:[..]", "Connection": "close", "Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Content-Length": "28"}	\N	0.0	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	<ts>	\N	request_rejected	\N	\N	\N	\N	\N
+ <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}	queued	\N	\N	<ts>	\N	{"Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Accept": "*/*", "Host": "127.0.0.1:38773", "Content-Length": "58"}	\N	\N	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
+ <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"rejected_body_sha256": "cb755fc252d5f15a58e660e781a8099fa5e0f3d84fba9d0f0356f6020a2cdf99", "rejected_body_bytes": 28, "preview": "{\"heartbeat\": {\"status\": 0}}", "preview_truncated": false}	failed	Missing Bearer Token	\N	<ts>	\N	{"Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Accept": "*/*", "Host": "127.0.0.1:38773", "Content-Length": "28"}	\N	0.0	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	<ts>	\N	request_rejected	\N	\N	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	req-0000	{"heartbeat": {"status": 0}, "monitor": {"name": "web-0"}, "msg": "\u00dcn\u00efc\u00f8d\u00e9 \u2713"}	processed	\N	1000	<ts>	create	{"Content-Type": "application/json"}	\N	\N	203.0.113.7	0	\N	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	req-0001	{"heartbeat": {"status": 1}, "monitor": {"name": "web-1"}, "msg": "\u00dcn\u00efc\u00f8d\u00e9 \u2713"}	failed	\N	\N	<ts>	\N	{"Content-Type": "application/json"}	\N	\N	203.0.113.7	0	\N	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	req-0002	{"heartbeat": {"status": 0}, "monitor": {"name": "web-2"}, "msg": "\u00dcn\u00efc\u00f8d\u00e9 \u2713"}	dlq	\N	\N	<ts>	\N	{"Content-Type": "application/json"}	\N	\N	203.0.113.7	0	\N	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
  ⋮
  hookwise:user-sessions:[..] set expiring ["OhC8y2r430-aMBrUptIIh8vPavtwh3oxprczk6MAsCw"]
  hookwise:user-sessions:[..] set expiring ["MWhvYLqcs91atC1oyuaEJ46XxnwGJktwiuxtdjZf5BM"]
  ## queued jobs
- {"args": ["cfg-alpha-0000000000000000000000000000000000000000000000000001", {"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}, "[..]"], "kwargs": {"headers": {"Connection": "close", "Content-Length": "58", "Content-Type": "application/json", "Host": "127.0.0.1:[..]", "User-Agent": "hookwise-harness/1"}, "log_id": "[..]", "source_ip": "127.0.0.1"}, "task": "hookwise.process_webhook"}
+ {"args": ["cfg-alpha-0000000000000000000000000000000000000000000000000001", {"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}, "[..]"], "kwargs": {"headers": {"Accept": "*/*", "Content-Length": "58", "Content-Type": "application/json", "Host": "127.0.0.1:38773", "User-Agent": "hookwise-harness/1"}, "log_id": "[..]", "source_ip": "127.0.0.1"}, "task": "hookwise.process_webhook"}
```

### 258-export-viewer

Arguments: `GET /endpoint/export/cfg-alpha-0000000000000000000000000000000000000000000000000001`

at effects, line 38, column 237, char 3956: expected "….1\",\"headers\":{\"⟨H⟩ost\":\"127.0.0.1:", got "….1\",\"headers\":{\"⟨C⟩ontent-Type\":\"ap…"

effects:

```diff
  ⋮
  <uuid>	Charlie SOC	\N	cfg-charlie-0000000000000000000000000000000000000000000000000003	ACME	fernet(https://soc.example.com/hook)	$.score	5.0	\N	\N	True	<ts>	1	\N	hookwise	\N	$.severity	high	
  ## table customer_webhook_delivery
  ## table delivery_outbox
- <uuid>	<uuid>	hookwise.process_webhook	{"config_id":"cfg-alpha-0000000000000000000000000000000000000000000000000001","data":{"heartbeat":{"status":0},"monitor":{"name":"web-1"}},"request_id":"<uuid>","source_ip":"127.0.0.1","headers":{"Host":"127.0.0.1:[..]","Connection":"close","Content-Type":"application/json","User-Agent":"hookwise-harness/1","Content-Length":"58"},"log_id":"<uuid>"}	dispatched	1	\N	<ts>	<ts>
+ <uuid>	<uuid>	hookwise.process_webhook	{"config_id":"cfg-alpha-0000000000000000000000000000000000000000000000000001","data":{"heartbeat":{"status":0},"monitor":{"name":"web-1"}},"request_id":"<uuid>","source_ip":"127.0.0.1","headers":{"Content-Type":"application/json","User-Agent":"hookwise-harness/1","Accept":"*/*","Host":"127.0.0.1:38773","Content-Length":"58"},"log_id":"<uuid>"}	dispatched	1	\N	<ts>	<ts>
  ## table endpoint_tag
  <uuid>	db	<ts>
  <uuid>	newtag	<ts>
  ⋮
  cfg-delta-000000000000000000000000000000000000000000000000000004	Delta archived	fernet(delta-bearer-token-0004)	\N	\N	\N	\N	\N	\N	\N	heartbeat.status	0	1	\N	\N	\N	\N	\N	\N	<ts>	\N	False	False	\N	\N	False	2	\N	False	True	False	OK	\N	\N	\N	\N	False	24	\N	\N	\N	60	True	5	1	300	False	<ts>	\N	60	\N	False	\N	\N	\N	True	True
  cfg-echo-0000000000000000000000000000000000000000000000000000005	Echo rotate	fernet(zYO5k4z6QX7qvig0rZZFLLSbxCsInqNJ1ogWBGUVR-k)	\N	\N	\N	\N	\N	\N	\N	heartbeat.status	0	1	\N	\N	\N	\N	\N	<ts>	<ts>	\N	True	False	\N	\N	False	0	\N	False	True	False	OK	\N	\N	\N	\N	False	24	\N	\N	<last4-ok>	60	True	5	1	300	False	\N	\N	60	\N	False	\N	\N	\N	True	True
  ## table webhook_log
- <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}	queued	\N	\N	<ts>	\N	{"Host": "127.0.0.1:[..]", "Connection": "close", "Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Content-Length": "58"}	\N	\N	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
- <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"rejected_body_sha256": "cb755fc252d5f15a58e660e781a8099fa5e0f3d84fba9d0f0356f6020a2cdf99", "rejected_body_bytes": 28, "preview": "{\"heartbeat\": {\"status\": 0}}", "preview_truncated": false}	failed	Missing Bearer Token	\N	<ts>	\N	{"Host": "127.0.0.1:[..]", "Connection": "close", "Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Content-Length": "28"}	\N	0.0	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	<ts>	\N	request_rejected	\N	\N	\N	\N	\N
+ <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}	queued	\N	\N	<ts>	\N	{"Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Accept": "*/*", "Host": "127.0.0.1:38773", "Content-Length": "58"}	\N	\N	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
+ <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"rejected_body_sha256": "cb755fc252d5f15a58e660e781a8099fa5e0f3d84fba9d0f0356f6020a2cdf99", "rejected_body_bytes": 28, "preview": "{\"heartbeat\": {\"status\": 0}}", "preview_truncated": false}	failed	Missing Bearer Token	\N	<ts>	\N	{"Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Accept": "*/*", "Host": "127.0.0.1:38773", "Content-Length": "28"}	\N	0.0	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	<ts>	\N	request_rejected	\N	\N	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	req-0000	{"heartbeat": {"status": 0}, "monitor": {"name": "web-0"}, "msg": "\u00dcn\u00efc\u00f8d\u00e9 \u2713"}	processed	\N	1000	<ts>	create	{"Content-Type": "application/json"}	\N	\N	203.0.113.7	0	\N	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	req-0001	{"heartbeat": {"status": 1}, "monitor": {"name": "web-1"}, "msg": "\u00dcn\u00efc\u00f8d\u00e9 \u2713"}	failed	\N	\N	<ts>	\N	{"Content-Type": "application/json"}	\N	\N	203.0.113.7	0	\N	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	req-0002	{"heartbeat": {"status": 0}, "monitor": {"name": "web-2"}, "msg": "\u00dcn\u00efc\u00f8d\u00e9 \u2713"}	dlq	\N	\N	<ts>	\N	{"Content-Type": "application/json"}	\N	\N	203.0.113.7	0	\N	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
  ⋮
  hookwise:user-sessions:[..] set expiring ["OhC8y2r430-aMBrUptIIh8vPavtwh3oxprczk6MAsCw"]
  hookwise:user-sessions:[..] set expiring ["MWhvYLqcs91atC1oyuaEJ46XxnwGJktwiuxtdjZf5BM"]
  ## queued jobs
- {"args": ["cfg-alpha-0000000000000000000000000000000000000000000000000001", {"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}, "[..]"], "kwargs": {"headers": {"Connection": "close", "Content-Length": "58", "Content-Type": "application/json", "Host": "127.0.0.1:[..]", "User-Agent": "hookwise-harness/1"}, "log_id": "[..]", "source_ip": "127.0.0.1"}, "task": "hookwise.process_webhook"}
+ {"args": ["cfg-alpha-0000000000000000000000000000000000000000000000000001", {"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}, "[..]"], "kwargs": {"headers": {"Accept": "*/*", "Content-Length": "58", "Content-Type": "application/json", "Host": "127.0.0.1:38773", "User-Agent": "hookwise-harness/1"}, "log_id": "[..]", "source_ip": "127.0.0.1"}, "task": "hookwise.process_webhook"}
```

### 259-export-missing

Arguments: `GET /endpoint/export/cfg-missing`

at effects, line 38, column 237, char 3956: expected "….1\",\"headers\":{\"⟨H⟩ost\":\"127.0.0.1:", got "….1\",\"headers\":{\"⟨C⟩ontent-Type\":\"ap…"

effects:

```diff
  ⋮
  <uuid>	Charlie SOC	\N	cfg-charlie-0000000000000000000000000000000000000000000000000003	ACME	fernet(https://soc.example.com/hook)	$.score	5.0	\N	\N	True	<ts>	1	\N	hookwise	\N	$.severity	high	
  ## table customer_webhook_delivery
  ## table delivery_outbox
- <uuid>	<uuid>	hookwise.process_webhook	{"config_id":"cfg-alpha-0000000000000000000000000000000000000000000000000001","data":{"heartbeat":{"status":0},"monitor":{"name":"web-1"}},"request_id":"<uuid>","source_ip":"127.0.0.1","headers":{"Host":"127.0.0.1:[..]","Connection":"close","Content-Type":"application/json","User-Agent":"hookwise-harness/1","Content-Length":"58"},"log_id":"<uuid>"}	dispatched	1	\N	<ts>	<ts>
+ <uuid>	<uuid>	hookwise.process_webhook	{"config_id":"cfg-alpha-0000000000000000000000000000000000000000000000000001","data":{"heartbeat":{"status":0},"monitor":{"name":"web-1"}},"request_id":"<uuid>","source_ip":"127.0.0.1","headers":{"Content-Type":"application/json","User-Agent":"hookwise-harness/1","Accept":"*/*","Host":"127.0.0.1:38773","Content-Length":"58"},"log_id":"<uuid>"}	dispatched	1	\N	<ts>	<ts>
  ## table endpoint_tag
  <uuid>	db	<ts>
  <uuid>	newtag	<ts>
  ⋮
  cfg-delta-000000000000000000000000000000000000000000000000000004	Delta archived	fernet(delta-bearer-token-0004)	\N	\N	\N	\N	\N	\N	\N	heartbeat.status	0	1	\N	\N	\N	\N	\N	\N	<ts>	\N	False	False	\N	\N	False	2	\N	False	True	False	OK	\N	\N	\N	\N	False	24	\N	\N	\N	60	True	5	1	300	False	<ts>	\N	60	\N	False	\N	\N	\N	True	True
  cfg-echo-0000000000000000000000000000000000000000000000000000005	Echo rotate	fernet(zYO5k4z6QX7qvig0rZZFLLSbxCsInqNJ1ogWBGUVR-k)	\N	\N	\N	\N	\N	\N	\N	heartbeat.status	0	1	\N	\N	\N	\N	\N	<ts>	<ts>	\N	True	False	\N	\N	False	0	\N	False	True	False	OK	\N	\N	\N	\N	False	24	\N	\N	<last4-ok>	60	True	5	1	300	False	\N	\N	60	\N	False	\N	\N	\N	True	True
  ## table webhook_log
- <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}	queued	\N	\N	<ts>	\N	{"Host": "127.0.0.1:[..]", "Connection": "close", "Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Content-Length": "58"}	\N	\N	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
- <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"rejected_body_sha256": "cb755fc252d5f15a58e660e781a8099fa5e0f3d84fba9d0f0356f6020a2cdf99", "rejected_body_bytes": 28, "preview": "{\"heartbeat\": {\"status\": 0}}", "preview_truncated": false}	failed	Missing Bearer Token	\N	<ts>	\N	{"Host": "127.0.0.1:[..]", "Connection": "close", "Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Content-Length": "28"}	\N	0.0	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	<ts>	\N	request_rejected	\N	\N	\N	\N	\N
+ <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}	queued	\N	\N	<ts>	\N	{"Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Accept": "*/*", "Host": "127.0.0.1:38773", "Content-Length": "58"}	\N	\N	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
+ <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"rejected_body_sha256": "cb755fc252d5f15a58e660e781a8099fa5e0f3d84fba9d0f0356f6020a2cdf99", "rejected_body_bytes": 28, "preview": "{\"heartbeat\": {\"status\": 0}}", "preview_truncated": false}	failed	Missing Bearer Token	\N	<ts>	\N	{"Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Accept": "*/*", "Host": "127.0.0.1:38773", "Content-Length": "28"}	\N	0.0	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	<ts>	\N	request_rejected	\N	\N	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	req-0000	{"heartbeat": {"status": 0}, "monitor": {"name": "web-0"}, "msg": "\u00dcn\u00efc\u00f8d\u00e9 \u2713"}	processed	\N	1000	<ts>	create	{"Content-Type": "application/json"}	\N	\N	203.0.113.7	0	\N	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	req-0001	{"heartbeat": {"status": 1}, "monitor": {"name": "web-1"}, "msg": "\u00dcn\u00efc\u00f8d\u00e9 \u2713"}	failed	\N	\N	<ts>	\N	{"Content-Type": "application/json"}	\N	\N	203.0.113.7	0	\N	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	req-0002	{"heartbeat": {"status": 0}, "monitor": {"name": "web-2"}, "msg": "\u00dcn\u00efc\u00f8d\u00e9 \u2713"}	dlq	\N	\N	<ts>	\N	{"Content-Type": "application/json"}	\N	\N	203.0.113.7	0	\N	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
  ⋮
  hookwise:user-sessions:[..] set expiring ["OhC8y2r430-aMBrUptIIh8vPavtwh3oxprczk6MAsCw"]
  hookwise:user-sessions:[..] set expiring ["MWhvYLqcs91atC1oyuaEJ46XxnwGJktwiuxtdjZf5BM"]
  ## queued jobs
- {"args": ["cfg-alpha-0000000000000000000000000000000000000000000000000001", {"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}, "[..]"], "kwargs": {"headers": {"Connection": "close", "Content-Length": "58", "Content-Type": "application/json", "Host": "127.0.0.1:[..]", "User-Agent": "hookwise-harness/1"}, "log_id": "[..]", "source_ip": "127.0.0.1"}, "task": "hookwise.process_webhook"}
+ {"args": ["cfg-alpha-0000000000000000000000000000000000000000000000000001", {"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}, "[..]"], "kwargs": {"headers": {"Accept": "*/*", "Content-Length": "58", "Content-Type": "application/json", "Host": "127.0.0.1:38773", "User-Agent": "hookwise-harness/1"}, "log_id": "[..]", "source_ip": "127.0.0.1"}, "task": "hookwise.process_webhook"}
```

### 260-import-not-a-file

Arguments: `POST /endpoint/import`

at effects, line 38, column 237, char 3956: expected "….1\",\"headers\":{\"⟨H⟩ost\":\"127.0.0.1:", got "….1\",\"headers\":{\"⟨C⟩ontent-Type\":\"ap…"

effects:

```diff
  ⋮
  <uuid>	Charlie SOC	\N	cfg-charlie-0000000000000000000000000000000000000000000000000003	ACME	fernet(https://soc.example.com/hook)	$.score	5.0	\N	\N	True	<ts>	1	\N	hookwise	\N	$.severity	high	
  ## table customer_webhook_delivery
  ## table delivery_outbox
- <uuid>	<uuid>	hookwise.process_webhook	{"config_id":"cfg-alpha-0000000000000000000000000000000000000000000000000001","data":{"heartbeat":{"status":0},"monitor":{"name":"web-1"}},"request_id":"<uuid>","source_ip":"127.0.0.1","headers":{"Host":"127.0.0.1:[..]","Connection":"close","Content-Type":"application/json","User-Agent":"hookwise-harness/1","Content-Length":"58"},"log_id":"<uuid>"}	dispatched	1	\N	<ts>	<ts>
+ <uuid>	<uuid>	hookwise.process_webhook	{"config_id":"cfg-alpha-0000000000000000000000000000000000000000000000000001","data":{"heartbeat":{"status":0},"monitor":{"name":"web-1"}},"request_id":"<uuid>","source_ip":"127.0.0.1","headers":{"Content-Type":"application/json","User-Agent":"hookwise-harness/1","Accept":"*/*","Host":"127.0.0.1:38773","Content-Length":"58"},"log_id":"<uuid>"}	dispatched	1	\N	<ts>	<ts>
  ## table endpoint_tag
  <uuid>	db	<ts>
  <uuid>	newtag	<ts>
  ⋮
  cfg-delta-000000000000000000000000000000000000000000000000000004	Delta archived	fernet(delta-bearer-token-0004)	\N	\N	\N	\N	\N	\N	\N	heartbeat.status	0	1	\N	\N	\N	\N	\N	\N	<ts>	\N	False	False	\N	\N	False	2	\N	False	True	False	OK	\N	\N	\N	\N	False	24	\N	\N	\N	60	True	5	1	300	False	<ts>	\N	60	\N	False	\N	\N	\N	True	True
  cfg-echo-0000000000000000000000000000000000000000000000000000005	Echo rotate	fernet(zYO5k4z6QX7qvig0rZZFLLSbxCsInqNJ1ogWBGUVR-k)	\N	\N	\N	\N	\N	\N	\N	heartbeat.status	0	1	\N	\N	\N	\N	\N	<ts>	<ts>	\N	True	False	\N	\N	False	0	\N	False	True	False	OK	\N	\N	\N	\N	False	24	\N	\N	<last4-ok>	60	True	5	1	300	False	\N	\N	60	\N	False	\N	\N	\N	True	True
  ## table webhook_log
- <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}	queued	\N	\N	<ts>	\N	{"Host": "127.0.0.1:[..]", "Connection": "close", "Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Content-Length": "58"}	\N	\N	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
- <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"rejected_body_sha256": "cb755fc252d5f15a58e660e781a8099fa5e0f3d84fba9d0f0356f6020a2cdf99", "rejected_body_bytes": 28, "preview": "{\"heartbeat\": {\"status\": 0}}", "preview_truncated": false}	failed	Missing Bearer Token	\N	<ts>	\N	{"Host": "127.0.0.1:[..]", "Connection": "close", "Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Content-Length": "28"}	\N	0.0	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	<ts>	\N	request_rejected	\N	\N	\N	\N	\N
+ <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}	queued	\N	\N	<ts>	\N	{"Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Accept": "*/*", "Host": "127.0.0.1:38773", "Content-Length": "58"}	\N	\N	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
+ <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"rejected_body_sha256": "cb755fc252d5f15a58e660e781a8099fa5e0f3d84fba9d0f0356f6020a2cdf99", "rejected_body_bytes": 28, "preview": "{\"heartbeat\": {\"status\": 0}}", "preview_truncated": false}	failed	Missing Bearer Token	\N	<ts>	\N	{"Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Accept": "*/*", "Host": "127.0.0.1:38773", "Content-Length": "28"}	\N	0.0	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	<ts>	\N	request_rejected	\N	\N	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	req-0000	{"heartbeat": {"status": 0}, "monitor": {"name": "web-0"}, "msg": "\u00dcn\u00efc\u00f8d\u00e9 \u2713"}	processed	\N	1000	<ts>	create	{"Content-Type": "application/json"}	\N	\N	203.0.113.7	0	\N	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	req-0001	{"heartbeat": {"status": 1}, "monitor": {"name": "web-1"}, "msg": "\u00dcn\u00efc\u00f8d\u00e9 \u2713"}	failed	\N	\N	<ts>	\N	{"Content-Type": "application/json"}	\N	\N	203.0.113.7	0	\N	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	req-0002	{"heartbeat": {"status": 0}, "monitor": {"name": "web-2"}, "msg": "\u00dcn\u00efc\u00f8d\u00e9 \u2713"}	dlq	\N	\N	<ts>	\N	{"Content-Type": "application/json"}	\N	\N	203.0.113.7	0	\N	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
  ⋮
  hookwise:user-sessions:[..] set expiring ["OhC8y2r430-aMBrUptIIh8vPavtwh3oxprczk6MAsCw"]
  hookwise:user-sessions:[..] set expiring ["MWhvYLqcs91atC1oyuaEJ46XxnwGJktwiuxtdjZf5BM"]
  ## queued jobs
- {"args": ["cfg-alpha-0000000000000000000000000000000000000000000000000001", {"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}, "[..]"], "kwargs": {"headers": {"Connection": "close", "Content-Length": "58", "Content-Type": "application/json", "Host": "127.0.0.1:[..]", "User-Agent": "hookwise-harness/1"}, "log_id": "[..]", "source_ip": "127.0.0.1"}, "task": "hookwise.process_webhook"}
+ {"args": ["cfg-alpha-0000000000000000000000000000000000000000000000000001", {"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}, "[..]"], "kwargs": {"headers": {"Accept": "*/*", "Content-Length": "58", "Content-Type": "application/json", "Host": "127.0.0.1:38773", "User-Agent": "hookwise-harness/1"}, "log_id": "[..]", "source_ip": "127.0.0.1"}, "task": "hookwise.process_webhook"}
```

### 261-import-endpoint-not-dict

Arguments: `POST /endpoint/import`

at effects, line 38, column 237, char 3956: expected "….1\",\"headers\":{\"⟨H⟩ost\":\"127.0.0.1:", got "….1\",\"headers\":{\"⟨C⟩ontent-Type\":\"ap…"

effects:

```diff
  ⋮
  <uuid>	Charlie SOC	\N	cfg-charlie-0000000000000000000000000000000000000000000000000003	ACME	fernet(https://soc.example.com/hook)	$.score	5.0	\N	\N	True	<ts>	1	\N	hookwise	\N	$.severity	high	
  ## table customer_webhook_delivery
  ## table delivery_outbox
- <uuid>	<uuid>	hookwise.process_webhook	{"config_id":"cfg-alpha-0000000000000000000000000000000000000000000000000001","data":{"heartbeat":{"status":0},"monitor":{"name":"web-1"}},"request_id":"<uuid>","source_ip":"127.0.0.1","headers":{"Host":"127.0.0.1:[..]","Connection":"close","Content-Type":"application/json","User-Agent":"hookwise-harness/1","Content-Length":"58"},"log_id":"<uuid>"}	dispatched	1	\N	<ts>	<ts>
+ <uuid>	<uuid>	hookwise.process_webhook	{"config_id":"cfg-alpha-0000000000000000000000000000000000000000000000000001","data":{"heartbeat":{"status":0},"monitor":{"name":"web-1"}},"request_id":"<uuid>","source_ip":"127.0.0.1","headers":{"Content-Type":"application/json","User-Agent":"hookwise-harness/1","Accept":"*/*","Host":"127.0.0.1:38773","Content-Length":"58"},"log_id":"<uuid>"}	dispatched	1	\N	<ts>	<ts>
  ## table endpoint_tag
  <uuid>	db	<ts>
  <uuid>	newtag	<ts>
  ⋮
  cfg-delta-000000000000000000000000000000000000000000000000000004	Delta archived	fernet(delta-bearer-token-0004)	\N	\N	\N	\N	\N	\N	\N	heartbeat.status	0	1	\N	\N	\N	\N	\N	\N	<ts>	\N	False	False	\N	\N	False	2	\N	False	True	False	OK	\N	\N	\N	\N	False	24	\N	\N	\N	60	True	5	1	300	False	<ts>	\N	60	\N	False	\N	\N	\N	True	True
  cfg-echo-0000000000000000000000000000000000000000000000000000005	Echo rotate	fernet(zYO5k4z6QX7qvig0rZZFLLSbxCsInqNJ1ogWBGUVR-k)	\N	\N	\N	\N	\N	\N	\N	heartbeat.status	0	1	\N	\N	\N	\N	\N	<ts>	<ts>	\N	True	False	\N	\N	False	0	\N	False	True	False	OK	\N	\N	\N	\N	False	24	\N	\N	<last4-ok>	60	True	5	1	300	False	\N	\N	60	\N	False	\N	\N	\N	True	True
  ## table webhook_log
- <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}	queued	\N	\N	<ts>	\N	{"Host": "127.0.0.1:[..]", "Connection": "close", "Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Content-Length": "58"}	\N	\N	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
- <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"rejected_body_sha256": "cb755fc252d5f15a58e660e781a8099fa5e0f3d84fba9d0f0356f6020a2cdf99", "rejected_body_bytes": 28, "preview": "{\"heartbeat\": {\"status\": 0}}", "preview_truncated": false}	failed	Missing Bearer Token	\N	<ts>	\N	{"Host": "127.0.0.1:[..]", "Connection": "close", "Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Content-Length": "28"}	\N	0.0	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	<ts>	\N	request_rejected	\N	\N	\N	\N	\N
+ <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}	queued	\N	\N	<ts>	\N	{"Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Accept": "*/*", "Host": "127.0.0.1:38773", "Content-Length": "58"}	\N	\N	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
+ <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"rejected_body_sha256": "cb755fc252d5f15a58e660e781a8099fa5e0f3d84fba9d0f0356f6020a2cdf99", "rejected_body_bytes": 28, "preview": "{\"heartbeat\": {\"status\": 0}}", "preview_truncated": false}	failed	Missing Bearer Token	\N	<ts>	\N	{"Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Accept": "*/*", "Host": "127.0.0.1:38773", "Content-Length": "28"}	\N	0.0	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	<ts>	\N	request_rejected	\N	\N	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	req-0000	{"heartbeat": {"status": 0}, "monitor": {"name": "web-0"}, "msg": "\u00dcn\u00efc\u00f8d\u00e9 \u2713"}	processed	\N	1000	<ts>	create	{"Content-Type": "application/json"}	\N	\N	203.0.113.7	0	\N	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	req-0001	{"heartbeat": {"status": 1}, "monitor": {"name": "web-1"}, "msg": "\u00dcn\u00efc\u00f8d\u00e9 \u2713"}	failed	\N	\N	<ts>	\N	{"Content-Type": "application/json"}	\N	\N	203.0.113.7	0	\N	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	req-0002	{"heartbeat": {"status": 0}, "monitor": {"name": "web-2"}, "msg": "\u00dcn\u00efc\u00f8d\u00e9 \u2713"}	dlq	\N	\N	<ts>	\N	{"Content-Type": "application/json"}	\N	\N	203.0.113.7	0	\N	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
  ⋮
  hookwise:user-sessions:[..] set expiring ["OhC8y2r430-aMBrUptIIh8vPavtwh3oxprczk6MAsCw"]
  hookwise:user-sessions:[..] set expiring ["MWhvYLqcs91atC1oyuaEJ46XxnwGJktwiuxtdjZf5BM"]
  ## queued jobs
- {"args": ["cfg-alpha-0000000000000000000000000000000000000000000000000001", {"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}, "[..]"], "kwargs": {"headers": {"Connection": "close", "Content-Length": "58", "Content-Type": "application/json", "Host": "127.0.0.1:[..]", "User-Agent": "hookwise-harness/1"}, "log_id": "[..]", "source_ip": "127.0.0.1"}, "task": "hookwise.process_webhook"}
+ {"args": ["cfg-alpha-0000000000000000000000000000000000000000000000000001", {"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}, "[..]"], "kwargs": {"headers": {"Accept": "*/*", "Content-Length": "58", "Content-Type": "application/json", "Host": "127.0.0.1:38773", "User-Agent": "hookwise-harness/1"}, "log_id": "[..]", "source_ip": "127.0.0.1"}, "task": "hookwise.process_webhook"}
```

### 262-import-bad-name

Arguments: `POST /endpoint/import`

at effects, line 38, column 237, char 3956: expected "….1\",\"headers\":{\"⟨H⟩ost\":\"127.0.0.1:", got "….1\",\"headers\":{\"⟨C⟩ontent-Type\":\"ap…"

effects:

```diff
  ⋮
  <uuid>	Charlie SOC	\N	cfg-charlie-0000000000000000000000000000000000000000000000000003	ACME	fernet(https://soc.example.com/hook)	$.score	5.0	\N	\N	True	<ts>	1	\N	hookwise	\N	$.severity	high	
  ## table customer_webhook_delivery
  ## table delivery_outbox
- <uuid>	<uuid>	hookwise.process_webhook	{"config_id":"cfg-alpha-0000000000000000000000000000000000000000000000000001","data":{"heartbeat":{"status":0},"monitor":{"name":"web-1"}},"request_id":"<uuid>","source_ip":"127.0.0.1","headers":{"Host":"127.0.0.1:[..]","Connection":"close","Content-Type":"application/json","User-Agent":"hookwise-harness/1","Content-Length":"58"},"log_id":"<uuid>"}	dispatched	1	\N	<ts>	<ts>
+ <uuid>	<uuid>	hookwise.process_webhook	{"config_id":"cfg-alpha-0000000000000000000000000000000000000000000000000001","data":{"heartbeat":{"status":0},"monitor":{"name":"web-1"}},"request_id":"<uuid>","source_ip":"127.0.0.1","headers":{"Content-Type":"application/json","User-Agent":"hookwise-harness/1","Accept":"*/*","Host":"127.0.0.1:38773","Content-Length":"58"},"log_id":"<uuid>"}	dispatched	1	\N	<ts>	<ts>
  ## table endpoint_tag
  <uuid>	db	<ts>
  <uuid>	newtag	<ts>
  ⋮
  cfg-delta-000000000000000000000000000000000000000000000000000004	Delta archived	fernet(delta-bearer-token-0004)	\N	\N	\N	\N	\N	\N	\N	heartbeat.status	0	1	\N	\N	\N	\N	\N	\N	<ts>	\N	False	False	\N	\N	False	2	\N	False	True	False	OK	\N	\N	\N	\N	False	24	\N	\N	\N	60	True	5	1	300	False	<ts>	\N	60	\N	False	\N	\N	\N	True	True
  cfg-echo-0000000000000000000000000000000000000000000000000000005	Echo rotate	fernet(zYO5k4z6QX7qvig0rZZFLLSbxCsInqNJ1ogWBGUVR-k)	\N	\N	\N	\N	\N	\N	\N	heartbeat.status	0	1	\N	\N	\N	\N	\N	<ts>	<ts>	\N	True	False	\N	\N	False	0	\N	False	True	False	OK	\N	\N	\N	\N	False	24	\N	\N	<last4-ok>	60	True	5	1	300	False	\N	\N	60	\N	False	\N	\N	\N	True	True
  ## table webhook_log
- <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}	queued	\N	\N	<ts>	\N	{"Host": "127.0.0.1:[..]", "Connection": "close", "Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Content-Length": "58"}	\N	\N	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
- <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"rejected_body_sha256": "cb755fc252d5f15a58e660e781a8099fa5e0f3d84fba9d0f0356f6020a2cdf99", "rejected_body_bytes": 28, "preview": "{\"heartbeat\": {\"status\": 0}}", "preview_truncated": false}	failed	Missing Bearer Token	\N	<ts>	\N	{"Host": "127.0.0.1:[..]", "Connection": "close", "Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Content-Length": "28"}	\N	0.0	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	<ts>	\N	request_rejected	\N	\N	\N	\N	\N
+ <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}	queued	\N	\N	<ts>	\N	{"Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Accept": "*/*", "Host": "127.0.0.1:38773", "Content-Length": "58"}	\N	\N	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
+ <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"rejected_body_sha256": "cb755fc252d5f15a58e660e781a8099fa5e0f3d84fba9d0f0356f6020a2cdf99", "rejected_body_bytes": 28, "preview": "{\"heartbeat\": {\"status\": 0}}", "preview_truncated": false}	failed	Missing Bearer Token	\N	<ts>	\N	{"Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Accept": "*/*", "Host": "127.0.0.1:38773", "Content-Length": "28"}	\N	0.0	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	<ts>	\N	request_rejected	\N	\N	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	req-0000	{"heartbeat": {"status": 0}, "monitor": {"name": "web-0"}, "msg": "\u00dcn\u00efc\u00f8d\u00e9 \u2713"}	processed	\N	1000	<ts>	create	{"Content-Type": "application/json"}	\N	\N	203.0.113.7	0	\N	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	req-0001	{"heartbeat": {"status": 1}, "monitor": {"name": "web-1"}, "msg": "\u00dcn\u00efc\u00f8d\u00e9 \u2713"}	failed	\N	\N	<ts>	\N	{"Content-Type": "application/json"}	\N	\N	203.0.113.7	0	\N	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	req-0002	{"heartbeat": {"status": 0}, "monitor": {"name": "web-2"}, "msg": "\u00dcn\u00efc\u00f8d\u00e9 \u2713"}	dlq	\N	\N	<ts>	\N	{"Content-Type": "application/json"}	\N	\N	203.0.113.7	0	\N	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
  ⋮
  hookwise:user-sessions:[..] set expiring ["OhC8y2r430-aMBrUptIIh8vPavtwh3oxprczk6MAsCw"]
  hookwise:user-sessions:[..] set expiring ["MWhvYLqcs91atC1oyuaEJ46XxnwGJktwiuxtdjZf5BM"]
  ## queued jobs
- {"args": ["cfg-alpha-0000000000000000000000000000000000000000000000000001", {"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}, "[..]"], "kwargs": {"headers": {"Connection": "close", "Content-Length": "58", "Content-Type": "application/json", "Host": "127.0.0.1:[..]", "User-Agent": "hookwise-harness/1"}, "log_id": "[..]", "source_ip": "127.0.0.1"}, "task": "hookwise.process_webhook"}
+ {"args": ["cfg-alpha-0000000000000000000000000000000000000000000000000001", {"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}, "[..]"], "kwargs": {"headers": {"Accept": "*/*", "Content-Length": "58", "Content-Type": "application/json", "Host": "127.0.0.1:38773", "User-Agent": "hookwise-harness/1"}, "log_id": "[..]", "source_ip": "127.0.0.1"}, "task": "hookwise.process_webhook"}
```

### 263-import-bad-bool

Arguments: `POST /endpoint/import`

at effects, line 38, column 237, char 3956: expected "….1\",\"headers\":{\"⟨H⟩ost\":\"127.0.0.1:", got "….1\",\"headers\":{\"⟨C⟩ontent-Type\":\"ap…"

effects:

```diff
  ⋮
  <uuid>	Charlie SOC	\N	cfg-charlie-0000000000000000000000000000000000000000000000000003	ACME	fernet(https://soc.example.com/hook)	$.score	5.0	\N	\N	True	<ts>	1	\N	hookwise	\N	$.severity	high	
  ## table customer_webhook_delivery
  ## table delivery_outbox
- <uuid>	<uuid>	hookwise.process_webhook	{"config_id":"cfg-alpha-0000000000000000000000000000000000000000000000000001","data":{"heartbeat":{"status":0},"monitor":{"name":"web-1"}},"request_id":"<uuid>","source_ip":"127.0.0.1","headers":{"Host":"127.0.0.1:[..]","Connection":"close","Content-Type":"application/json","User-Agent":"hookwise-harness/1","Content-Length":"58"},"log_id":"<uuid>"}	dispatched	1	\N	<ts>	<ts>
+ <uuid>	<uuid>	hookwise.process_webhook	{"config_id":"cfg-alpha-0000000000000000000000000000000000000000000000000001","data":{"heartbeat":{"status":0},"monitor":{"name":"web-1"}},"request_id":"<uuid>","source_ip":"127.0.0.1","headers":{"Content-Type":"application/json","User-Agent":"hookwise-harness/1","Accept":"*/*","Host":"127.0.0.1:38773","Content-Length":"58"},"log_id":"<uuid>"}	dispatched	1	\N	<ts>	<ts>
  ## table endpoint_tag
  <uuid>	db	<ts>
  <uuid>	newtag	<ts>
  ⋮
  cfg-delta-000000000000000000000000000000000000000000000000000004	Delta archived	fernet(delta-bearer-token-0004)	\N	\N	\N	\N	\N	\N	\N	heartbeat.status	0	1	\N	\N	\N	\N	\N	\N	<ts>	\N	False	False	\N	\N	False	2	\N	False	True	False	OK	\N	\N	\N	\N	False	24	\N	\N	\N	60	True	5	1	300	False	<ts>	\N	60	\N	False	\N	\N	\N	True	True
  cfg-echo-0000000000000000000000000000000000000000000000000000005	Echo rotate	fernet(zYO5k4z6QX7qvig0rZZFLLSbxCsInqNJ1ogWBGUVR-k)	\N	\N	\N	\N	\N	\N	\N	heartbeat.status	0	1	\N	\N	\N	\N	\N	<ts>	<ts>	\N	True	False	\N	\N	False	0	\N	False	True	False	OK	\N	\N	\N	\N	False	24	\N	\N	<last4-ok>	60	True	5	1	300	False	\N	\N	60	\N	False	\N	\N	\N	True	True
  ## table webhook_log
- <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}	queued	\N	\N	<ts>	\N	{"Host": "127.0.0.1:[..]", "Connection": "close", "Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Content-Length": "58"}	\N	\N	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
- <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"rejected_body_sha256": "cb755fc252d5f15a58e660e781a8099fa5e0f3d84fba9d0f0356f6020a2cdf99", "rejected_body_bytes": 28, "preview": "{\"heartbeat\": {\"status\": 0}}", "preview_truncated": false}	failed	Missing Bearer Token	\N	<ts>	\N	{"Host": "127.0.0.1:[..]", "Connection": "close", "Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Content-Length": "28"}	\N	0.0	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	<ts>	\N	request_rejected	\N	\N	\N	\N	\N
+ <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}	queued	\N	\N	<ts>	\N	{"Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Accept": "*/*", "Host": "127.0.0.1:38773", "Content-Length": "58"}	\N	\N	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
+ <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"rejected_body_sha256": "cb755fc252d5f15a58e660e781a8099fa5e0f3d84fba9d0f0356f6020a2cdf99", "rejected_body_bytes": 28, "preview": "{\"heartbeat\": {\"status\": 0}}", "preview_truncated": false}	failed	Missing Bearer Token	\N	<ts>	\N	{"Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Accept": "*/*", "Host": "127.0.0.1:38773", "Content-Length": "28"}	\N	0.0	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	<ts>	\N	request_rejected	\N	\N	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	req-0000	{"heartbeat": {"status": 0}, "monitor": {"name": "web-0"}, "msg": "\u00dcn\u00efc\u00f8d\u00e9 \u2713"}	processed	\N	1000	<ts>	create	{"Content-Type": "application/json"}	\N	\N	203.0.113.7	0	\N	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	req-0001	{"heartbeat": {"status": 1}, "monitor": {"name": "web-1"}, "msg": "\u00dcn\u00efc\u00f8d\u00e9 \u2713"}	failed	\N	\N	<ts>	\N	{"Content-Type": "application/json"}	\N	\N	203.0.113.7	0	\N	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	req-0002	{"heartbeat": {"status": 0}, "monitor": {"name": "web-2"}, "msg": "\u00dcn\u00efc\u00f8d\u00e9 \u2713"}	dlq	\N	\N	<ts>	\N	{"Content-Type": "application/json"}	\N	\N	203.0.113.7	0	\N	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
  ⋮
  hookwise:user-sessions:[..] set expiring ["OhC8y2r430-aMBrUptIIh8vPavtwh3oxprczk6MAsCw"]
  hookwise:user-sessions:[..] set expiring ["MWhvYLqcs91atC1oyuaEJ46XxnwGJktwiuxtdjZf5BM"]
  ## queued jobs
- {"args": ["cfg-alpha-0000000000000000000000000000000000000000000000000001", {"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}, "[..]"], "kwargs": {"headers": {"Connection": "close", "Content-Length": "58", "Content-Type": "application/json", "Host": "127.0.0.1:[..]", "User-Agent": "hookwise-harness/1"}, "log_id": "[..]", "source_ip": "127.0.0.1"}, "task": "hookwise.process_webhook"}
+ {"args": ["cfg-alpha-0000000000000000000000000000000000000000000000000001", {"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}, "[..]"], "kwargs": {"headers": {"Accept": "*/*", "Content-Length": "58", "Content-Type": "application/json", "Host": "127.0.0.1:38773", "User-Agent": "hookwise-harness/1"}, "log_id": "[..]", "source_ip": "127.0.0.1"}, "task": "hookwise.process_webhook"}
```

### 264-import-bad-int

Arguments: `POST /endpoint/import`

at effects, line 38, column 237, char 3956: expected "….1\",\"headers\":{\"⟨H⟩ost\":\"127.0.0.1:", got "….1\",\"headers\":{\"⟨C⟩ontent-Type\":\"ap…"

effects:

```diff
  ⋮
  <uuid>	Charlie SOC	\N	cfg-charlie-0000000000000000000000000000000000000000000000000003	ACME	fernet(https://soc.example.com/hook)	$.score	5.0	\N	\N	True	<ts>	1	\N	hookwise	\N	$.severity	high	
  ## table customer_webhook_delivery
  ## table delivery_outbox
- <uuid>	<uuid>	hookwise.process_webhook	{"config_id":"cfg-alpha-0000000000000000000000000000000000000000000000000001","data":{"heartbeat":{"status":0},"monitor":{"name":"web-1"}},"request_id":"<uuid>","source_ip":"127.0.0.1","headers":{"Host":"127.0.0.1:[..]","Connection":"close","Content-Type":"application/json","User-Agent":"hookwise-harness/1","Content-Length":"58"},"log_id":"<uuid>"}	dispatched	1	\N	<ts>	<ts>
+ <uuid>	<uuid>	hookwise.process_webhook	{"config_id":"cfg-alpha-0000000000000000000000000000000000000000000000000001","data":{"heartbeat":{"status":0},"monitor":{"name":"web-1"}},"request_id":"<uuid>","source_ip":"127.0.0.1","headers":{"Content-Type":"application/json","User-Agent":"hookwise-harness/1","Accept":"*/*","Host":"127.0.0.1:38773","Content-Length":"58"},"log_id":"<uuid>"}	dispatched	1	\N	<ts>	<ts>
  ## table endpoint_tag
  <uuid>	db	<ts>
  <uuid>	newtag	<ts>
  ⋮
  cfg-delta-000000000000000000000000000000000000000000000000000004	Delta archived	fernet(delta-bearer-token-0004)	\N	\N	\N	\N	\N	\N	\N	heartbeat.status	0	1	\N	\N	\N	\N	\N	\N	<ts>	\N	False	False	\N	\N	False	2	\N	False	True	False	OK	\N	\N	\N	\N	False	24	\N	\N	\N	60	True	5	1	300	False	<ts>	\N	60	\N	False	\N	\N	\N	True	True
  cfg-echo-0000000000000000000000000000000000000000000000000000005	Echo rotate	fernet(zYO5k4z6QX7qvig0rZZFLLSbxCsInqNJ1ogWBGUVR-k)	\N	\N	\N	\N	\N	\N	\N	heartbeat.status	0	1	\N	\N	\N	\N	\N	<ts>	<ts>	\N	True	False	\N	\N	False	0	\N	False	True	False	OK	\N	\N	\N	\N	False	24	\N	\N	<last4-ok>	60	True	5	1	300	False	\N	\N	60	\N	False	\N	\N	\N	True	True
  ## table webhook_log
- <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}	queued	\N	\N	<ts>	\N	{"Host": "127.0.0.1:[..]", "Connection": "close", "Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Content-Length": "58"}	\N	\N	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
- <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"rejected_body_sha256": "cb755fc252d5f15a58e660e781a8099fa5e0f3d84fba9d0f0356f6020a2cdf99", "rejected_body_bytes": 28, "preview": "{\"heartbeat\": {\"status\": 0}}", "preview_truncated": false}	failed	Missing Bearer Token	\N	<ts>	\N	{"Host": "127.0.0.1:[..]", "Connection": "close", "Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Content-Length": "28"}	\N	0.0	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	<ts>	\N	request_rejected	\N	\N	\N	\N	\N
+ <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}	queued	\N	\N	<ts>	\N	{"Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Accept": "*/*", "Host": "127.0.0.1:38773", "Content-Length": "58"}	\N	\N	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
+ <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"rejected_body_sha256": "cb755fc252d5f15a58e660e781a8099fa5e0f3d84fba9d0f0356f6020a2cdf99", "rejected_body_bytes": 28, "preview": "{\"heartbeat\": {\"status\": 0}}", "preview_truncated": false}	failed	Missing Bearer Token	\N	<ts>	\N	{"Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Accept": "*/*", "Host": "127.0.0.1:38773", "Content-Length": "28"}	\N	0.0	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	<ts>	\N	request_rejected	\N	\N	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	req-0000	{"heartbeat": {"status": 0}, "monitor": {"name": "web-0"}, "msg": "\u00dcn\u00efc\u00f8d\u00e9 \u2713"}	processed	\N	1000	<ts>	create	{"Content-Type": "application/json"}	\N	\N	203.0.113.7	0	\N	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	req-0001	{"heartbeat": {"status": 1}, "monitor": {"name": "web-1"}, "msg": "\u00dcn\u00efc\u00f8d\u00e9 \u2713"}	failed	\N	\N	<ts>	\N	{"Content-Type": "application/json"}	\N	\N	203.0.113.7	0	\N	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	req-0002	{"heartbeat": {"status": 0}, "monitor": {"name": "web-2"}, "msg": "\u00dcn\u00efc\u00f8d\u00e9 \u2713"}	dlq	\N	\N	<ts>	\N	{"Content-Type": "application/json"}	\N	\N	203.0.113.7	0	\N	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
  ⋮
  hookwise:user-sessions:[..] set expiring ["OhC8y2r430-aMBrUptIIh8vPavtwh3oxprczk6MAsCw"]
  hookwise:user-sessions:[..] set expiring ["MWhvYLqcs91atC1oyuaEJ46XxnwGJktwiuxtdjZf5BM"]
  ## queued jobs
- {"args": ["cfg-alpha-0000000000000000000000000000000000000000000000000001", {"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}, "[..]"], "kwargs": {"headers": {"Connection": "close", "Content-Length": "58", "Content-Type": "application/json", "Host": "127.0.0.1:[..]", "User-Agent": "hookwise-harness/1"}, "log_id": "[..]", "source_ip": "127.0.0.1"}, "task": "hookwise.process_webhook"}
+ {"args": ["cfg-alpha-0000000000000000000000000000000000000000000000000001", {"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}, "[..]"], "kwargs": {"headers": {"Accept": "*/*", "Content-Length": "58", "Content-Type": "application/json", "Host": "127.0.0.1:38773", "User-Agent": "hookwise-harness/1"}, "log_id": "[..]", "source_ip": "127.0.0.1"}, "task": "hookwise.process_webhook"}
```

### 265-import-bool-as-int

Arguments: `POST /endpoint/import`

at effects, line 38, column 237, char 3956: expected "….1\",\"headers\":{\"⟨H⟩ost\":\"127.0.0.1:", got "….1\",\"headers\":{\"⟨C⟩ontent-Type\":\"ap…"

effects:

```diff
  ⋮
  <uuid>	Charlie SOC	\N	cfg-charlie-0000000000000000000000000000000000000000000000000003	ACME	fernet(https://soc.example.com/hook)	$.score	5.0	\N	\N	True	<ts>	1	\N	hookwise	\N	$.severity	high	
  ## table customer_webhook_delivery
  ## table delivery_outbox
- <uuid>	<uuid>	hookwise.process_webhook	{"config_id":"cfg-alpha-0000000000000000000000000000000000000000000000000001","data":{"heartbeat":{"status":0},"monitor":{"name":"web-1"}},"request_id":"<uuid>","source_ip":"127.0.0.1","headers":{"Host":"127.0.0.1:[..]","Connection":"close","Content-Type":"application/json","User-Agent":"hookwise-harness/1","Content-Length":"58"},"log_id":"<uuid>"}	dispatched	1	\N	<ts>	<ts>
+ <uuid>	<uuid>	hookwise.process_webhook	{"config_id":"cfg-alpha-0000000000000000000000000000000000000000000000000001","data":{"heartbeat":{"status":0},"monitor":{"name":"web-1"}},"request_id":"<uuid>","source_ip":"127.0.0.1","headers":{"Content-Type":"application/json","User-Agent":"hookwise-harness/1","Accept":"*/*","Host":"127.0.0.1:38773","Content-Length":"58"},"log_id":"<uuid>"}	dispatched	1	\N	<ts>	<ts>
  ## table endpoint_tag
  <uuid>	db	<ts>
  <uuid>	newtag	<ts>
  ⋮
  cfg-delta-000000000000000000000000000000000000000000000000000004	Delta archived	fernet(delta-bearer-token-0004)	\N	\N	\N	\N	\N	\N	\N	heartbeat.status	0	1	\N	\N	\N	\N	\N	\N	<ts>	\N	False	False	\N	\N	False	2	\N	False	True	False	OK	\N	\N	\N	\N	False	24	\N	\N	\N	60	True	5	1	300	False	<ts>	\N	60	\N	False	\N	\N	\N	True	True
  cfg-echo-0000000000000000000000000000000000000000000000000000005	Echo rotate	fernet(zYO5k4z6QX7qvig0rZZFLLSbxCsInqNJ1ogWBGUVR-k)	\N	\N	\N	\N	\N	\N	\N	heartbeat.status	0	1	\N	\N	\N	\N	\N	<ts>	<ts>	\N	True	False	\N	\N	False	0	\N	False	True	False	OK	\N	\N	\N	\N	False	24	\N	\N	<last4-ok>	60	True	5	1	300	False	\N	\N	60	\N	False	\N	\N	\N	True	True
  ## table webhook_log
- <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}	queued	\N	\N	<ts>	\N	{"Host": "127.0.0.1:[..]", "Connection": "close", "Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Content-Length": "58"}	\N	\N	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
- <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"rejected_body_sha256": "cb755fc252d5f15a58e660e781a8099fa5e0f3d84fba9d0f0356f6020a2cdf99", "rejected_body_bytes": 28, "preview": "{\"heartbeat\": {\"status\": 0}}", "preview_truncated": false}	failed	Missing Bearer Token	\N	<ts>	\N	{"Host": "127.0.0.1:[..]", "Connection": "close", "Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Content-Length": "28"}	\N	0.0	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	<ts>	\N	request_rejected	\N	\N	\N	\N	\N
+ <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}	queued	\N	\N	<ts>	\N	{"Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Accept": "*/*", "Host": "127.0.0.1:38773", "Content-Length": "58"}	\N	\N	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
+ <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"rejected_body_sha256": "cb755fc252d5f15a58e660e781a8099fa5e0f3d84fba9d0f0356f6020a2cdf99", "rejected_body_bytes": 28, "preview": "{\"heartbeat\": {\"status\": 0}}", "preview_truncated": false}	failed	Missing Bearer Token	\N	<ts>	\N	{"Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Accept": "*/*", "Host": "127.0.0.1:38773", "Content-Length": "28"}	\N	0.0	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	<ts>	\N	request_rejected	\N	\N	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	req-0000	{"heartbeat": {"status": 0}, "monitor": {"name": "web-0"}, "msg": "\u00dcn\u00efc\u00f8d\u00e9 \u2713"}	processed	\N	1000	<ts>	create	{"Content-Type": "application/json"}	\N	\N	203.0.113.7	0	\N	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	req-0001	{"heartbeat": {"status": 1}, "monitor": {"name": "web-1"}, "msg": "\u00dcn\u00efc\u00f8d\u00e9 \u2713"}	failed	\N	\N	<ts>	\N	{"Content-Type": "application/json"}	\N	\N	203.0.113.7	0	\N	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	req-0002	{"heartbeat": {"status": 0}, "monitor": {"name": "web-2"}, "msg": "\u00dcn\u00efc\u00f8d\u00e9 \u2713"}	dlq	\N	\N	<ts>	\N	{"Content-Type": "application/json"}	\N	\N	203.0.113.7	0	\N	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
  ⋮
  hookwise:user-sessions:[..] set expiring ["OhC8y2r430-aMBrUptIIh8vPavtwh3oxprczk6MAsCw"]
  hookwise:user-sessions:[..] set expiring ["MWhvYLqcs91atC1oyuaEJ46XxnwGJktwiuxtdjZf5BM"]
  ## queued jobs
- {"args": ["cfg-alpha-0000000000000000000000000000000000000000000000000001", {"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}, "[..]"], "kwargs": {"headers": {"Connection": "close", "Content-Length": "58", "Content-Type": "application/json", "Host": "127.0.0.1:[..]", "User-Agent": "hookwise-harness/1"}, "log_id": "[..]", "source_ip": "127.0.0.1"}, "task": "hookwise.process_webhook"}
+ {"args": ["cfg-alpha-0000000000000000000000000000000000000000000000000001", {"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}, "[..]"], "kwargs": {"headers": {"Accept": "*/*", "Content-Length": "58", "Content-Type": "application/json", "Host": "127.0.0.1:38773", "User-Agent": "hookwise-harness/1"}, "log_id": "[..]", "source_ip": "127.0.0.1"}, "task": "hookwise.process_webhook"}
```

### 266-import-too-long

Arguments: `POST /endpoint/import`

at effects, line 38, column 237, char 3956: expected "….1\",\"headers\":{\"⟨H⟩ost\":\"127.0.0.1:", got "….1\",\"headers\":{\"⟨C⟩ontent-Type\":\"ap…"

effects:

```diff
  ⋮
  <uuid>	Charlie SOC	\N	cfg-charlie-0000000000000000000000000000000000000000000000000003	ACME	fernet(https://soc.example.com/hook)	$.score	5.0	\N	\N	True	<ts>	1	\N	hookwise	\N	$.severity	high	
  ## table customer_webhook_delivery
  ## table delivery_outbox
- <uuid>	<uuid>	hookwise.process_webhook	{"config_id":"cfg-alpha-0000000000000000000000000000000000000000000000000001","data":{"heartbeat":{"status":0},"monitor":{"name":"web-1"}},"request_id":"<uuid>","source_ip":"127.0.0.1","headers":{"Host":"127.0.0.1:[..]","Connection":"close","Content-Type":"application/json","User-Agent":"hookwise-harness/1","Content-Length":"58"},"log_id":"<uuid>"}	dispatched	1	\N	<ts>	<ts>
+ <uuid>	<uuid>	hookwise.process_webhook	{"config_id":"cfg-alpha-0000000000000000000000000000000000000000000000000001","data":{"heartbeat":{"status":0},"monitor":{"name":"web-1"}},"request_id":"<uuid>","source_ip":"127.0.0.1","headers":{"Content-Type":"application/json","User-Agent":"hookwise-harness/1","Accept":"*/*","Host":"127.0.0.1:38773","Content-Length":"58"},"log_id":"<uuid>"}	dispatched	1	\N	<ts>	<ts>
  ## table endpoint_tag
  <uuid>	db	<ts>
  <uuid>	newtag	<ts>
  ⋮
  cfg-delta-000000000000000000000000000000000000000000000000000004	Delta archived	fernet(delta-bearer-token-0004)	\N	\N	\N	\N	\N	\N	\N	heartbeat.status	0	1	\N	\N	\N	\N	\N	\N	<ts>	\N	False	False	\N	\N	False	2	\N	False	True	False	OK	\N	\N	\N	\N	False	24	\N	\N	\N	60	True	5	1	300	False	<ts>	\N	60	\N	False	\N	\N	\N	True	True
  cfg-echo-0000000000000000000000000000000000000000000000000000005	Echo rotate	fernet(zYO5k4z6QX7qvig0rZZFLLSbxCsInqNJ1ogWBGUVR-k)	\N	\N	\N	\N	\N	\N	\N	heartbeat.status	0	1	\N	\N	\N	\N	\N	<ts>	<ts>	\N	True	False	\N	\N	False	0	\N	False	True	False	OK	\N	\N	\N	\N	False	24	\N	\N	<last4-ok>	60	True	5	1	300	False	\N	\N	60	\N	False	\N	\N	\N	True	True
  ## table webhook_log
- <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}	queued	\N	\N	<ts>	\N	{"Host": "127.0.0.1:[..]", "Connection": "close", "Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Content-Length": "58"}	\N	\N	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
- <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"rejected_body_sha256": "cb755fc252d5f15a58e660e781a8099fa5e0f3d84fba9d0f0356f6020a2cdf99", "rejected_body_bytes": 28, "preview": "{\"heartbeat\": {\"status\": 0}}", "preview_truncated": false}	failed	Missing Bearer Token	\N	<ts>	\N	{"Host": "127.0.0.1:[..]", "Connection": "close", "Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Content-Length": "28"}	\N	0.0	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	<ts>	\N	request_rejected	\N	\N	\N	\N	\N
+ <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}	queued	\N	\N	<ts>	\N	{"Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Accept": "*/*", "Host": "127.0.0.1:38773", "Content-Length": "58"}	\N	\N	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
+ <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"rejected_body_sha256": "cb755fc252d5f15a58e660e781a8099fa5e0f3d84fba9d0f0356f6020a2cdf99", "rejected_body_bytes": 28, "preview": "{\"heartbeat\": {\"status\": 0}}", "preview_truncated": false}	failed	Missing Bearer Token	\N	<ts>	\N	{"Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Accept": "*/*", "Host": "127.0.0.1:38773", "Content-Length": "28"}	\N	0.0	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	<ts>	\N	request_rejected	\N	\N	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	req-0000	{"heartbeat": {"status": 0}, "monitor": {"name": "web-0"}, "msg": "\u00dcn\u00efc\u00f8d\u00e9 \u2713"}	processed	\N	1000	<ts>	create	{"Content-Type": "application/json"}	\N	\N	203.0.113.7	0	\N	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	req-0001	{"heartbeat": {"status": 1}, "monitor": {"name": "web-1"}, "msg": "\u00dcn\u00efc\u00f8d\u00e9 \u2713"}	failed	\N	\N	<ts>	\N	{"Content-Type": "application/json"}	\N	\N	203.0.113.7	0	\N	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	req-0002	{"heartbeat": {"status": 0}, "monitor": {"name": "web-2"}, "msg": "\u00dcn\u00efc\u00f8d\u00e9 \u2713"}	dlq	\N	\N	<ts>	\N	{"Content-Type": "application/json"}	\N	\N	203.0.113.7	0	\N	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
  ⋮
  hookwise:user-sessions:[..] set expiring ["OhC8y2r430-aMBrUptIIh8vPavtwh3oxprczk6MAsCw"]
  hookwise:user-sessions:[..] set expiring ["MWhvYLqcs91atC1oyuaEJ46XxnwGJktwiuxtdjZf5BM"]
  ## queued jobs
- {"args": ["cfg-alpha-0000000000000000000000000000000000000000000000000001", {"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}, "[..]"], "kwargs": {"headers": {"Connection": "close", "Content-Length": "58", "Content-Type": "application/json", "Host": "127.0.0.1:[..]", "User-Agent": "hookwise-harness/1"}, "log_id": "[..]", "source_ip": "127.0.0.1"}, "task": "hookwise.process_webhook"}
+ {"args": ["cfg-alpha-0000000000000000000000000000000000000000000000000001", {"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}, "[..]"], "kwargs": {"headers": {"Accept": "*/*", "Content-Length": "58", "Content-Type": "application/json", "Host": "127.0.0.1:38773", "User-Agent": "hookwise-harness/1"}, "log_id": "[..]", "source_ip": "127.0.0.1"}, "task": "hookwise.process_webhook"}
```

### 267-import-bad-str

Arguments: `POST /endpoint/import`

at effects, line 38, column 237, char 3956: expected "….1\",\"headers\":{\"⟨H⟩ost\":\"127.0.0.1:", got "….1\",\"headers\":{\"⟨C⟩ontent-Type\":\"ap…"

effects:

```diff
  ⋮
  <uuid>	Charlie SOC	\N	cfg-charlie-0000000000000000000000000000000000000000000000000003	ACME	fernet(https://soc.example.com/hook)	$.score	5.0	\N	\N	True	<ts>	1	\N	hookwise	\N	$.severity	high	
  ## table customer_webhook_delivery
  ## table delivery_outbox
- <uuid>	<uuid>	hookwise.process_webhook	{"config_id":"cfg-alpha-0000000000000000000000000000000000000000000000000001","data":{"heartbeat":{"status":0},"monitor":{"name":"web-1"}},"request_id":"<uuid>","source_ip":"127.0.0.1","headers":{"Host":"127.0.0.1:[..]","Connection":"close","Content-Type":"application/json","User-Agent":"hookwise-harness/1","Content-Length":"58"},"log_id":"<uuid>"}	dispatched	1	\N	<ts>	<ts>
+ <uuid>	<uuid>	hookwise.process_webhook	{"config_id":"cfg-alpha-0000000000000000000000000000000000000000000000000001","data":{"heartbeat":{"status":0},"monitor":{"name":"web-1"}},"request_id":"<uuid>","source_ip":"127.0.0.1","headers":{"Content-Type":"application/json","User-Agent":"hookwise-harness/1","Accept":"*/*","Host":"127.0.0.1:38773","Content-Length":"58"},"log_id":"<uuid>"}	dispatched	1	\N	<ts>	<ts>
  ## table endpoint_tag
  <uuid>	db	<ts>
  <uuid>	newtag	<ts>
  ⋮
  cfg-delta-000000000000000000000000000000000000000000000000000004	Delta archived	fernet(delta-bearer-token-0004)	\N	\N	\N	\N	\N	\N	\N	heartbeat.status	0	1	\N	\N	\N	\N	\N	\N	<ts>	\N	False	False	\N	\N	False	2	\N	False	True	False	OK	\N	\N	\N	\N	False	24	\N	\N	\N	60	True	5	1	300	False	<ts>	\N	60	\N	False	\N	\N	\N	True	True
  cfg-echo-0000000000000000000000000000000000000000000000000000005	Echo rotate	fernet(zYO5k4z6QX7qvig0rZZFLLSbxCsInqNJ1ogWBGUVR-k)	\N	\N	\N	\N	\N	\N	\N	heartbeat.status	0	1	\N	\N	\N	\N	\N	<ts>	<ts>	\N	True	False	\N	\N	False	0	\N	False	True	False	OK	\N	\N	\N	\N	False	24	\N	\N	<last4-ok>	60	True	5	1	300	False	\N	\N	60	\N	False	\N	\N	\N	True	True
  ## table webhook_log
- <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}	queued	\N	\N	<ts>	\N	{"Host": "127.0.0.1:[..]", "Connection": "close", "Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Content-Length": "58"}	\N	\N	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
- <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"rejected_body_sha256": "cb755fc252d5f15a58e660e781a8099fa5e0f3d84fba9d0f0356f6020a2cdf99", "rejected_body_bytes": 28, "preview": "{\"heartbeat\": {\"status\": 0}}", "preview_truncated": false}	failed	Missing Bearer Token	\N	<ts>	\N	{"Host": "127.0.0.1:[..]", "Connection": "close", "Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Content-Length": "28"}	\N	0.0	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	<ts>	\N	request_rejected	\N	\N	\N	\N	\N
+ <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}	queued	\N	\N	<ts>	\N	{"Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Accept": "*/*", "Host": "127.0.0.1:38773", "Content-Length": "58"}	\N	\N	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
+ <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"rejected_body_sha256": "cb755fc252d5f15a58e660e781a8099fa5e0f3d84fba9d0f0356f6020a2cdf99", "rejected_body_bytes": 28, "preview": "{\"heartbeat\": {\"status\": 0}}", "preview_truncated": false}	failed	Missing Bearer Token	\N	<ts>	\N	{"Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Accept": "*/*", "Host": "127.0.0.1:38773", "Content-Length": "28"}	\N	0.0	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	<ts>	\N	request_rejected	\N	\N	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	req-0000	{"heartbeat": {"status": 0}, "monitor": {"name": "web-0"}, "msg": "\u00dcn\u00efc\u00f8d\u00e9 \u2713"}	processed	\N	1000	<ts>	create	{"Content-Type": "application/json"}	\N	\N	203.0.113.7	0	\N	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	req-0001	{"heartbeat": {"status": 1}, "monitor": {"name": "web-1"}, "msg": "\u00dcn\u00efc\u00f8d\u00e9 \u2713"}	failed	\N	\N	<ts>	\N	{"Content-Type": "application/json"}	\N	\N	203.0.113.7	0	\N	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	req-0002	{"heartbeat": {"status": 0}, "monitor": {"name": "web-2"}, "msg": "\u00dcn\u00efc\u00f8d\u00e9 \u2713"}	dlq	\N	\N	<ts>	\N	{"Content-Type": "application/json"}	\N	\N	203.0.113.7	0	\N	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
  ⋮
  hookwise:user-sessions:[..] set expiring ["OhC8y2r430-aMBrUptIIh8vPavtwh3oxprczk6MAsCw"]
  hookwise:user-sessions:[..] set expiring ["MWhvYLqcs91atC1oyuaEJ46XxnwGJktwiuxtdjZf5BM"]
  ## queued jobs
- {"args": ["cfg-alpha-0000000000000000000000000000000000000000000000000001", {"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}, "[..]"], "kwargs": {"headers": {"Connection": "close", "Content-Length": "58", "Content-Type": "application/json", "Host": "127.0.0.1:[..]", "User-Agent": "hookwise-harness/1"}, "log_id": "[..]", "source_ip": "127.0.0.1"}, "task": "hookwise.process_webhook"}
+ {"args": ["cfg-alpha-0000000000000000000000000000000000000000000000000001", {"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}, "[..]"], "kwargs": {"headers": {"Accept": "*/*", "Content-Length": "58", "Content-Type": "application/json", "Host": "127.0.0.1:38773", "User-Agent": "hookwise-harness/1"}, "log_id": "[..]", "source_ip": "127.0.0.1"}, "task": "hookwise.process_webhook"}
```

### 268-import-happy

Arguments: `POST /endpoint/import`

at effects, line 39, column 237, char 4041: expected "….1\",\"headers\":{\"⟨H⟩ost\":\"127.0.0.1:", got "….1\",\"headers\":{\"⟨C⟩ontent-Type\":\"ap…"

effects:

```diff
  ⋮
  <uuid>	Charlie SOC	\N	cfg-charlie-0000000000000000000000000000000000000000000000000003	ACME	fernet(https://soc.example.com/hook)	$.score	5.0	\N	\N	True	<ts>	1	\N	hookwise	\N	$.severity	high	
  ## table customer_webhook_delivery
  ## table delivery_outbox
- <uuid>	<uuid>	hookwise.process_webhook	{"config_id":"cfg-alpha-0000000000000000000000000000000000000000000000000001","data":{"heartbeat":{"status":0},"monitor":{"name":"web-1"}},"request_id":"<uuid>","source_ip":"127.0.0.1","headers":{"Host":"127.0.0.1:[..]","Connection":"close","Content-Type":"application/json","User-Agent":"hookwise-harness/1","Content-Length":"58"},"log_id":"<uuid>"}	dispatched	1	\N	<ts>	<ts>
+ <uuid>	<uuid>	hookwise.process_webhook	{"config_id":"cfg-alpha-0000000000000000000000000000000000000000000000000001","data":{"heartbeat":{"status":0},"monitor":{"name":"web-1"}},"request_id":"<uuid>","source_ip":"127.0.0.1","headers":{"Content-Type":"application/json","User-Agent":"hookwise-harness/1","Accept":"*/*","Host":"127.0.0.1:38773","Content-Length":"58"},"log_id":"<uuid>"}	dispatched	1	\N	<ts>	<ts>
  ## table endpoint_tag
  <uuid>	db	<ts>
  <uuid>	newtag	<ts>
  ⋮
  cfg-delta-000000000000000000000000000000000000000000000000000004	Delta archived	fernet(delta-bearer-token-0004)	\N	\N	\N	\N	\N	\N	\N	heartbeat.status	0	1	\N	\N	\N	\N	\N	\N	<ts>	\N	False	False	\N	\N	False	2	\N	False	True	False	OK	\N	\N	\N	\N	False	24	\N	\N	\N	60	True	5	1	300	False	<ts>	\N	60	\N	False	\N	\N	\N	True	True
  cfg-echo-0000000000000000000000000000000000000000000000000000005	Echo rotate	fernet(zYO5k4z6QX7qvig0rZZFLLSbxCsInqNJ1ogWBGUVR-k)	\N	\N	\N	\N	\N	\N	\N	heartbeat.status	0	1	\N	\N	\N	\N	\N	<ts>	<ts>	\N	True	False	\N	\N	False	0	\N	False	True	False	OK	\N	\N	\N	\N	False	24	\N	\N	<last4-ok>	60	True	5	1	300	False	\N	\N	60	\N	False	\N	\N	\N	True	True
  ## table webhook_log
- <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}	queued	\N	\N	<ts>	\N	{"Host": "127.0.0.1:[..]", "Connection": "close", "Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Content-Length": "58"}	\N	\N	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
- <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"rejected_body_sha256": "cb755fc252d5f15a58e660e781a8099fa5e0f3d84fba9d0f0356f6020a2cdf99", "rejected_body_bytes": 28, "preview": "{\"heartbeat\": {\"status\": 0}}", "preview_truncated": false}	failed	Missing Bearer Token	\N	<ts>	\N	{"Host": "127.0.0.1:[..]", "Connection": "close", "Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Content-Length": "28"}	\N	0.0	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	<ts>	\N	request_rejected	\N	\N	\N	\N	\N
+ <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}	queued	\N	\N	<ts>	\N	{"Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Accept": "*/*", "Host": "127.0.0.1:38773", "Content-Length": "58"}	\N	\N	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
+ <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"rejected_body_sha256": "cb755fc252d5f15a58e660e781a8099fa5e0f3d84fba9d0f0356f6020a2cdf99", "rejected_body_bytes": 28, "preview": "{\"heartbeat\": {\"status\": 0}}", "preview_truncated": false}	failed	Missing Bearer Token	\N	<ts>	\N	{"Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Accept": "*/*", "Host": "127.0.0.1:38773", "Content-Length": "28"}	\N	0.0	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	<ts>	\N	request_rejected	\N	\N	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	req-0000	{"heartbeat": {"status": 0}, "monitor": {"name": "web-0"}, "msg": "\u00dcn\u00efc\u00f8d\u00e9 \u2713"}	processed	\N	1000	<ts>	create	{"Content-Type": "application/json"}	\N	\N	203.0.113.7	0	\N	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	req-0001	{"heartbeat": {"status": 1}, "monitor": {"name": "web-1"}, "msg": "\u00dcn\u00efc\u00f8d\u00e9 \u2713"}	failed	\N	\N	<ts>	\N	{"Content-Type": "application/json"}	\N	\N	203.0.113.7	0	\N	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	req-0002	{"heartbeat": {"status": 0}, "monitor": {"name": "web-2"}, "msg": "\u00dcn\u00efc\u00f8d\u00e9 \u2713"}	dlq	\N	\N	<ts>	\N	{"Content-Type": "application/json"}	\N	\N	203.0.113.7	0	\N	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
  ⋮
  hookwise:user-sessions:[..] set expiring ["OhC8y2r430-aMBrUptIIh8vPavtwh3oxprczk6MAsCw"]
  hookwise:user-sessions:[..] set expiring ["MWhvYLqcs91atC1oyuaEJ46XxnwGJktwiuxtdjZf5BM"]
  ## queued jobs
- {"args": ["cfg-alpha-0000000000000000000000000000000000000000000000000001", {"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}, "[..]"], "kwargs": {"headers": {"Connection": "close", "Content-Length": "58", "Content-Type": "application/json", "Host": "127.0.0.1:[..]", "User-Agent": "hookwise-harness/1"}, "log_id": "[..]", "source_ip": "127.0.0.1"}, "task": "hookwise.process_webhook"}
+ {"args": ["cfg-alpha-0000000000000000000000000000000000000000000000000001", {"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}, "[..]"], "kwargs": {"headers": {"Accept": "*/*", "Content-Length": "58", "Content-Type": "application/json", "Host": "127.0.0.1:38773", "User-Agent": "hookwise-harness/1"}, "log_id": "[..]", "source_ip": "127.0.0.1"}, "task": "hookwise.process_webhook"}
```

### 269-import-number-name

Arguments: `POST /endpoint/import`

at effects, line 40, column 237, char 4111: expected "….1\",\"headers\":{\"⟨H⟩ost\":\"127.0.0.1:", got "….1\",\"headers\":{\"⟨C⟩ontent-Type\":\"ap…"

effects:

```diff
  ⋮
  <uuid>	Charlie SOC	\N	cfg-charlie-0000000000000000000000000000000000000000000000000003	ACME	fernet(https://soc.example.com/hook)	$.score	5.0	\N	\N	True	<ts>	1	\N	hookwise	\N	$.severity	high	
  ## table customer_webhook_delivery
  ## table delivery_outbox
- <uuid>	<uuid>	hookwise.process_webhook	{"config_id":"cfg-alpha-0000000000000000000000000000000000000000000000000001","data":{"heartbeat":{"status":0},"monitor":{"name":"web-1"}},"request_id":"<uuid>","source_ip":"127.0.0.1","headers":{"Host":"127.0.0.1:[..]","Connection":"close","Content-Type":"application/json","User-Agent":"hookwise-harness/1","Content-Length":"58"},"log_id":"<uuid>"}	dispatched	1	\N	<ts>	<ts>
+ <uuid>	<uuid>	hookwise.process_webhook	{"config_id":"cfg-alpha-0000000000000000000000000000000000000000000000000001","data":{"heartbeat":{"status":0},"monitor":{"name":"web-1"}},"request_id":"<uuid>","source_ip":"127.0.0.1","headers":{"Content-Type":"application/json","User-Agent":"hookwise-harness/1","Accept":"*/*","Host":"127.0.0.1:38773","Content-Length":"58"},"log_id":"<uuid>"}	dispatched	1	\N	<ts>	<ts>
  ## table endpoint_tag
  <uuid>	db	<ts>
  <uuid>	newtag	<ts>
  ⋮
  cfg-delta-000000000000000000000000000000000000000000000000000004	Delta archived	fernet(delta-bearer-token-0004)	\N	\N	\N	\N	\N	\N	\N	heartbeat.status	0	1	\N	\N	\N	\N	\N	\N	<ts>	\N	False	False	\N	\N	False	2	\N	False	True	False	OK	\N	\N	\N	\N	False	24	\N	\N	\N	60	True	5	1	300	False	<ts>	\N	60	\N	False	\N	\N	\N	True	True
  cfg-echo-0000000000000000000000000000000000000000000000000000005	Echo rotate	fernet(zYO5k4z6QX7qvig0rZZFLLSbxCsInqNJ1ogWBGUVR-k)	\N	\N	\N	\N	\N	\N	\N	heartbeat.status	0	1	\N	\N	\N	\N	\N	<ts>	<ts>	\N	True	False	\N	\N	False	0	\N	False	True	False	OK	\N	\N	\N	\N	False	24	\N	\N	<last4-ok>	60	True	5	1	300	False	\N	\N	60	\N	False	\N	\N	\N	True	True
  ## table webhook_log
- <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}	queued	\N	\N	<ts>	\N	{"Host": "127.0.0.1:[..]", "Connection": "close", "Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Content-Length": "58"}	\N	\N	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
- <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"rejected_body_sha256": "cb755fc252d5f15a58e660e781a8099fa5e0f3d84fba9d0f0356f6020a2cdf99", "rejected_body_bytes": 28, "preview": "{\"heartbeat\": {\"status\": 0}}", "preview_truncated": false}	failed	Missing Bearer Token	\N	<ts>	\N	{"Host": "127.0.0.1:[..]", "Connection": "close", "Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Content-Length": "28"}	\N	0.0	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	<ts>	\N	request_rejected	\N	\N	\N	\N	\N
+ <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}	queued	\N	\N	<ts>	\N	{"Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Accept": "*/*", "Host": "127.0.0.1:38773", "Content-Length": "58"}	\N	\N	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
+ <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"rejected_body_sha256": "cb755fc252d5f15a58e660e781a8099fa5e0f3d84fba9d0f0356f6020a2cdf99", "rejected_body_bytes": 28, "preview": "{\"heartbeat\": {\"status\": 0}}", "preview_truncated": false}	failed	Missing Bearer Token	\N	<ts>	\N	{"Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Accept": "*/*", "Host": "127.0.0.1:38773", "Content-Length": "28"}	\N	0.0	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	<ts>	\N	request_rejected	\N	\N	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	req-0000	{"heartbeat": {"status": 0}, "monitor": {"name": "web-0"}, "msg": "\u00dcn\u00efc\u00f8d\u00e9 \u2713"}	processed	\N	1000	<ts>	create	{"Content-Type": "application/json"}	\N	\N	203.0.113.7	0	\N	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	req-0001	{"heartbeat": {"status": 1}, "monitor": {"name": "web-1"}, "msg": "\u00dcn\u00efc\u00f8d\u00e9 \u2713"}	failed	\N	\N	<ts>	\N	{"Content-Type": "application/json"}	\N	\N	203.0.113.7	0	\N	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	req-0002	{"heartbeat": {"status": 0}, "monitor": {"name": "web-2"}, "msg": "\u00dcn\u00efc\u00f8d\u00e9 \u2713"}	dlq	\N	\N	<ts>	\N	{"Content-Type": "application/json"}	\N	\N	203.0.113.7	0	\N	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
  ⋮
  hookwise:user-sessions:[..] set expiring ["OhC8y2r430-aMBrUptIIh8vPavtwh3oxprczk6MAsCw"]
  hookwise:user-sessions:[..] set expiring ["MWhvYLqcs91atC1oyuaEJ46XxnwGJktwiuxtdjZf5BM"]
  ## queued jobs
- {"args": ["cfg-alpha-0000000000000000000000000000000000000000000000000001", {"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}, "[..]"], "kwargs": {"headers": {"Connection": "close", "Content-Length": "58", "Content-Type": "application/json", "Host": "127.0.0.1:[..]", "User-Agent": "hookwise-harness/1"}, "log_id": "[..]", "source_ip": "127.0.0.1"}, "task": "hookwise.process_webhook"}
+ {"args": ["cfg-alpha-0000000000000000000000000000000000000000000000000001", {"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}, "[..]"], "kwargs": {"headers": {"Accept": "*/*", "Content-Length": "58", "Content-Type": "application/json", "Host": "127.0.0.1:38773", "User-Agent": "hookwise-harness/1"}, "log_id": "[..]", "source_ip": "127.0.0.1"}, "task": "hookwise.process_webhook"}
```

### 270-import-form-body

Arguments: `POST /endpoint/import`

at effects, line 40, column 237, char 4111: expected "….1\",\"headers\":{\"⟨H⟩ost\":\"127.0.0.1:", got "….1\",\"headers\":{\"⟨C⟩ontent-Type\":\"ap…"

effects:

```diff
  ⋮
  <uuid>	Charlie SOC	\N	cfg-charlie-0000000000000000000000000000000000000000000000000003	ACME	fernet(https://soc.example.com/hook)	$.score	5.0	\N	\N	True	<ts>	1	\N	hookwise	\N	$.severity	high	
  ## table customer_webhook_delivery
  ## table delivery_outbox
- <uuid>	<uuid>	hookwise.process_webhook	{"config_id":"cfg-alpha-0000000000000000000000000000000000000000000000000001","data":{"heartbeat":{"status":0},"monitor":{"name":"web-1"}},"request_id":"<uuid>","source_ip":"127.0.0.1","headers":{"Host":"127.0.0.1:[..]","Connection":"close","Content-Type":"application/json","User-Agent":"hookwise-harness/1","Content-Length":"58"},"log_id":"<uuid>"}	dispatched	1	\N	<ts>	<ts>
+ <uuid>	<uuid>	hookwise.process_webhook	{"config_id":"cfg-alpha-0000000000000000000000000000000000000000000000000001","data":{"heartbeat":{"status":0},"monitor":{"name":"web-1"}},"request_id":"<uuid>","source_ip":"127.0.0.1","headers":{"Content-Type":"application/json","User-Agent":"hookwise-harness/1","Accept":"*/*","Host":"127.0.0.1:38773","Content-Length":"58"},"log_id":"<uuid>"}	dispatched	1	\N	<ts>	<ts>
  ## table endpoint_tag
  <uuid>	db	<ts>
  <uuid>	newtag	<ts>
  ⋮
  cfg-delta-000000000000000000000000000000000000000000000000000004	Delta archived	fernet(delta-bearer-token-0004)	\N	\N	\N	\N	\N	\N	\N	heartbeat.status	0	1	\N	\N	\N	\N	\N	\N	<ts>	\N	False	False	\N	\N	False	2	\N	False	True	False	OK	\N	\N	\N	\N	False	24	\N	\N	\N	60	True	5	1	300	False	<ts>	\N	60	\N	False	\N	\N	\N	True	True
  cfg-echo-0000000000000000000000000000000000000000000000000000005	Echo rotate	fernet(zYO5k4z6QX7qvig0rZZFLLSbxCsInqNJ1ogWBGUVR-k)	\N	\N	\N	\N	\N	\N	\N	heartbeat.status	0	1	\N	\N	\N	\N	\N	<ts>	<ts>	\N	True	False	\N	\N	False	0	\N	False	True	False	OK	\N	\N	\N	\N	False	24	\N	\N	<last4-ok>	60	True	5	1	300	False	\N	\N	60	\N	False	\N	\N	\N	True	True
  ## table webhook_log
- <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}	queued	\N	\N	<ts>	\N	{"Host": "127.0.0.1:[..]", "Connection": "close", "Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Content-Length": "58"}	\N	\N	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
- <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"rejected_body_sha256": "cb755fc252d5f15a58e660e781a8099fa5e0f3d84fba9d0f0356f6020a2cdf99", "rejected_body_bytes": 28, "preview": "{\"heartbeat\": {\"status\": 0}}", "preview_truncated": false}	failed	Missing Bearer Token	\N	<ts>	\N	{"Host": "127.0.0.1:[..]", "Connection": "close", "Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Content-Length": "28"}	\N	0.0	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	<ts>	\N	request_rejected	\N	\N	\N	\N	\N
+ <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}	queued	\N	\N	<ts>	\N	{"Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Accept": "*/*", "Host": "127.0.0.1:38773", "Content-Length": "58"}	\N	\N	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
+ <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"rejected_body_sha256": "cb755fc252d5f15a58e660e781a8099fa5e0f3d84fba9d0f0356f6020a2cdf99", "rejected_body_bytes": 28, "preview": "{\"heartbeat\": {\"status\": 0}}", "preview_truncated": false}	failed	Missing Bearer Token	\N	<ts>	\N	{"Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Accept": "*/*", "Host": "127.0.0.1:38773", "Content-Length": "28"}	\N	0.0	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	<ts>	\N	request_rejected	\N	\N	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	req-0000	{"heartbeat": {"status": 0}, "monitor": {"name": "web-0"}, "msg": "\u00dcn\u00efc\u00f8d\u00e9 \u2713"}	processed	\N	1000	<ts>	create	{"Content-Type": "application/json"}	\N	\N	203.0.113.7	0	\N	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	req-0001	{"heartbeat": {"status": 1}, "monitor": {"name": "web-1"}, "msg": "\u00dcn\u00efc\u00f8d\u00e9 \u2713"}	failed	\N	\N	<ts>	\N	{"Content-Type": "application/json"}	\N	\N	203.0.113.7	0	\N	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	req-0002	{"heartbeat": {"status": 0}, "monitor": {"name": "web-2"}, "msg": "\u00dcn\u00efc\u00f8d\u00e9 \u2713"}	dlq	\N	\N	<ts>	\N	{"Content-Type": "application/json"}	\N	\N	203.0.113.7	0	\N	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
  ⋮
  hookwise:user-sessions:[..] set expiring ["OhC8y2r430-aMBrUptIIh8vPavtwh3oxprczk6MAsCw"]
  hookwise:user-sessions:[..] set expiring ["MWhvYLqcs91atC1oyuaEJ46XxnwGJktwiuxtdjZf5BM"]
  ## queued jobs
- {"args": ["cfg-alpha-0000000000000000000000000000000000000000000000000001", {"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}, "[..]"], "kwargs": {"headers": {"Connection": "close", "Content-Length": "58", "Content-Type": "application/json", "Host": "127.0.0.1:[..]", "User-Agent": "hookwise-harness/1"}, "log_id": "[..]", "source_ip": "127.0.0.1"}, "task": "hookwise.process_webhook"}
+ {"args": ["cfg-alpha-0000000000000000000000000000000000000000000000000001", {"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}, "[..]"], "kwargs": {"headers": {"Accept": "*/*", "Content-Length": "58", "Content-Type": "application/json", "Host": "127.0.0.1:38773", "User-Agent": "hookwise-harness/1"}, "log_id": "[..]", "source_ip": "127.0.0.1"}, "task": "hookwise.process_webhook"}
```

### 271-import-viewer

Arguments: `POST /endpoint/import`

at effects, line 41, column 237, char 4194: expected "….1\",\"headers\":{\"⟨H⟩ost\":\"127.0.0.1:", got "….1\",\"headers\":{\"⟨C⟩ontent-Type\":\"ap…"

effects:

```diff
  ⋮
  <uuid>	Charlie SOC	\N	cfg-charlie-0000000000000000000000000000000000000000000000000003	ACME	fernet(https://soc.example.com/hook)	$.score	5.0	\N	\N	True	<ts>	1	\N	hookwise	\N	$.severity	high	
  ## table customer_webhook_delivery
  ## table delivery_outbox
- <uuid>	<uuid>	hookwise.process_webhook	{"config_id":"cfg-alpha-0000000000000000000000000000000000000000000000000001","data":{"heartbeat":{"status":0},"monitor":{"name":"web-1"}},"request_id":"<uuid>","source_ip":"127.0.0.1","headers":{"Host":"127.0.0.1:[..]","Connection":"close","Content-Type":"application/json","User-Agent":"hookwise-harness/1","Content-Length":"58"},"log_id":"<uuid>"}	dispatched	1	\N	<ts>	<ts>
+ <uuid>	<uuid>	hookwise.process_webhook	{"config_id":"cfg-alpha-0000000000000000000000000000000000000000000000000001","data":{"heartbeat":{"status":0},"monitor":{"name":"web-1"}},"request_id":"<uuid>","source_ip":"127.0.0.1","headers":{"Content-Type":"application/json","User-Agent":"hookwise-harness/1","Accept":"*/*","Host":"127.0.0.1:38773","Content-Length":"58"},"log_id":"<uuid>"}	dispatched	1	\N	<ts>	<ts>
  ## table endpoint_tag
  <uuid>	db	<ts>
  <uuid>	newtag	<ts>
  ⋮
  cfg-delta-000000000000000000000000000000000000000000000000000004	Delta archived	fernet(delta-bearer-token-0004)	\N	\N	\N	\N	\N	\N	\N	heartbeat.status	0	1	\N	\N	\N	\N	\N	\N	<ts>	\N	False	False	\N	\N	False	2	\N	False	True	False	OK	\N	\N	\N	\N	False	24	\N	\N	\N	60	True	5	1	300	False	<ts>	\N	60	\N	False	\N	\N	\N	True	True
  cfg-echo-0000000000000000000000000000000000000000000000000000005	Echo rotate	fernet(zYO5k4z6QX7qvig0rZZFLLSbxCsInqNJ1ogWBGUVR-k)	\N	\N	\N	\N	\N	\N	\N	heartbeat.status	0	1	\N	\N	\N	\N	\N	<ts>	<ts>	\N	True	False	\N	\N	False	0	\N	False	True	False	OK	\N	\N	\N	\N	False	24	\N	\N	<last4-ok>	60	True	5	1	300	False	\N	\N	60	\N	False	\N	\N	\N	True	True
  ## table webhook_log
- <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}	queued	\N	\N	<ts>	\N	{"Host": "127.0.0.1:[..]", "Connection": "close", "Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Content-Length": "58"}	\N	\N	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
- <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"rejected_body_sha256": "cb755fc252d5f15a58e660e781a8099fa5e0f3d84fba9d0f0356f6020a2cdf99", "rejected_body_bytes": 28, "preview": "{\"heartbeat\": {\"status\": 0}}", "preview_truncated": false}	failed	Missing Bearer Token	\N	<ts>	\N	{"Host": "127.0.0.1:[..]", "Connection": "close", "Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Content-Length": "28"}	\N	0.0	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	<ts>	\N	request_rejected	\N	\N	\N	\N	\N
+ <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}	queued	\N	\N	<ts>	\N	{"Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Accept": "*/*", "Host": "127.0.0.1:38773", "Content-Length": "58"}	\N	\N	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
+ <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"rejected_body_sha256": "cb755fc252d5f15a58e660e781a8099fa5e0f3d84fba9d0f0356f6020a2cdf99", "rejected_body_bytes": 28, "preview": "{\"heartbeat\": {\"status\": 0}}", "preview_truncated": false}	failed	Missing Bearer Token	\N	<ts>	\N	{"Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Accept": "*/*", "Host": "127.0.0.1:38773", "Content-Length": "28"}	\N	0.0	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	<ts>	\N	request_rejected	\N	\N	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	req-0000	{"heartbeat": {"status": 0}, "monitor": {"name": "web-0"}, "msg": "\u00dcn\u00efc\u00f8d\u00e9 \u2713"}	processed	\N	1000	<ts>	create	{"Content-Type": "application/json"}	\N	\N	203.0.113.7	0	\N	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	req-0001	{"heartbeat": {"status": 1}, "monitor": {"name": "web-1"}, "msg": "\u00dcn\u00efc\u00f8d\u00e9 \u2713"}	failed	\N	\N	<ts>	\N	{"Content-Type": "application/json"}	\N	\N	203.0.113.7	0	\N	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	req-0002	{"heartbeat": {"status": 0}, "monitor": {"name": "web-2"}, "msg": "\u00dcn\u00efc\u00f8d\u00e9 \u2713"}	dlq	\N	\N	<ts>	\N	{"Content-Type": "application/json"}	\N	\N	203.0.113.7	0	\N	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
  ⋮
  hookwise:user-sessions:[..] set expiring ["OhC8y2r430-aMBrUptIIh8vPavtwh3oxprczk6MAsCw"]
  hookwise:user-sessions:[..] set expiring ["MWhvYLqcs91atC1oyuaEJ46XxnwGJktwiuxtdjZf5BM"]
  ## queued jobs
- {"args": ["cfg-alpha-0000000000000000000000000000000000000000000000000001", {"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}, "[..]"], "kwargs": {"headers": {"Connection": "close", "Content-Length": "58", "Content-Type": "application/json", "Host": "127.0.0.1:[..]", "User-Agent": "hookwise-harness/1"}, "log_id": "[..]", "source_ip": "127.0.0.1"}, "task": "hookwise.process_webhook"}
+ {"args": ["cfg-alpha-0000000000000000000000000000000000000000000000000001", {"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}, "[..]"], "kwargs": {"headers": {"Accept": "*/*", "Content-Length": "58", "Content-Type": "application/json", "Host": "127.0.0.1:38773", "User-Agent": "hookwise-harness/1"}, "log_id": "[..]", "source_ip": "127.0.0.1"}, "task": "hookwise.process_webhook"}
```

### 272-archive

Arguments: `POST /endpoint/archive/cfg-echo-0000000000000000000000000000000000000000000000000000005`

at effects, line 42, column 237, char 4318: expected "….1\",\"headers\":{\"⟨H⟩ost\":\"127.0.0.1:", got "….1\",\"headers\":{\"⟨C⟩ontent-Type\":\"ap…"

effects:

```diff
  ⋮
  <uuid>	Charlie SOC	\N	cfg-charlie-0000000000000000000000000000000000000000000000000003	ACME	fernet(https://soc.example.com/hook)	$.score	5.0	\N	\N	True	<ts>	1	\N	hookwise	\N	$.severity	high	
  ## table customer_webhook_delivery
  ## table delivery_outbox
- <uuid>	<uuid>	hookwise.process_webhook	{"config_id":"cfg-alpha-0000000000000000000000000000000000000000000000000001","data":{"heartbeat":{"status":0},"monitor":{"name":"web-1"}},"request_id":"<uuid>","source_ip":"127.0.0.1","headers":{"Host":"127.0.0.1:[..]","Connection":"close","Content-Type":"application/json","User-Agent":"hookwise-harness/1","Content-Length":"58"},"log_id":"<uuid>"}	dispatched	1	\N	<ts>	<ts>
+ <uuid>	<uuid>	hookwise.process_webhook	{"config_id":"cfg-alpha-0000000000000000000000000000000000000000000000000001","data":{"heartbeat":{"status":0},"monitor":{"name":"web-1"}},"request_id":"<uuid>","source_ip":"127.0.0.1","headers":{"Content-Type":"application/json","User-Agent":"hookwise-harness/1","Accept":"*/*","Host":"127.0.0.1:38773","Content-Length":"58"},"log_id":"<uuid>"}	dispatched	1	\N	<ts>	<ts>
  ## table endpoint_tag
  <uuid>	db	<ts>
  <uuid>	newtag	<ts>
  ⋮
  cfg-delta-000000000000000000000000000000000000000000000000000004	Delta archived	fernet(delta-bearer-token-0004)	\N	\N	\N	\N	\N	\N	\N	heartbeat.status	0	1	\N	\N	\N	\N	\N	\N	<ts>	\N	False	False	\N	\N	False	2	\N	False	True	False	OK	\N	\N	\N	\N	False	24	\N	\N	\N	60	True	5	1	300	False	<ts>	\N	60	\N	False	\N	\N	\N	True	True
  cfg-echo-0000000000000000000000000000000000000000000000000000005	Echo rotate	fernet(zYO5k4z6QX7qvig0rZZFLLSbxCsInqNJ1ogWBGUVR-k)	\N	\N	\N	\N	\N	\N	\N	heartbeat.status	0	1	\N	\N	\N	\N	\N	<ts>	<ts>	\N	False	False	\N	\N	False	0	\N	False	True	False	OK	\N	\N	\N	\N	False	24	\N	\N	<last4-ok>	60	True	5	1	300	False	<ts>	\N	60	\N	False	\N	\N	\N	True	True
  ## table webhook_log
- <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}	queued	\N	\N	<ts>	\N	{"Host": "127.0.0.1:[..]", "Connection": "close", "Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Content-Length": "58"}	\N	\N	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
- <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"rejected_body_sha256": "cb755fc252d5f15a58e660e781a8099fa5e0f3d84fba9d0f0356f6020a2cdf99", "rejected_body_bytes": 28, "preview": "{\"heartbeat\": {\"status\": 0}}", "preview_truncated": false}	failed	Missing Bearer Token	\N	<ts>	\N	{"Host": "127.0.0.1:[..]", "Connection": "close", "Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Content-Length": "28"}	\N	0.0	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	<ts>	\N	request_rejected	\N	\N	\N	\N	\N
+ <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}	queued	\N	\N	<ts>	\N	{"Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Accept": "*/*", "Host": "127.0.0.1:38773", "Content-Length": "58"}	\N	\N	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
+ <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"rejected_body_sha256": "cb755fc252d5f15a58e660e781a8099fa5e0f3d84fba9d0f0356f6020a2cdf99", "rejected_body_bytes": 28, "preview": "{\"heartbeat\": {\"status\": 0}}", "preview_truncated": false}	failed	Missing Bearer Token	\N	<ts>	\N	{"Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Accept": "*/*", "Host": "127.0.0.1:38773", "Content-Length": "28"}	\N	0.0	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	<ts>	\N	request_rejected	\N	\N	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	req-0000	{"heartbeat": {"status": 0}, "monitor": {"name": "web-0"}, "msg": "\u00dcn\u00efc\u00f8d\u00e9 \u2713"}	processed	\N	1000	<ts>	create	{"Content-Type": "application/json"}	\N	\N	203.0.113.7	0	\N	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	req-0001	{"heartbeat": {"status": 1}, "monitor": {"name": "web-1"}, "msg": "\u00dcn\u00efc\u00f8d\u00e9 \u2713"}	failed	\N	\N	<ts>	\N	{"Content-Type": "application/json"}	\N	\N	203.0.113.7	0	\N	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	req-0002	{"heartbeat": {"status": 0}, "monitor": {"name": "web-2"}, "msg": "\u00dcn\u00efc\u00f8d\u00e9 \u2713"}	dlq	\N	\N	<ts>	\N	{"Content-Type": "application/json"}	\N	\N	203.0.113.7	0	\N	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
  ⋮
  hookwise:user-sessions:[..] set expiring ["OhC8y2r430-aMBrUptIIh8vPavtwh3oxprczk6MAsCw"]
  hookwise:user-sessions:[..] set expiring ["MWhvYLqcs91atC1oyuaEJ46XxnwGJktwiuxtdjZf5BM"]
  ## queued jobs
- {"args": ["cfg-alpha-0000000000000000000000000000000000000000000000000001", {"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}, "[..]"], "kwargs": {"headers": {"Connection": "close", "Content-Length": "58", "Content-Type": "application/json", "Host": "127.0.0.1:[..]", "User-Agent": "hookwise-harness/1"}, "log_id": "[..]", "source_ip": "127.0.0.1"}, "task": "hookwise.process_webhook"}
+ {"args": ["cfg-alpha-0000000000000000000000000000000000000000000000000001", {"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}, "[..]"], "kwargs": {"headers": {"Accept": "*/*", "Content-Length": "58", "Content-Type": "application/json", "Host": "127.0.0.1:38773", "User-Agent": "hookwise-harness/1"}, "log_id": "[..]", "source_ip": "127.0.0.1"}, "task": "hookwise.process_webhook"}
```

### 273-archive-viewer

Arguments: `POST /endpoint/archive/cfg-echo-0000000000000000000000000000000000000000000000000000005`

at effects, line 43, column 237, char 4469: expected "….1\",\"headers\":{\"⟨H⟩ost\":\"127.0.0.1:", got "….1\",\"headers\":{\"⟨C⟩ontent-Type\":\"ap…"

effects:

```diff
  ⋮
  <uuid>	Charlie SOC	\N	cfg-charlie-0000000000000000000000000000000000000000000000000003	ACME	fernet(https://soc.example.com/hook)	$.score	5.0	\N	\N	True	<ts>	1	\N	hookwise	\N	$.severity	high	
  ## table customer_webhook_delivery
  ## table delivery_outbox
- <uuid>	<uuid>	hookwise.process_webhook	{"config_id":"cfg-alpha-0000000000000000000000000000000000000000000000000001","data":{"heartbeat":{"status":0},"monitor":{"name":"web-1"}},"request_id":"<uuid>","source_ip":"127.0.0.1","headers":{"Host":"127.0.0.1:[..]","Connection":"close","Content-Type":"application/json","User-Agent":"hookwise-harness/1","Content-Length":"58"},"log_id":"<uuid>"}	dispatched	1	\N	<ts>	<ts>
+ <uuid>	<uuid>	hookwise.process_webhook	{"config_id":"cfg-alpha-0000000000000000000000000000000000000000000000000001","data":{"heartbeat":{"status":0},"monitor":{"name":"web-1"}},"request_id":"<uuid>","source_ip":"127.0.0.1","headers":{"Content-Type":"application/json","User-Agent":"hookwise-harness/1","Accept":"*/*","Host":"127.0.0.1:38773","Content-Length":"58"},"log_id":"<uuid>"}	dispatched	1	\N	<ts>	<ts>
  ## table endpoint_tag
  <uuid>	db	<ts>
  <uuid>	newtag	<ts>
  ⋮
  cfg-delta-000000000000000000000000000000000000000000000000000004	Delta archived	fernet(delta-bearer-token-0004)	\N	\N	\N	\N	\N	\N	\N	heartbeat.status	0	1	\N	\N	\N	\N	\N	\N	<ts>	\N	False	False	\N	\N	False	2	\N	False	True	False	OK	\N	\N	\N	\N	False	24	\N	\N	\N	60	True	5	1	300	False	<ts>	\N	60	\N	False	\N	\N	\N	True	True
  cfg-echo-0000000000000000000000000000000000000000000000000000005	Echo rotate	fernet(zYO5k4z6QX7qvig0rZZFLLSbxCsInqNJ1ogWBGUVR-k)	\N	\N	\N	\N	\N	\N	\N	heartbeat.status	0	1	\N	\N	\N	\N	\N	<ts>	<ts>	\N	False	False	\N	\N	False	0	\N	False	True	False	OK	\N	\N	\N	\N	False	24	\N	\N	<last4-ok>	60	True	5	1	300	False	<ts>	\N	60	\N	False	\N	\N	\N	True	True
  ## table webhook_log
- <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}	queued	\N	\N	<ts>	\N	{"Host": "127.0.0.1:[..]", "Connection": "close", "Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Content-Length": "58"}	\N	\N	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
- <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"rejected_body_sha256": "cb755fc252d5f15a58e660e781a8099fa5e0f3d84fba9d0f0356f6020a2cdf99", "rejected_body_bytes": 28, "preview": "{\"heartbeat\": {\"status\": 0}}", "preview_truncated": false}	failed	Missing Bearer Token	\N	<ts>	\N	{"Host": "127.0.0.1:[..]", "Connection": "close", "Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Content-Length": "28"}	\N	0.0	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	<ts>	\N	request_rejected	\N	\N	\N	\N	\N
+ <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}	queued	\N	\N	<ts>	\N	{"Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Accept": "*/*", "Host": "127.0.0.1:38773", "Content-Length": "58"}	\N	\N	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
+ <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"rejected_body_sha256": "cb755fc252d5f15a58e660e781a8099fa5e0f3d84fba9d0f0356f6020a2cdf99", "rejected_body_bytes": 28, "preview": "{\"heartbeat\": {\"status\": 0}}", "preview_truncated": false}	failed	Missing Bearer Token	\N	<ts>	\N	{"Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Accept": "*/*", "Host": "127.0.0.1:38773", "Content-Length": "28"}	\N	0.0	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	<ts>	\N	request_rejected	\N	\N	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	req-0000	{"heartbeat": {"status": 0}, "monitor": {"name": "web-0"}, "msg": "\u00dcn\u00efc\u00f8d\u00e9 \u2713"}	processed	\N	1000	<ts>	create	{"Content-Type": "application/json"}	\N	\N	203.0.113.7	0	\N	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	req-0001	{"heartbeat": {"status": 1}, "monitor": {"name": "web-1"}, "msg": "\u00dcn\u00efc\u00f8d\u00e9 \u2713"}	failed	\N	\N	<ts>	\N	{"Content-Type": "application/json"}	\N	\N	203.0.113.7	0	\N	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	req-0002	{"heartbeat": {"status": 0}, "monitor": {"name": "web-2"}, "msg": "\u00dcn\u00efc\u00f8d\u00e9 \u2713"}	dlq	\N	\N	<ts>	\N	{"Content-Type": "application/json"}	\N	\N	203.0.113.7	0	\N	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
  ⋮
  hookwise:user-sessions:[..] set expiring ["OhC8y2r430-aMBrUptIIh8vPavtwh3oxprczk6MAsCw"]
  hookwise:user-sessions:[..] set expiring ["MWhvYLqcs91atC1oyuaEJ46XxnwGJktwiuxtdjZf5BM"]
  ## queued jobs
- {"args": ["cfg-alpha-0000000000000000000000000000000000000000000000000001", {"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}, "[..]"], "kwargs": {"headers": {"Connection": "close", "Content-Length": "58", "Content-Type": "application/json", "Host": "127.0.0.1:[..]", "User-Agent": "hookwise-harness/1"}, "log_id": "[..]", "source_ip": "127.0.0.1"}, "task": "hookwise.process_webhook"}
+ {"args": ["cfg-alpha-0000000000000000000000000000000000000000000000000001", {"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}, "[..]"], "kwargs": {"headers": {"Accept": "*/*", "Content-Length": "58", "Content-Type": "application/json", "Host": "127.0.0.1:38773", "User-Agent": "hookwise-harness/1"}, "log_id": "[..]", "source_ip": "127.0.0.1"}, "task": "hookwise.process_webhook"}
```

### 274-archive-missing

Arguments: `POST /endpoint/archive/cfg-missing`

at effects, line 43, column 237, char 4469: expected "….1\",\"headers\":{\"⟨H⟩ost\":\"127.0.0.1:", got "….1\",\"headers\":{\"⟨C⟩ontent-Type\":\"ap…"

effects:

```diff
  ⋮
  <uuid>	Charlie SOC	\N	cfg-charlie-0000000000000000000000000000000000000000000000000003	ACME	fernet(https://soc.example.com/hook)	$.score	5.0	\N	\N	True	<ts>	1	\N	hookwise	\N	$.severity	high	
  ## table customer_webhook_delivery
  ## table delivery_outbox
- <uuid>	<uuid>	hookwise.process_webhook	{"config_id":"cfg-alpha-0000000000000000000000000000000000000000000000000001","data":{"heartbeat":{"status":0},"monitor":{"name":"web-1"}},"request_id":"<uuid>","source_ip":"127.0.0.1","headers":{"Host":"127.0.0.1:[..]","Connection":"close","Content-Type":"application/json","User-Agent":"hookwise-harness/1","Content-Length":"58"},"log_id":"<uuid>"}	dispatched	1	\N	<ts>	<ts>
+ <uuid>	<uuid>	hookwise.process_webhook	{"config_id":"cfg-alpha-0000000000000000000000000000000000000000000000000001","data":{"heartbeat":{"status":0},"monitor":{"name":"web-1"}},"request_id":"<uuid>","source_ip":"127.0.0.1","headers":{"Content-Type":"application/json","User-Agent":"hookwise-harness/1","Accept":"*/*","Host":"127.0.0.1:38773","Content-Length":"58"},"log_id":"<uuid>"}	dispatched	1	\N	<ts>	<ts>
  ## table endpoint_tag
  <uuid>	db	<ts>
  <uuid>	newtag	<ts>
  ⋮
  cfg-delta-000000000000000000000000000000000000000000000000000004	Delta archived	fernet(delta-bearer-token-0004)	\N	\N	\N	\N	\N	\N	\N	heartbeat.status	0	1	\N	\N	\N	\N	\N	\N	<ts>	\N	False	False	\N	\N	False	2	\N	False	True	False	OK	\N	\N	\N	\N	False	24	\N	\N	\N	60	True	5	1	300	False	<ts>	\N	60	\N	False	\N	\N	\N	True	True
  cfg-echo-0000000000000000000000000000000000000000000000000000005	Echo rotate	fernet(zYO5k4z6QX7qvig0rZZFLLSbxCsInqNJ1ogWBGUVR-k)	\N	\N	\N	\N	\N	\N	\N	heartbeat.status	0	1	\N	\N	\N	\N	\N	<ts>	<ts>	\N	False	False	\N	\N	False	0	\N	False	True	False	OK	\N	\N	\N	\N	False	24	\N	\N	<last4-ok>	60	True	5	1	300	False	<ts>	\N	60	\N	False	\N	\N	\N	True	True
  ## table webhook_log
- <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}	queued	\N	\N	<ts>	\N	{"Host": "127.0.0.1:[..]", "Connection": "close", "Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Content-Length": "58"}	\N	\N	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
- <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"rejected_body_sha256": "cb755fc252d5f15a58e660e781a8099fa5e0f3d84fba9d0f0356f6020a2cdf99", "rejected_body_bytes": 28, "preview": "{\"heartbeat\": {\"status\": 0}}", "preview_truncated": false}	failed	Missing Bearer Token	\N	<ts>	\N	{"Host": "127.0.0.1:[..]", "Connection": "close", "Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Content-Length": "28"}	\N	0.0	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	<ts>	\N	request_rejected	\N	\N	\N	\N	\N
+ <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}	queued	\N	\N	<ts>	\N	{"Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Accept": "*/*", "Host": "127.0.0.1:38773", "Content-Length": "58"}	\N	\N	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
+ <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"rejected_body_sha256": "cb755fc252d5f15a58e660e781a8099fa5e0f3d84fba9d0f0356f6020a2cdf99", "rejected_body_bytes": 28, "preview": "{\"heartbeat\": {\"status\": 0}}", "preview_truncated": false}	failed	Missing Bearer Token	\N	<ts>	\N	{"Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Accept": "*/*", "Host": "127.0.0.1:38773", "Content-Length": "28"}	\N	0.0	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	<ts>	\N	request_rejected	\N	\N	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	req-0000	{"heartbeat": {"status": 0}, "monitor": {"name": "web-0"}, "msg": "\u00dcn\u00efc\u00f8d\u00e9 \u2713"}	processed	\N	1000	<ts>	create	{"Content-Type": "application/json"}	\N	\N	203.0.113.7	0	\N	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	req-0001	{"heartbeat": {"status": 1}, "monitor": {"name": "web-1"}, "msg": "\u00dcn\u00efc\u00f8d\u00e9 \u2713"}	failed	\N	\N	<ts>	\N	{"Content-Type": "application/json"}	\N	\N	203.0.113.7	0	\N	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	req-0002	{"heartbeat": {"status": 0}, "monitor": {"name": "web-2"}, "msg": "\u00dcn\u00efc\u00f8d\u00e9 \u2713"}	dlq	\N	\N	<ts>	\N	{"Content-Type": "application/json"}	\N	\N	203.0.113.7	0	\N	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
  ⋮
  hookwise:user-sessions:[..] set expiring ["OhC8y2r430-aMBrUptIIh8vPavtwh3oxprczk6MAsCw"]
  hookwise:user-sessions:[..] set expiring ["MWhvYLqcs91atC1oyuaEJ46XxnwGJktwiuxtdjZf5BM"]
  ## queued jobs
- {"args": ["cfg-alpha-0000000000000000000000000000000000000000000000000001", {"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}, "[..]"], "kwargs": {"headers": {"Connection": "close", "Content-Length": "58", "Content-Type": "application/json", "Host": "127.0.0.1:[..]", "User-Agent": "hookwise-harness/1"}, "log_id": "[..]", "source_ip": "127.0.0.1"}, "task": "hookwise.process_webhook"}
+ {"args": ["cfg-alpha-0000000000000000000000000000000000000000000000000001", {"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}, "[..]"], "kwargs": {"headers": {"Accept": "*/*", "Content-Length": "58", "Content-Type": "application/json", "Host": "127.0.0.1:38773", "User-Agent": "hookwise-harness/1"}, "log_id": "[..]", "source_ip": "127.0.0.1"}, "task": "hookwise.process_webhook"}
```

### 275-restore

Arguments: `POST /endpoint/restore/cfg-delta-000000000000000000000000000000000000000000000000000004`

at effects, line 44, column 237, char 4606: expected "….1\",\"headers\":{\"⟨H⟩ost\":\"127.0.0.1:", got "….1\",\"headers\":{\"⟨C⟩ontent-Type\":\"ap…"

effects:

```diff
  ⋮
  <uuid>	Charlie SOC	\N	cfg-charlie-0000000000000000000000000000000000000000000000000003	ACME	fernet(https://soc.example.com/hook)	$.score	5.0	\N	\N	True	<ts>	1	\N	hookwise	\N	$.severity	high	
  ## table customer_webhook_delivery
  ## table delivery_outbox
- <uuid>	<uuid>	hookwise.process_webhook	{"config_id":"cfg-alpha-0000000000000000000000000000000000000000000000000001","data":{"heartbeat":{"status":0},"monitor":{"name":"web-1"}},"request_id":"<uuid>","source_ip":"127.0.0.1","headers":{"Host":"127.0.0.1:[..]","Connection":"close","Content-Type":"application/json","User-Agent":"hookwise-harness/1","Content-Length":"58"},"log_id":"<uuid>"}	dispatched	1	\N	<ts>	<ts>
+ <uuid>	<uuid>	hookwise.process_webhook	{"config_id":"cfg-alpha-0000000000000000000000000000000000000000000000000001","data":{"heartbeat":{"status":0},"monitor":{"name":"web-1"}},"request_id":"<uuid>","source_ip":"127.0.0.1","headers":{"Content-Type":"application/json","User-Agent":"hookwise-harness/1","Accept":"*/*","Host":"127.0.0.1:38773","Content-Length":"58"},"log_id":"<uuid>"}	dispatched	1	\N	<ts>	<ts>
  ## table endpoint_tag
  <uuid>	db	<ts>
  <uuid>	newtag	<ts>
  ⋮
  cfg-delta-000000000000000000000000000000000000000000000000000004	Delta archived	fernet(delta-bearer-token-0004)	\N	\N	\N	\N	\N	\N	\N	heartbeat.status	0	1	\N	\N	\N	\N	\N	\N	<ts>	\N	False	False	\N	\N	False	2	\N	False	True	False	OK	\N	\N	\N	\N	False	24	\N	\N	\N	60	True	5	1	300	False	\N	\N	60	\N	False	\N	\N	\N	True	True
  cfg-echo-0000000000000000000000000000000000000000000000000000005	Echo rotate	fernet(zYO5k4z6QX7qvig0rZZFLLSbxCsInqNJ1ogWBGUVR-k)	\N	\N	\N	\N	\N	\N	\N	heartbeat.status	0	1	\N	\N	\N	\N	\N	<ts>	<ts>	\N	False	False	\N	\N	False	0	\N	False	True	False	OK	\N	\N	\N	\N	False	24	\N	\N	<last4-ok>	60	True	5	1	300	False	<ts>	\N	60	\N	False	\N	\N	\N	True	True
  ## table webhook_log
- <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}	queued	\N	\N	<ts>	\N	{"Host": "127.0.0.1:[..]", "Connection": "close", "Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Content-Length": "58"}	\N	\N	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
- <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"rejected_body_sha256": "cb755fc252d5f15a58e660e781a8099fa5e0f3d84fba9d0f0356f6020a2cdf99", "rejected_body_bytes": 28, "preview": "{\"heartbeat\": {\"status\": 0}}", "preview_truncated": false}	failed	Missing Bearer Token	\N	<ts>	\N	{"Host": "127.0.0.1:[..]", "Connection": "close", "Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Content-Length": "28"}	\N	0.0	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	<ts>	\N	request_rejected	\N	\N	\N	\N	\N
+ <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}	queued	\N	\N	<ts>	\N	{"Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Accept": "*/*", "Host": "127.0.0.1:38773", "Content-Length": "58"}	\N	\N	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
+ <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"rejected_body_sha256": "cb755fc252d5f15a58e660e781a8099fa5e0f3d84fba9d0f0356f6020a2cdf99", "rejected_body_bytes": 28, "preview": "{\"heartbeat\": {\"status\": 0}}", "preview_truncated": false}	failed	Missing Bearer Token	\N	<ts>	\N	{"Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Accept": "*/*", "Host": "127.0.0.1:38773", "Content-Length": "28"}	\N	0.0	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	<ts>	\N	request_rejected	\N	\N	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	req-0000	{"heartbeat": {"status": 0}, "monitor": {"name": "web-0"}, "msg": "\u00dcn\u00efc\u00f8d\u00e9 \u2713"}	processed	\N	1000	<ts>	create	{"Content-Type": "application/json"}	\N	\N	203.0.113.7	0	\N	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	req-0001	{"heartbeat": {"status": 1}, "monitor": {"name": "web-1"}, "msg": "\u00dcn\u00efc\u00f8d\u00e9 \u2713"}	failed	\N	\N	<ts>	\N	{"Content-Type": "application/json"}	\N	\N	203.0.113.7	0	\N	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	req-0002	{"heartbeat": {"status": 0}, "monitor": {"name": "web-2"}, "msg": "\u00dcn\u00efc\u00f8d\u00e9 \u2713"}	dlq	\N	\N	<ts>	\N	{"Content-Type": "application/json"}	\N	\N	203.0.113.7	0	\N	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
  ⋮
  hookwise:user-sessions:[..] set expiring ["OhC8y2r430-aMBrUptIIh8vPavtwh3oxprczk6MAsCw"]
  hookwise:user-sessions:[..] set expiring ["MWhvYLqcs91atC1oyuaEJ46XxnwGJktwiuxtdjZf5BM"]
  ## queued jobs
- {"args": ["cfg-alpha-0000000000000000000000000000000000000000000000000001", {"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}, "[..]"], "kwargs": {"headers": {"Connection": "close", "Content-Length": "58", "Content-Type": "application/json", "Host": "127.0.0.1:[..]", "User-Agent": "hookwise-harness/1"}, "log_id": "[..]", "source_ip": "127.0.0.1"}, "task": "hookwise.process_webhook"}
+ {"args": ["cfg-alpha-0000000000000000000000000000000000000000000000000001", {"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}, "[..]"], "kwargs": {"headers": {"Accept": "*/*", "Content-Length": "58", "Content-Type": "application/json", "Host": "127.0.0.1:38773", "User-Agent": "hookwise-harness/1"}, "log_id": "[..]", "source_ip": "127.0.0.1"}, "task": "hookwise.process_webhook"}
```

### 276-restore-not-archived

Arguments: `POST /endpoint/restore/cfg-charlie-0000000000000000000000000000000000000000000000000003`

at effects, line 45, column 237, char 4742: expected "….1\",\"headers\":{\"⟨H⟩ost\":\"127.0.0.1:", got "….1\",\"headers\":{\"⟨C⟩ontent-Type\":\"ap…"

effects:

```diff
  ⋮
  <uuid>	Charlie SOC	\N	cfg-charlie-0000000000000000000000000000000000000000000000000003	ACME	fernet(https://soc.example.com/hook)	$.score	5.0	\N	\N	True	<ts>	1	\N	hookwise	\N	$.severity	high	
  ## table customer_webhook_delivery
  ## table delivery_outbox
- <uuid>	<uuid>	hookwise.process_webhook	{"config_id":"cfg-alpha-0000000000000000000000000000000000000000000000000001","data":{"heartbeat":{"status":0},"monitor":{"name":"web-1"}},"request_id":"<uuid>","source_ip":"127.0.0.1","headers":{"Host":"127.0.0.1:[..]","Connection":"close","Content-Type":"application/json","User-Agent":"hookwise-harness/1","Content-Length":"58"},"log_id":"<uuid>"}	dispatched	1	\N	<ts>	<ts>
+ <uuid>	<uuid>	hookwise.process_webhook	{"config_id":"cfg-alpha-0000000000000000000000000000000000000000000000000001","data":{"heartbeat":{"status":0},"monitor":{"name":"web-1"}},"request_id":"<uuid>","source_ip":"127.0.0.1","headers":{"Content-Type":"application/json","User-Agent":"hookwise-harness/1","Accept":"*/*","Host":"127.0.0.1:38773","Content-Length":"58"},"log_id":"<uuid>"}	dispatched	1	\N	<ts>	<ts>
  ## table endpoint_tag
  <uuid>	db	<ts>
  <uuid>	newtag	<ts>
  ⋮
  cfg-delta-000000000000000000000000000000000000000000000000000004	Delta archived	fernet(delta-bearer-token-0004)	\N	\N	\N	\N	\N	\N	\N	heartbeat.status	0	1	\N	\N	\N	\N	\N	\N	<ts>	\N	False	False	\N	\N	False	2	\N	False	True	False	OK	\N	\N	\N	\N	False	24	\N	\N	\N	60	True	5	1	300	False	\N	\N	60	\N	False	\N	\N	\N	True	True
  cfg-echo-0000000000000000000000000000000000000000000000000000005	Echo rotate	fernet(zYO5k4z6QX7qvig0rZZFLLSbxCsInqNJ1ogWBGUVR-k)	\N	\N	\N	\N	\N	\N	\N	heartbeat.status	0	1	\N	\N	\N	\N	\N	<ts>	<ts>	\N	False	False	\N	\N	False	0	\N	False	True	False	OK	\N	\N	\N	\N	False	24	\N	\N	<last4-ok>	60	True	5	1	300	False	<ts>	\N	60	\N	False	\N	\N	\N	True	True
  ## table webhook_log
- <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}	queued	\N	\N	<ts>	\N	{"Host": "127.0.0.1:[..]", "Connection": "close", "Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Content-Length": "58"}	\N	\N	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
- <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"rejected_body_sha256": "cb755fc252d5f15a58e660e781a8099fa5e0f3d84fba9d0f0356f6020a2cdf99", "rejected_body_bytes": 28, "preview": "{\"heartbeat\": {\"status\": 0}}", "preview_truncated": false}	failed	Missing Bearer Token	\N	<ts>	\N	{"Host": "127.0.0.1:[..]", "Connection": "close", "Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Content-Length": "28"}	\N	0.0	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	<ts>	\N	request_rejected	\N	\N	\N	\N	\N
+ <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}	queued	\N	\N	<ts>	\N	{"Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Accept": "*/*", "Host": "127.0.0.1:38773", "Content-Length": "58"}	\N	\N	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
+ <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"rejected_body_sha256": "cb755fc252d5f15a58e660e781a8099fa5e0f3d84fba9d0f0356f6020a2cdf99", "rejected_body_bytes": 28, "preview": "{\"heartbeat\": {\"status\": 0}}", "preview_truncated": false}	failed	Missing Bearer Token	\N	<ts>	\N	{"Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Accept": "*/*", "Host": "127.0.0.1:38773", "Content-Length": "28"}	\N	0.0	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	<ts>	\N	request_rejected	\N	\N	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	req-0000	{"heartbeat": {"status": 0}, "monitor": {"name": "web-0"}, "msg": "\u00dcn\u00efc\u00f8d\u00e9 \u2713"}	processed	\N	1000	<ts>	create	{"Content-Type": "application/json"}	\N	\N	203.0.113.7	0	\N	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	req-0001	{"heartbeat": {"status": 1}, "monitor": {"name": "web-1"}, "msg": "\u00dcn\u00efc\u00f8d\u00e9 \u2713"}	failed	\N	\N	<ts>	\N	{"Content-Type": "application/json"}	\N	\N	203.0.113.7	0	\N	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	req-0002	{"heartbeat": {"status": 0}, "monitor": {"name": "web-2"}, "msg": "\u00dcn\u00efc\u00f8d\u00e9 \u2713"}	dlq	\N	\N	<ts>	\N	{"Content-Type": "application/json"}	\N	\N	203.0.113.7	0	\N	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
  ⋮
  hookwise:user-sessions:[..] set expiring ["OhC8y2r430-aMBrUptIIh8vPavtwh3oxprczk6MAsCw"]
  hookwise:user-sessions:[..] set expiring ["MWhvYLqcs91atC1oyuaEJ46XxnwGJktwiuxtdjZf5BM"]
  ## queued jobs
- {"args": ["cfg-alpha-0000000000000000000000000000000000000000000000000001", {"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}, "[..]"], "kwargs": {"headers": {"Connection": "close", "Content-Length": "58", "Content-Type": "application/json", "Host": "127.0.0.1:[..]", "User-Agent": "hookwise-harness/1"}, "log_id": "[..]", "source_ip": "127.0.0.1"}, "task": "hookwise.process_webhook"}
+ {"args": ["cfg-alpha-0000000000000000000000000000000000000000000000000001", {"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}, "[..]"], "kwargs": {"headers": {"Accept": "*/*", "Content-Length": "58", "Content-Type": "application/json", "Host": "127.0.0.1:38773", "User-Agent": "hookwise-harness/1"}, "log_id": "[..]", "source_ip": "127.0.0.1"}, "task": "hookwise.process_webhook"}
```

### 277-clone

Arguments: `POST /endpoint/clone/cfg-charlie-0000000000000000000000000000000000000000000000000003`

at effects, line 46, column 237, char 4887: expected "….1\",\"headers\":{\"⟨H⟩ost\":\"127.0.0.1:", got "….1\",\"headers\":{\"⟨C⟩ontent-Type\":\"ap…"

effects:

```diff
  ⋮
  <uuid>	Charlie SOC	\N	cfg-charlie-0000000000000000000000000000000000000000000000000003	ACME	fernet(https://soc.example.com/hook)	$.score	5.0	\N	\N	True	<ts>	1	\N	hookwise	\N	$.severity	high	
  ## table customer_webhook_delivery
  ## table delivery_outbox
- <uuid>	<uuid>	hookwise.process_webhook	{"config_id":"cfg-alpha-0000000000000000000000000000000000000000000000000001","data":{"heartbeat":{"status":0},"monitor":{"name":"web-1"}},"request_id":"<uuid>","source_ip":"127.0.0.1","headers":{"Host":"127.0.0.1:[..]","Connection":"close","Content-Type":"application/json","User-Agent":"hookwise-harness/1","Content-Length":"58"},"log_id":"<uuid>"}	dispatched	1	\N	<ts>	<ts>
+ <uuid>	<uuid>	hookwise.process_webhook	{"config_id":"cfg-alpha-0000000000000000000000000000000000000000000000000001","data":{"heartbeat":{"status":0},"monitor":{"name":"web-1"}},"request_id":"<uuid>","source_ip":"127.0.0.1","headers":{"Content-Type":"application/json","User-Agent":"hookwise-harness/1","Accept":"*/*","Host":"127.0.0.1:38773","Content-Length":"58"},"log_id":"<uuid>"}	dispatched	1	\N	<ts>	<ts>
  ## table endpoint_tag
  <uuid>	db	<ts>
  <uuid>	newtag	<ts>
  ⋮
  cfg-delta-000000000000000000000000000000000000000000000000000004	Delta archived	fernet(delta-bearer-token-0004)	\N	\N	\N	\N	\N	\N	\N	heartbeat.status	0	1	\N	\N	\N	\N	\N	\N	<ts>	\N	False	False	\N	\N	False	2	\N	False	True	False	OK	\N	\N	\N	\N	False	24	\N	\N	\N	60	True	5	1	300	False	\N	\N	60	\N	False	\N	\N	\N	True	True
  cfg-echo-0000000000000000000000000000000000000000000000000000005	Echo rotate	fernet(zYO5k4z6QX7qvig0rZZFLLSbxCsInqNJ1ogWBGUVR-k)	\N	\N	\N	\N	\N	\N	\N	heartbeat.status	0	1	\N	\N	\N	\N	\N	<ts>	<ts>	\N	False	False	\N	\N	False	0	\N	False	True	False	OK	\N	\N	\N	\N	False	24	\N	\N	<last4-ok>	60	True	5	1	300	False	<ts>	\N	60	\N	False	\N	\N	\N	True	True
  ## table webhook_log
- <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}	queued	\N	\N	<ts>	\N	{"Host": "127.0.0.1:[..]", "Connection": "close", "Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Content-Length": "58"}	\N	\N	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
- <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"rejected_body_sha256": "cb755fc252d5f15a58e660e781a8099fa5e0f3d84fba9d0f0356f6020a2cdf99", "rejected_body_bytes": 28, "preview": "{\"heartbeat\": {\"status\": 0}}", "preview_truncated": false}	failed	Missing Bearer Token	\N	<ts>	\N	{"Host": "127.0.0.1:[..]", "Connection": "close", "Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Content-Length": "28"}	\N	0.0	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	<ts>	\N	request_rejected	\N	\N	\N	\N	\N
+ <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}	queued	\N	\N	<ts>	\N	{"Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Accept": "*/*", "Host": "127.0.0.1:38773", "Content-Length": "58"}	\N	\N	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
+ <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"rejected_body_sha256": "cb755fc252d5f15a58e660e781a8099fa5e0f3d84fba9d0f0356f6020a2cdf99", "rejected_body_bytes": 28, "preview": "{\"heartbeat\": {\"status\": 0}}", "preview_truncated": false}	failed	Missing Bearer Token	\N	<ts>	\N	{"Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Accept": "*/*", "Host": "127.0.0.1:38773", "Content-Length": "28"}	\N	0.0	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	<ts>	\N	request_rejected	\N	\N	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	req-0000	{"heartbeat": {"status": 0}, "monitor": {"name": "web-0"}, "msg": "\u00dcn\u00efc\u00f8d\u00e9 \u2713"}	processed	\N	1000	<ts>	create	{"Content-Type": "application/json"}	\N	\N	203.0.113.7	0	\N	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	req-0001	{"heartbeat": {"status": 1}, "monitor": {"name": "web-1"}, "msg": "\u00dcn\u00efc\u00f8d\u00e9 \u2713"}	failed	\N	\N	<ts>	\N	{"Content-Type": "application/json"}	\N	\N	203.0.113.7	0	\N	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	req-0002	{"heartbeat": {"status": 0}, "monitor": {"name": "web-2"}, "msg": "\u00dcn\u00efc\u00f8d\u00e9 \u2713"}	dlq	\N	\N	<ts>	\N	{"Content-Type": "application/json"}	\N	\N	203.0.113.7	0	\N	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
  ⋮
  hookwise:user-sessions:[..] set expiring ["OhC8y2r430-aMBrUptIIh8vPavtwh3oxprczk6MAsCw"]
  hookwise:user-sessions:[..] set expiring ["MWhvYLqcs91atC1oyuaEJ46XxnwGJktwiuxtdjZf5BM"]
  ## queued jobs
- {"args": ["cfg-alpha-0000000000000000000000000000000000000000000000000001", {"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}, "[..]"], "kwargs": {"headers": {"Connection": "close", "Content-Length": "58", "Content-Type": "application/json", "Host": "127.0.0.1:[..]", "User-Agent": "hookwise-harness/1"}, "log_id": "[..]", "source_ip": "127.0.0.1"}, "task": "hookwise.process_webhook"}
+ {"args": ["cfg-alpha-0000000000000000000000000000000000000000000000000001", {"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}, "[..]"], "kwargs": {"headers": {"Accept": "*/*", "Content-Length": "58", "Content-Type": "application/json", "Host": "127.0.0.1:38773", "User-Agent": "hookwise-harness/1"}, "log_id": "[..]", "source_ip": "127.0.0.1"}, "task": "hookwise.process_webhook"}
```

### 278-clone-viewer

Arguments: `POST /endpoint/clone/cfg-charlie-0000000000000000000000000000000000000000000000000003`

at effects, line 47, column 237, char 5034: expected "….1\",\"headers\":{\"⟨H⟩ost\":\"127.0.0.1:", got "….1\",\"headers\":{\"⟨C⟩ontent-Type\":\"ap…"

effects:

```diff
  ⋮
  <uuid>	Charlie SOC	\N	cfg-charlie-0000000000000000000000000000000000000000000000000003	ACME	fernet(https://soc.example.com/hook)	$.score	5.0	\N	\N	True	<ts>	1	\N	hookwise	\N	$.severity	high	
  ## table customer_webhook_delivery
  ## table delivery_outbox
- <uuid>	<uuid>	hookwise.process_webhook	{"config_id":"cfg-alpha-0000000000000000000000000000000000000000000000000001","data":{"heartbeat":{"status":0},"monitor":{"name":"web-1"}},"request_id":"<uuid>","source_ip":"127.0.0.1","headers":{"Host":"127.0.0.1:[..]","Connection":"close","Content-Type":"application/json","User-Agent":"hookwise-harness/1","Content-Length":"58"},"log_id":"<uuid>"}	dispatched	1	\N	<ts>	<ts>
+ <uuid>	<uuid>	hookwise.process_webhook	{"config_id":"cfg-alpha-0000000000000000000000000000000000000000000000000001","data":{"heartbeat":{"status":0},"monitor":{"name":"web-1"}},"request_id":"<uuid>","source_ip":"127.0.0.1","headers":{"Content-Type":"application/json","User-Agent":"hookwise-harness/1","Accept":"*/*","Host":"127.0.0.1:38773","Content-Length":"58"},"log_id":"<uuid>"}	dispatched	1	\N	<ts>	<ts>
  ## table endpoint_tag
  <uuid>	db	<ts>
  <uuid>	newtag	<ts>
  ⋮
  cfg-delta-000000000000000000000000000000000000000000000000000004	Delta archived	fernet(delta-bearer-token-0004)	\N	\N	\N	\N	\N	\N	\N	heartbeat.status	0	1	\N	\N	\N	\N	\N	\N	<ts>	\N	False	False	\N	\N	False	2	\N	False	True	False	OK	\N	\N	\N	\N	False	24	\N	\N	\N	60	True	5	1	300	False	\N	\N	60	\N	False	\N	\N	\N	True	True
  cfg-echo-0000000000000000000000000000000000000000000000000000005	Echo rotate	fernet(zYO5k4z6QX7qvig0rZZFLLSbxCsInqNJ1ogWBGUVR-k)	\N	\N	\N	\N	\N	\N	\N	heartbeat.status	0	1	\N	\N	\N	\N	\N	<ts>	<ts>	\N	False	False	\N	\N	False	0	\N	False	True	False	OK	\N	\N	\N	\N	False	24	\N	\N	<last4-ok>	60	True	5	1	300	False	<ts>	\N	60	\N	False	\N	\N	\N	True	True
  ## table webhook_log
- <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}	queued	\N	\N	<ts>	\N	{"Host": "127.0.0.1:[..]", "Connection": "close", "Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Content-Length": "58"}	\N	\N	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
- <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"rejected_body_sha256": "cb755fc252d5f15a58e660e781a8099fa5e0f3d84fba9d0f0356f6020a2cdf99", "rejected_body_bytes": 28, "preview": "{\"heartbeat\": {\"status\": 0}}", "preview_truncated": false}	failed	Missing Bearer Token	\N	<ts>	\N	{"Host": "127.0.0.1:[..]", "Connection": "close", "Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Content-Length": "28"}	\N	0.0	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	<ts>	\N	request_rejected	\N	\N	\N	\N	\N
+ <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}	queued	\N	\N	<ts>	\N	{"Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Accept": "*/*", "Host": "127.0.0.1:38773", "Content-Length": "58"}	\N	\N	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
+ <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"rejected_body_sha256": "cb755fc252d5f15a58e660e781a8099fa5e0f3d84fba9d0f0356f6020a2cdf99", "rejected_body_bytes": 28, "preview": "{\"heartbeat\": {\"status\": 0}}", "preview_truncated": false}	failed	Missing Bearer Token	\N	<ts>	\N	{"Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Accept": "*/*", "Host": "127.0.0.1:38773", "Content-Length": "28"}	\N	0.0	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	<ts>	\N	request_rejected	\N	\N	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	req-0000	{"heartbeat": {"status": 0}, "monitor": {"name": "web-0"}, "msg": "\u00dcn\u00efc\u00f8d\u00e9 \u2713"}	processed	\N	1000	<ts>	create	{"Content-Type": "application/json"}	\N	\N	203.0.113.7	0	\N	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	req-0001	{"heartbeat": {"status": 1}, "monitor": {"name": "web-1"}, "msg": "\u00dcn\u00efc\u00f8d\u00e9 \u2713"}	failed	\N	\N	<ts>	\N	{"Content-Type": "application/json"}	\N	\N	203.0.113.7	0	\N	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	req-0002	{"heartbeat": {"status": 0}, "monitor": {"name": "web-2"}, "msg": "\u00dcn\u00efc\u00f8d\u00e9 \u2713"}	dlq	\N	\N	<ts>	\N	{"Content-Type": "application/json"}	\N	\N	203.0.113.7	0	\N	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
  ⋮
  hookwise:user-sessions:[..] set expiring ["OhC8y2r430-aMBrUptIIh8vPavtwh3oxprczk6MAsCw"]
  hookwise:user-sessions:[..] set expiring ["MWhvYLqcs91atC1oyuaEJ46XxnwGJktwiuxtdjZf5BM"]
  ## queued jobs
- {"args": ["cfg-alpha-0000000000000000000000000000000000000000000000000001", {"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}, "[..]"], "kwargs": {"headers": {"Connection": "close", "Content-Length": "58", "Content-Type": "application/json", "Host": "127.0.0.1:[..]", "User-Agent": "hookwise-harness/1"}, "log_id": "[..]", "source_ip": "127.0.0.1"}, "task": "hookwise.process_webhook"}
+ {"args": ["cfg-alpha-0000000000000000000000000000000000000000000000000001", {"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}, "[..]"], "kwargs": {"headers": {"Accept": "*/*", "Content-Length": "58", "Content-Type": "application/json", "Host": "127.0.0.1:38773", "User-Agent": "hookwise-harness/1"}, "log_id": "[..]", "source_ip": "127.0.0.1"}, "task": "hookwise.process_webhook"}
```

### 279-clone-missing

Arguments: `POST /endpoint/clone/cfg-missing`

at effects, line 47, column 237, char 5034: expected "….1\",\"headers\":{\"⟨H⟩ost\":\"127.0.0.1:", got "….1\",\"headers\":{\"⟨C⟩ontent-Type\":\"ap…"

effects:

```diff
  ⋮
  <uuid>	Charlie SOC	\N	cfg-charlie-0000000000000000000000000000000000000000000000000003	ACME	fernet(https://soc.example.com/hook)	$.score	5.0	\N	\N	True	<ts>	1	\N	hookwise	\N	$.severity	high	
  ## table customer_webhook_delivery
  ## table delivery_outbox
- <uuid>	<uuid>	hookwise.process_webhook	{"config_id":"cfg-alpha-0000000000000000000000000000000000000000000000000001","data":{"heartbeat":{"status":0},"monitor":{"name":"web-1"}},"request_id":"<uuid>","source_ip":"127.0.0.1","headers":{"Host":"127.0.0.1:[..]","Connection":"close","Content-Type":"application/json","User-Agent":"hookwise-harness/1","Content-Length":"58"},"log_id":"<uuid>"}	dispatched	1	\N	<ts>	<ts>
+ <uuid>	<uuid>	hookwise.process_webhook	{"config_id":"cfg-alpha-0000000000000000000000000000000000000000000000000001","data":{"heartbeat":{"status":0},"monitor":{"name":"web-1"}},"request_id":"<uuid>","source_ip":"127.0.0.1","headers":{"Content-Type":"application/json","User-Agent":"hookwise-harness/1","Accept":"*/*","Host":"127.0.0.1:38773","Content-Length":"58"},"log_id":"<uuid>"}	dispatched	1	\N	<ts>	<ts>
  ## table endpoint_tag
  <uuid>	db	<ts>
  <uuid>	newtag	<ts>
  ⋮
  cfg-delta-000000000000000000000000000000000000000000000000000004	Delta archived	fernet(delta-bearer-token-0004)	\N	\N	\N	\N	\N	\N	\N	heartbeat.status	0	1	\N	\N	\N	\N	\N	\N	<ts>	\N	False	False	\N	\N	False	2	\N	False	True	False	OK	\N	\N	\N	\N	False	24	\N	\N	\N	60	True	5	1	300	False	\N	\N	60	\N	False	\N	\N	\N	True	True
  cfg-echo-0000000000000000000000000000000000000000000000000000005	Echo rotate	fernet(zYO5k4z6QX7qvig0rZZFLLSbxCsInqNJ1ogWBGUVR-k)	\N	\N	\N	\N	\N	\N	\N	heartbeat.status	0	1	\N	\N	\N	\N	\N	<ts>	<ts>	\N	False	False	\N	\N	False	0	\N	False	True	False	OK	\N	\N	\N	\N	False	24	\N	\N	<last4-ok>	60	True	5	1	300	False	<ts>	\N	60	\N	False	\N	\N	\N	True	True
  ## table webhook_log
- <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}	queued	\N	\N	<ts>	\N	{"Host": "127.0.0.1:[..]", "Connection": "close", "Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Content-Length": "58"}	\N	\N	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
- <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"rejected_body_sha256": "cb755fc252d5f15a58e660e781a8099fa5e0f3d84fba9d0f0356f6020a2cdf99", "rejected_body_bytes": 28, "preview": "{\"heartbeat\": {\"status\": 0}}", "preview_truncated": false}	failed	Missing Bearer Token	\N	<ts>	\N	{"Host": "127.0.0.1:[..]", "Connection": "close", "Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Content-Length": "28"}	\N	0.0	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	<ts>	\N	request_rejected	\N	\N	\N	\N	\N
+ <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}	queued	\N	\N	<ts>	\N	{"Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Accept": "*/*", "Host": "127.0.0.1:38773", "Content-Length": "58"}	\N	\N	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
+ <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"rejected_body_sha256": "cb755fc252d5f15a58e660e781a8099fa5e0f3d84fba9d0f0356f6020a2cdf99", "rejected_body_bytes": 28, "preview": "{\"heartbeat\": {\"status\": 0}}", "preview_truncated": false}	failed	Missing Bearer Token	\N	<ts>	\N	{"Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Accept": "*/*", "Host": "127.0.0.1:38773", "Content-Length": "28"}	\N	0.0	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	<ts>	\N	request_rejected	\N	\N	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	req-0000	{"heartbeat": {"status": 0}, "monitor": {"name": "web-0"}, "msg": "\u00dcn\u00efc\u00f8d\u00e9 \u2713"}	processed	\N	1000	<ts>	create	{"Content-Type": "application/json"}	\N	\N	203.0.113.7	0	\N	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	req-0001	{"heartbeat": {"status": 1}, "monitor": {"name": "web-1"}, "msg": "\u00dcn\u00efc\u00f8d\u00e9 \u2713"}	failed	\N	\N	<ts>	\N	{"Content-Type": "application/json"}	\N	\N	203.0.113.7	0	\N	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	req-0002	{"heartbeat": {"status": 0}, "monitor": {"name": "web-2"}, "msg": "\u00dcn\u00efc\u00f8d\u00e9 \u2713"}	dlq	\N	\N	<ts>	\N	{"Content-Type": "application/json"}	\N	\N	203.0.113.7	0	\N	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
  ⋮
  hookwise:user-sessions:[..] set expiring ["OhC8y2r430-aMBrUptIIh8vPavtwh3oxprczk6MAsCw"]
  hookwise:user-sessions:[..] set expiring ["MWhvYLqcs91atC1oyuaEJ46XxnwGJktwiuxtdjZf5BM"]
  ## queued jobs
- {"args": ["cfg-alpha-0000000000000000000000000000000000000000000000000001", {"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}, "[..]"], "kwargs": {"headers": {"Connection": "close", "Content-Length": "58", "Content-Type": "application/json", "Host": "127.0.0.1:[..]", "User-Agent": "hookwise-harness/1"}, "log_id": "[..]", "source_ip": "127.0.0.1"}, "task": "hookwise.process_webhook"}
+ {"args": ["cfg-alpha-0000000000000000000000000000000000000000000000000001", {"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}, "[..]"], "kwargs": {"headers": {"Accept": "*/*", "Content-Length": "58", "Content-Type": "application/json", "Host": "127.0.0.1:38773", "User-Agent": "hookwise-harness/1"}, "log_id": "[..]", "source_ip": "127.0.0.1"}, "task": "hookwise.process_webhook"}
```

### 280-bulk-pause

Arguments: `POST /endpoint/bulk/pause`

at effects, line 48, column 237, char 5294: expected "….1\",\"headers\":{\"⟨H⟩ost\":\"127.0.0.1:", got "….1\",\"headers\":{\"⟨C⟩ontent-Type\":\"ap…"

effects:

```diff
  ⋮
  <uuid>	Charlie SOC	\N	cfg-charlie-0000000000000000000000000000000000000000000000000003	ACME	fernet(https://soc.example.com/hook)	$.score	5.0	\N	\N	True	<ts>	1	\N	hookwise	\N	$.severity	high	
  ## table customer_webhook_delivery
  ## table delivery_outbox
- <uuid>	<uuid>	hookwise.process_webhook	{"config_id":"cfg-alpha-0000000000000000000000000000000000000000000000000001","data":{"heartbeat":{"status":0},"monitor":{"name":"web-1"}},"request_id":"<uuid>","source_ip":"127.0.0.1","headers":{"Host":"127.0.0.1:[..]","Connection":"close","Content-Type":"application/json","User-Agent":"hookwise-harness/1","Content-Length":"58"},"log_id":"<uuid>"}	dispatched	1	\N	<ts>	<ts>
+ <uuid>	<uuid>	hookwise.process_webhook	{"config_id":"cfg-alpha-0000000000000000000000000000000000000000000000000001","data":{"heartbeat":{"status":0},"monitor":{"name":"web-1"}},"request_id":"<uuid>","source_ip":"127.0.0.1","headers":{"Content-Type":"application/json","User-Agent":"hookwise-harness/1","Accept":"*/*","Host":"127.0.0.1:38773","Content-Length":"58"},"log_id":"<uuid>"}	dispatched	1	\N	<ts>	<ts>
  ## table endpoint_tag
  <uuid>	db	<ts>
  <uuid>	newtag	<ts>
  ⋮
  cfg-delta-000000000000000000000000000000000000000000000000000004	Delta archived	fernet(delta-bearer-token-0004)	\N	\N	\N	\N	\N	\N	\N	heartbeat.status	0	1	\N	\N	\N	\N	\N	\N	<ts>	\N	False	False	\N	\N	False	2	\N	False	True	False	OK	\N	\N	\N	\N	False	24	\N	\N	\N	60	True	5	1	300	False	\N	\N	60	\N	False	\N	\N	\N	True	True
  cfg-echo-0000000000000000000000000000000000000000000000000000005	Echo rotate	fernet(zYO5k4z6QX7qvig0rZZFLLSbxCsInqNJ1ogWBGUVR-k)	\N	\N	\N	\N	\N	\N	\N	heartbeat.status	0	1	\N	\N	\N	\N	\N	<ts>	<ts>	\N	False	False	\N	\N	False	0	\N	False	True	False	OK	\N	\N	\N	\N	False	24	\N	\N	<last4-ok>	60	True	5	1	300	False	<ts>	\N	60	\N	False	\N	\N	\N	True	True
  ## table webhook_log
- <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}	queued	\N	\N	<ts>	\N	{"Host": "127.0.0.1:[..]", "Connection": "close", "Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Content-Length": "58"}	\N	\N	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
- <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"rejected_body_sha256": "cb755fc252d5f15a58e660e781a8099fa5e0f3d84fba9d0f0356f6020a2cdf99", "rejected_body_bytes": 28, "preview": "{\"heartbeat\": {\"status\": 0}}", "preview_truncated": false}	failed	Missing Bearer Token	\N	<ts>	\N	{"Host": "127.0.0.1:[..]", "Connection": "close", "Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Content-Length": "28"}	\N	0.0	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	<ts>	\N	request_rejected	\N	\N	\N	\N	\N
+ <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}	queued	\N	\N	<ts>	\N	{"Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Accept": "*/*", "Host": "127.0.0.1:38773", "Content-Length": "58"}	\N	\N	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
+ <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"rejected_body_sha256": "cb755fc252d5f15a58e660e781a8099fa5e0f3d84fba9d0f0356f6020a2cdf99", "rejected_body_bytes": 28, "preview": "{\"heartbeat\": {\"status\": 0}}", "preview_truncated": false}	failed	Missing Bearer Token	\N	<ts>	\N	{"Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Accept": "*/*", "Host": "127.0.0.1:38773", "Content-Length": "28"}	\N	0.0	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	<ts>	\N	request_rejected	\N	\N	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	req-0000	{"heartbeat": {"status": 0}, "monitor": {"name": "web-0"}, "msg": "\u00dcn\u00efc\u00f8d\u00e9 \u2713"}	processed	\N	1000	<ts>	create	{"Content-Type": "application/json"}	\N	\N	203.0.113.7	0	\N	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	req-0001	{"heartbeat": {"status": 1}, "monitor": {"name": "web-1"}, "msg": "\u00dcn\u00efc\u00f8d\u00e9 \u2713"}	failed	\N	\N	<ts>	\N	{"Content-Type": "application/json"}	\N	\N	203.0.113.7	0	\N	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	req-0002	{"heartbeat": {"status": 0}, "monitor": {"name": "web-2"}, "msg": "\u00dcn\u00efc\u00f8d\u00e9 \u2713"}	dlq	\N	\N	<ts>	\N	{"Content-Type": "application/json"}	\N	\N	203.0.113.7	0	\N	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
  ⋮
  hookwise:user-sessions:[..] set expiring ["OhC8y2r430-aMBrUptIIh8vPavtwh3oxprczk6MAsCw"]
  hookwise:user-sessions:[..] set expiring ["MWhvYLqcs91atC1oyuaEJ46XxnwGJktwiuxtdjZf5BM"]
  ## queued jobs
- {"args": ["cfg-alpha-0000000000000000000000000000000000000000000000000001", {"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}, "[..]"], "kwargs": {"headers": {"Connection": "close", "Content-Length": "58", "Content-Type": "application/json", "Host": "127.0.0.1:[..]", "User-Agent": "hookwise-harness/1"}, "log_id": "[..]", "source_ip": "127.0.0.1"}, "task": "hookwise.process_webhook"}
+ {"args": ["cfg-alpha-0000000000000000000000000000000000000000000000000001", {"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}, "[..]"], "kwargs": {"headers": {"Accept": "*/*", "Content-Length": "58", "Content-Type": "application/json", "Host": "127.0.0.1:38773", "User-Agent": "hookwise-harness/1"}, "log_id": "[..]", "source_ip": "127.0.0.1"}, "task": "hookwise.process_webhook"}
```

### 281-bulk-resume

Arguments: `POST /endpoint/bulk/resume`

at effects, line 49, column 237, char 5480: expected "….1\",\"headers\":{\"⟨H⟩ost\":\"127.0.0.1:", got "….1\",\"headers\":{\"⟨C⟩ontent-Type\":\"ap…"

effects:

```diff
  ⋮
  <uuid>	Charlie SOC	\N	cfg-charlie-0000000000000000000000000000000000000000000000000003	ACME	fernet(https://soc.example.com/hook)	$.score	5.0	\N	\N	True	<ts>	1	\N	hookwise	\N	$.severity	high	
  ## table customer_webhook_delivery
  ## table delivery_outbox
- <uuid>	<uuid>	hookwise.process_webhook	{"config_id":"cfg-alpha-0000000000000000000000000000000000000000000000000001","data":{"heartbeat":{"status":0},"monitor":{"name":"web-1"}},"request_id":"<uuid>","source_ip":"127.0.0.1","headers":{"Host":"127.0.0.1:[..]","Connection":"close","Content-Type":"application/json","User-Agent":"hookwise-harness/1","Content-Length":"58"},"log_id":"<uuid>"}	dispatched	1	\N	<ts>	<ts>
+ <uuid>	<uuid>	hookwise.process_webhook	{"config_id":"cfg-alpha-0000000000000000000000000000000000000000000000000001","data":{"heartbeat":{"status":0},"monitor":{"name":"web-1"}},"request_id":"<uuid>","source_ip":"127.0.0.1","headers":{"Content-Type":"application/json","User-Agent":"hookwise-harness/1","Accept":"*/*","Host":"127.0.0.1:38773","Content-Length":"58"},"log_id":"<uuid>"}	dispatched	1	\N	<ts>	<ts>
  ## table endpoint_tag
  <uuid>	db	<ts>
  <uuid>	newtag	<ts>
  ⋮
  cfg-delta-000000000000000000000000000000000000000000000000000004	Delta archived	fernet(delta-bearer-token-0004)	\N	\N	\N	\N	\N	\N	\N	heartbeat.status	0	1	\N	\N	\N	\N	\N	\N	<ts>	\N	False	False	\N	\N	False	2	\N	False	True	False	OK	\N	\N	\N	\N	False	24	\N	\N	\N	60	True	5	1	300	False	\N	\N	60	\N	False	\N	\N	\N	True	True
  cfg-echo-0000000000000000000000000000000000000000000000000000005	Echo rotate	fernet(zYO5k4z6QX7qvig0rZZFLLSbxCsInqNJ1ogWBGUVR-k)	\N	\N	\N	\N	\N	\N	\N	heartbeat.status	0	1	\N	\N	\N	\N	\N	<ts>	<ts>	\N	False	False	\N	\N	False	0	\N	False	True	False	OK	\N	\N	\N	\N	False	24	\N	\N	<last4-ok>	60	True	5	1	300	False	<ts>	\N	60	\N	False	\N	\N	\N	True	True
  ## table webhook_log
- <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}	queued	\N	\N	<ts>	\N	{"Host": "127.0.0.1:[..]", "Connection": "close", "Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Content-Length": "58"}	\N	\N	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
- <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"rejected_body_sha256": "cb755fc252d5f15a58e660e781a8099fa5e0f3d84fba9d0f0356f6020a2cdf99", "rejected_body_bytes": 28, "preview": "{\"heartbeat\": {\"status\": 0}}", "preview_truncated": false}	failed	Missing Bearer Token	\N	<ts>	\N	{"Host": "127.0.0.1:[..]", "Connection": "close", "Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Content-Length": "28"}	\N	0.0	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	<ts>	\N	request_rejected	\N	\N	\N	\N	\N
+ <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}	queued	\N	\N	<ts>	\N	{"Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Accept": "*/*", "Host": "127.0.0.1:38773", "Content-Length": "58"}	\N	\N	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
+ <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"rejected_body_sha256": "cb755fc252d5f15a58e660e781a8099fa5e0f3d84fba9d0f0356f6020a2cdf99", "rejected_body_bytes": 28, "preview": "{\"heartbeat\": {\"status\": 0}}", "preview_truncated": false}	failed	Missing Bearer Token	\N	<ts>	\N	{"Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Accept": "*/*", "Host": "127.0.0.1:38773", "Content-Length": "28"}	\N	0.0	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	<ts>	\N	request_rejected	\N	\N	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	req-0000	{"heartbeat": {"status": 0}, "monitor": {"name": "web-0"}, "msg": "\u00dcn\u00efc\u00f8d\u00e9 \u2713"}	processed	\N	1000	<ts>	create	{"Content-Type": "application/json"}	\N	\N	203.0.113.7	0	\N	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	req-0001	{"heartbeat": {"status": 1}, "monitor": {"name": "web-1"}, "msg": "\u00dcn\u00efc\u00f8d\u00e9 \u2713"}	failed	\N	\N	<ts>	\N	{"Content-Type": "application/json"}	\N	\N	203.0.113.7	0	\N	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	req-0002	{"heartbeat": {"status": 0}, "monitor": {"name": "web-2"}, "msg": "\u00dcn\u00efc\u00f8d\u00e9 \u2713"}	dlq	\N	\N	<ts>	\N	{"Content-Type": "application/json"}	\N	\N	203.0.113.7	0	\N	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
  ⋮
  hookwise:user-sessions:[..] set expiring ["OhC8y2r430-aMBrUptIIh8vPavtwh3oxprczk6MAsCw"]
  hookwise:user-sessions:[..] set expiring ["MWhvYLqcs91atC1oyuaEJ46XxnwGJktwiuxtdjZf5BM"]
  ## queued jobs
- {"args": ["cfg-alpha-0000000000000000000000000000000000000000000000000001", {"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}, "[..]"], "kwargs": {"headers": {"Connection": "close", "Content-Length": "58", "Content-Type": "application/json", "Host": "127.0.0.1:[..]", "User-Agent": "hookwise-harness/1"}, "log_id": "[..]", "source_ip": "127.0.0.1"}, "task": "hookwise.process_webhook"}
+ {"args": ["cfg-alpha-0000000000000000000000000000000000000000000000000001", {"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}, "[..]"], "kwargs": {"headers": {"Accept": "*/*", "Content-Length": "58", "Content-Type": "application/json", "Host": "127.0.0.1:38773", "User-Agent": "hookwise-harness/1"}, "log_id": "[..]", "source_ip": "127.0.0.1"}, "task": "hookwise.process_webhook"}
```

### 282-bulk-update

Arguments: `POST /endpoint/bulk/update`

at effects, line 50, column 237, char 5551: expected "….1\",\"headers\":{\"⟨H⟩ost\":\"127.0.0.1:", got "….1\",\"headers\":{\"⟨C⟩ontent-Type\":\"ap…"

effects:

```diff
  ⋮
  <uuid>	Charlie SOC	\N	cfg-charlie-0000000000000000000000000000000000000000000000000003	ACME	fernet(https://soc.example.com/hook)	$.score	5.0	\N	\N	True	<ts>	1	\N	hookwise	\N	$.severity	high	
  ## table customer_webhook_delivery
  ## table delivery_outbox
- <uuid>	<uuid>	hookwise.process_webhook	{"config_id":"cfg-alpha-0000000000000000000000000000000000000000000000000001","data":{"heartbeat":{"status":0},"monitor":{"name":"web-1"}},"request_id":"<uuid>","source_ip":"127.0.0.1","headers":{"Host":"127.0.0.1:[..]","Connection":"close","Content-Type":"application/json","User-Agent":"hookwise-harness/1","Content-Length":"58"},"log_id":"<uuid>"}	dispatched	1	\N	<ts>	<ts>
+ <uuid>	<uuid>	hookwise.process_webhook	{"config_id":"cfg-alpha-0000000000000000000000000000000000000000000000000001","data":{"heartbeat":{"status":0},"monitor":{"name":"web-1"}},"request_id":"<uuid>","source_ip":"127.0.0.1","headers":{"Content-Type":"application/json","User-Agent":"hookwise-harness/1","Accept":"*/*","Host":"127.0.0.1:38773","Content-Length":"58"},"log_id":"<uuid>"}	dispatched	1	\N	<ts>	<ts>
  ## table endpoint_tag
  <uuid>	db	<ts>
  <uuid>	newtag	<ts>
  ⋮
  cfg-delta-000000000000000000000000000000000000000000000000000004	Delta archived	fernet(delta-bearer-token-0004)	\N	Bulk board	\N	\N	\N	\N	\N	heartbeat.status	0	1	\N	\N	\N	\N	\N	\N	<ts>	\N	False	False	\N	\N	False	2	\N	False	True	False	OK	\N	\N	\N	\N	False	24	\N	\N	\N	60	True	5	1	300	False	\N	\N	60	\N	False	\N	\N	\N	True	True
  cfg-echo-0000000000000000000000000000000000000000000000000000005	Echo rotate	fernet(zYO5k4z6QX7qvig0rZZFLLSbxCsInqNJ1ogWBGUVR-k)	\N	Bulk board	\N	\N	\N	\N	\N	heartbeat.status	0	1	\N	\N	\N	\N	\N	<ts>	<ts>	\N	False	False	\N	\N	False	0	\N	False	True	False	OK	\N	\N	\N	\N	False	24	\N	\N	<last4-ok>	60	True	5	1	300	False	<ts>	\N	60	\N	False	\N	\N	\N	True	True
  ## table webhook_log
- <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}	queued	\N	\N	<ts>	\N	{"Host": "127.0.0.1:[..]", "Connection": "close", "Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Content-Length": "58"}	\N	\N	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
- <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"rejected_body_sha256": "cb755fc252d5f15a58e660e781a8099fa5e0f3d84fba9d0f0356f6020a2cdf99", "rejected_body_bytes": 28, "preview": "{\"heartbeat\": {\"status\": 0}}", "preview_truncated": false}	failed	Missing Bearer Token	\N	<ts>	\N	{"Host": "127.0.0.1:[..]", "Connection": "close", "Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Content-Length": "28"}	\N	0.0	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	<ts>	\N	request_rejected	\N	\N	\N	\N	\N
+ <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}	queued	\N	\N	<ts>	\N	{"Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Accept": "*/*", "Host": "127.0.0.1:38773", "Content-Length": "58"}	\N	\N	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
+ <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"rejected_body_sha256": "cb755fc252d5f15a58e660e781a8099fa5e0f3d84fba9d0f0356f6020a2cdf99", "rejected_body_bytes": 28, "preview": "{\"heartbeat\": {\"status\": 0}}", "preview_truncated": false}	failed	Missing Bearer Token	\N	<ts>	\N	{"Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Accept": "*/*", "Host": "127.0.0.1:38773", "Content-Length": "28"}	\N	0.0	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	<ts>	\N	request_rejected	\N	\N	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	req-0000	{"heartbeat": {"status": 0}, "monitor": {"name": "web-0"}, "msg": "\u00dcn\u00efc\u00f8d\u00e9 \u2713"}	processed	\N	1000	<ts>	create	{"Content-Type": "application/json"}	\N	\N	203.0.113.7	0	\N	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	req-0001	{"heartbeat": {"status": 1}, "monitor": {"name": "web-1"}, "msg": "\u00dcn\u00efc\u00f8d\u00e9 \u2713"}	failed	\N	\N	<ts>	\N	{"Content-Type": "application/json"}	\N	\N	203.0.113.7	0	\N	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	req-0002	{"heartbeat": {"status": 0}, "monitor": {"name": "web-2"}, "msg": "\u00dcn\u00efc\u00f8d\u00e9 \u2713"}	dlq	\N	\N	<ts>	\N	{"Content-Type": "application/json"}	\N	\N	203.0.113.7	0	\N	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
  ⋮
  hookwise:user-sessions:[..] set expiring ["OhC8y2r430-aMBrUptIIh8vPavtwh3oxprczk6MAsCw"]
  hookwise:user-sessions:[..] set expiring ["MWhvYLqcs91atC1oyuaEJ46XxnwGJktwiuxtdjZf5BM"]
  ## queued jobs
- {"args": ["cfg-alpha-0000000000000000000000000000000000000000000000000001", {"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}, "[..]"], "kwargs": {"headers": {"Connection": "close", "Content-Length": "58", "Content-Type": "application/json", "Host": "127.0.0.1:[..]", "User-Agent": "hookwise-harness/1"}, "log_id": "[..]", "source_ip": "127.0.0.1"}, "task": "hookwise.process_webhook"}
+ {"args": ["cfg-alpha-0000000000000000000000000000000000000000000000000001", {"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}, "[..]"], "kwargs": {"headers": {"Accept": "*/*", "Content-Length": "58", "Content-Type": "application/json", "Host": "127.0.0.1:38773", "User-Agent": "hookwise-harness/1"}, "log_id": "[..]", "source_ip": "127.0.0.1"}, "task": "hookwise.process_webhook"}
```

### 283-bulk-update-null

Arguments: `POST /endpoint/bulk/update`

at effects, line 51, column 237, char 5617: expected "….1\",\"headers\":{\"⟨H⟩ost\":\"127.0.0.1:", got "….1\",\"headers\":{\"⟨C⟩ontent-Type\":\"ap…"

effects:

```diff
  ⋮
  <uuid>	Charlie SOC	\N	cfg-charlie-0000000000000000000000000000000000000000000000000003	ACME	fernet(https://soc.example.com/hook)	$.score	5.0	\N	\N	True	<ts>	1	\N	hookwise	\N	$.severity	high	
  ## table customer_webhook_delivery
  ## table delivery_outbox
- <uuid>	<uuid>	hookwise.process_webhook	{"config_id":"cfg-alpha-0000000000000000000000000000000000000000000000000001","data":{"heartbeat":{"status":0},"monitor":{"name":"web-1"}},"request_id":"<uuid>","source_ip":"127.0.0.1","headers":{"Host":"127.0.0.1:[..]","Connection":"close","Content-Type":"application/json","User-Agent":"hookwise-harness/1","Content-Length":"58"},"log_id":"<uuid>"}	dispatched	1	\N	<ts>	<ts>
+ <uuid>	<uuid>	hookwise.process_webhook	{"config_id":"cfg-alpha-0000000000000000000000000000000000000000000000000001","data":{"heartbeat":{"status":0},"monitor":{"name":"web-1"}},"request_id":"<uuid>","source_ip":"127.0.0.1","headers":{"Content-Type":"application/json","User-Agent":"hookwise-harness/1","Accept":"*/*","Host":"127.0.0.1:38773","Content-Length":"58"},"log_id":"<uuid>"}	dispatched	1	\N	<ts>	<ts>
  ## table endpoint_tag
  <uuid>	db	<ts>
  <uuid>	newtag	<ts>
  ⋮
  cfg-delta-000000000000000000000000000000000000000000000000000004	Delta archived	fernet(delta-bearer-token-0004)	\N	Bulk board	\N	\N	\N	\N	\N	heartbeat.status	0	1	\N	\N	\N	\N	\N	\N	<ts>	\N	False	False	\N	\N	False	2	\N	False	True	False	OK	\N	\N	\N	\N	False	24	\N	\N	\N	60	True	5	1	300	False	\N	\N	60	\N	False	\N	\N	\N	True	True
  cfg-echo-0000000000000000000000000000000000000000000000000000005	Echo rotate	fernet(zYO5k4z6QX7qvig0rZZFLLSbxCsInqNJ1ogWBGUVR-k)	\N	Bulk board	\N	\N	\N	\N	\N	heartbeat.status	0	1	\N	\N	\N	\N	\N	<ts>	<ts>	\N	False	False	\N	\N	False	0	\N	False	True	False	OK	\N	\N	\N	\N	False	24	\N	\N	<last4-ok>	60	True	5	1	300	False	<ts>	\N	60	\N	False	\N	\N	\N	True	True
  ## table webhook_log
- <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}	queued	\N	\N	<ts>	\N	{"Host": "127.0.0.1:[..]", "Connection": "close", "Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Content-Length": "58"}	\N	\N	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
- <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"rejected_body_sha256": "cb755fc252d5f15a58e660e781a8099fa5e0f3d84fba9d0f0356f6020a2cdf99", "rejected_body_bytes": 28, "preview": "{\"heartbeat\": {\"status\": 0}}", "preview_truncated": false}	failed	Missing Bearer Token	\N	<ts>	\N	{"Host": "127.0.0.1:[..]", "Connection": "close", "Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Content-Length": "28"}	\N	0.0	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	<ts>	\N	request_rejected	\N	\N	\N	\N	\N
+ <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}	queued	\N	\N	<ts>	\N	{"Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Accept": "*/*", "Host": "127.0.0.1:38773", "Content-Length": "58"}	\N	\N	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
+ <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"rejected_body_sha256": "cb755fc252d5f15a58e660e781a8099fa5e0f3d84fba9d0f0356f6020a2cdf99", "rejected_body_bytes": 28, "preview": "{\"heartbeat\": {\"status\": 0}}", "preview_truncated": false}	failed	Missing Bearer Token	\N	<ts>	\N	{"Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Accept": "*/*", "Host": "127.0.0.1:38773", "Content-Length": "28"}	\N	0.0	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	<ts>	\N	request_rejected	\N	\N	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	req-0000	{"heartbeat": {"status": 0}, "monitor": {"name": "web-0"}, "msg": "\u00dcn\u00efc\u00f8d\u00e9 \u2713"}	processed	\N	1000	<ts>	create	{"Content-Type": "application/json"}	\N	\N	203.0.113.7	0	\N	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	req-0001	{"heartbeat": {"status": 1}, "monitor": {"name": "web-1"}, "msg": "\u00dcn\u00efc\u00f8d\u00e9 \u2713"}	failed	\N	\N	<ts>	\N	{"Content-Type": "application/json"}	\N	\N	203.0.113.7	0	\N	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	req-0002	{"heartbeat": {"status": 0}, "monitor": {"name": "web-2"}, "msg": "\u00dcn\u00efc\u00f8d\u00e9 \u2713"}	dlq	\N	\N	<ts>	\N	{"Content-Type": "application/json"}	\N	\N	203.0.113.7	0	\N	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
  ⋮
  hookwise:user-sessions:[..] set expiring ["OhC8y2r430-aMBrUptIIh8vPavtwh3oxprczk6MAsCw"]
  hookwise:user-sessions:[..] set expiring ["MWhvYLqcs91atC1oyuaEJ46XxnwGJktwiuxtdjZf5BM"]
  ## queued jobs
- {"args": ["cfg-alpha-0000000000000000000000000000000000000000000000000001", {"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}, "[..]"], "kwargs": {"headers": {"Connection": "close", "Content-Length": "58", "Content-Type": "application/json", "Host": "127.0.0.1:[..]", "User-Agent": "hookwise-harness/1"}, "log_id": "[..]", "source_ip": "127.0.0.1"}, "task": "hookwise.process_webhook"}
+ {"args": ["cfg-alpha-0000000000000000000000000000000000000000000000000001", {"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}, "[..]"], "kwargs": {"headers": {"Accept": "*/*", "Content-Length": "58", "Content-Type": "application/json", "Host": "127.0.0.1:38773", "User-Agent": "hookwise-harness/1"}, "log_id": "[..]", "source_ip": "127.0.0.1"}, "task": "hookwise.process_webhook"}
```

### 284-bulk-update-bad-field

Arguments: `POST /endpoint/bulk/update`

at effects, line 51, column 237, char 5617: expected "….1\",\"headers\":{\"⟨H⟩ost\":\"127.0.0.1:", got "….1\",\"headers\":{\"⟨C⟩ontent-Type\":\"ap…"

effects:

```diff
  ⋮
  <uuid>	Charlie SOC	\N	cfg-charlie-0000000000000000000000000000000000000000000000000003	ACME	fernet(https://soc.example.com/hook)	$.score	5.0	\N	\N	True	<ts>	1	\N	hookwise	\N	$.severity	high	
  ## table customer_webhook_delivery
  ## table delivery_outbox
- <uuid>	<uuid>	hookwise.process_webhook	{"config_id":"cfg-alpha-0000000000000000000000000000000000000000000000000001","data":{"heartbeat":{"status":0},"monitor":{"name":"web-1"}},"request_id":"<uuid>","source_ip":"127.0.0.1","headers":{"Host":"127.0.0.1:[..]","Connection":"close","Content-Type":"application/json","User-Agent":"hookwise-harness/1","Content-Length":"58"},"log_id":"<uuid>"}	dispatched	1	\N	<ts>	<ts>
+ <uuid>	<uuid>	hookwise.process_webhook	{"config_id":"cfg-alpha-0000000000000000000000000000000000000000000000000001","data":{"heartbeat":{"status":0},"monitor":{"name":"web-1"}},"request_id":"<uuid>","source_ip":"127.0.0.1","headers":{"Content-Type":"application/json","User-Agent":"hookwise-harness/1","Accept":"*/*","Host":"127.0.0.1:38773","Content-Length":"58"},"log_id":"<uuid>"}	dispatched	1	\N	<ts>	<ts>
  ## table endpoint_tag
  <uuid>	db	<ts>
  <uuid>	newtag	<ts>
  ⋮
  cfg-delta-000000000000000000000000000000000000000000000000000004	Delta archived	fernet(delta-bearer-token-0004)	\N	Bulk board	\N	\N	\N	\N	\N	heartbeat.status	0	1	\N	\N	\N	\N	\N	\N	<ts>	\N	False	False	\N	\N	False	2	\N	False	True	False	OK	\N	\N	\N	\N	False	24	\N	\N	\N	60	True	5	1	300	False	\N	\N	60	\N	False	\N	\N	\N	True	True
  cfg-echo-0000000000000000000000000000000000000000000000000000005	Echo rotate	fernet(zYO5k4z6QX7qvig0rZZFLLSbxCsInqNJ1ogWBGUVR-k)	\N	Bulk board	\N	\N	\N	\N	\N	heartbeat.status	0	1	\N	\N	\N	\N	\N	<ts>	<ts>	\N	False	False	\N	\N	False	0	\N	False	True	False	OK	\N	\N	\N	\N	False	24	\N	\N	<last4-ok>	60	True	5	1	300	False	<ts>	\N	60	\N	False	\N	\N	\N	True	True
  ## table webhook_log
- <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}	queued	\N	\N	<ts>	\N	{"Host": "127.0.0.1:[..]", "Connection": "close", "Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Content-Length": "58"}	\N	\N	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
- <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"rejected_body_sha256": "cb755fc252d5f15a58e660e781a8099fa5e0f3d84fba9d0f0356f6020a2cdf99", "rejected_body_bytes": 28, "preview": "{\"heartbeat\": {\"status\": 0}}", "preview_truncated": false}	failed	Missing Bearer Token	\N	<ts>	\N	{"Host": "127.0.0.1:[..]", "Connection": "close", "Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Content-Length": "28"}	\N	0.0	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	<ts>	\N	request_rejected	\N	\N	\N	\N	\N
+ <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}	queued	\N	\N	<ts>	\N	{"Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Accept": "*/*", "Host": "127.0.0.1:38773", "Content-Length": "58"}	\N	\N	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
+ <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"rejected_body_sha256": "cb755fc252d5f15a58e660e781a8099fa5e0f3d84fba9d0f0356f6020a2cdf99", "rejected_body_bytes": 28, "preview": "{\"heartbeat\": {\"status\": 0}}", "preview_truncated": false}	failed	Missing Bearer Token	\N	<ts>	\N	{"Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Accept": "*/*", "Host": "127.0.0.1:38773", "Content-Length": "28"}	\N	0.0	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	<ts>	\N	request_rejected	\N	\N	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	req-0000	{"heartbeat": {"status": 0}, "monitor": {"name": "web-0"}, "msg": "\u00dcn\u00efc\u00f8d\u00e9 \u2713"}	processed	\N	1000	<ts>	create	{"Content-Type": "application/json"}	\N	\N	203.0.113.7	0	\N	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	req-0001	{"heartbeat": {"status": 1}, "monitor": {"name": "web-1"}, "msg": "\u00dcn\u00efc\u00f8d\u00e9 \u2713"}	failed	\N	\N	<ts>	\N	{"Content-Type": "application/json"}	\N	\N	203.0.113.7	0	\N	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	req-0002	{"heartbeat": {"status": 0}, "monitor": {"name": "web-2"}, "msg": "\u00dcn\u00efc\u00f8d\u00e9 \u2713"}	dlq	\N	\N	<ts>	\N	{"Content-Type": "application/json"}	\N	\N	203.0.113.7	0	\N	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
  ⋮
  hookwise:user-sessions:[..] set expiring ["OhC8y2r430-aMBrUptIIh8vPavtwh3oxprczk6MAsCw"]
  hookwise:user-sessions:[..] set expiring ["MWhvYLqcs91atC1oyuaEJ46XxnwGJktwiuxtdjZf5BM"]
  ## queued jobs
- {"args": ["cfg-alpha-0000000000000000000000000000000000000000000000000001", {"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}, "[..]"], "kwargs": {"headers": {"Connection": "close", "Content-Length": "58", "Content-Type": "application/json", "Host": "127.0.0.1:[..]", "User-Agent": "hookwise-harness/1"}, "log_id": "[..]", "source_ip": "127.0.0.1"}, "task": "hookwise.process_webhook"}
+ {"args": ["cfg-alpha-0000000000000000000000000000000000000000000000000001", {"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}, "[..]"], "kwargs": {"headers": {"Accept": "*/*", "Content-Length": "58", "Content-Type": "application/json", "Host": "127.0.0.1:38773", "User-Agent": "hookwise-harness/1"}, "log_id": "[..]", "source_ip": "127.0.0.1"}, "task": "hookwise.process_webhook"}
```

### 285-bulk-update-bad-value

Arguments: `POST /endpoint/bulk/update`

at effects, line 51, column 237, char 5617: expected "….1\",\"headers\":{\"⟨H⟩ost\":\"127.0.0.1:", got "….1\",\"headers\":{\"⟨C⟩ontent-Type\":\"ap…"

effects:

```diff
  ⋮
  <uuid>	Charlie SOC	\N	cfg-charlie-0000000000000000000000000000000000000000000000000003	ACME	fernet(https://soc.example.com/hook)	$.score	5.0	\N	\N	True	<ts>	1	\N	hookwise	\N	$.severity	high	
  ## table customer_webhook_delivery
  ## table delivery_outbox
- <uuid>	<uuid>	hookwise.process_webhook	{"config_id":"cfg-alpha-0000000000000000000000000000000000000000000000000001","data":{"heartbeat":{"status":0},"monitor":{"name":"web-1"}},"request_id":"<uuid>","source_ip":"127.0.0.1","headers":{"Host":"127.0.0.1:[..]","Connection":"close","Content-Type":"application/json","User-Agent":"hookwise-harness/1","Content-Length":"58"},"log_id":"<uuid>"}	dispatched	1	\N	<ts>	<ts>
+ <uuid>	<uuid>	hookwise.process_webhook	{"config_id":"cfg-alpha-0000000000000000000000000000000000000000000000000001","data":{"heartbeat":{"status":0},"monitor":{"name":"web-1"}},"request_id":"<uuid>","source_ip":"127.0.0.1","headers":{"Content-Type":"application/json","User-Agent":"hookwise-harness/1","Accept":"*/*","Host":"127.0.0.1:38773","Content-Length":"58"},"log_id":"<uuid>"}	dispatched	1	\N	<ts>	<ts>
  ## table endpoint_tag
  <uuid>	db	<ts>
  <uuid>	newtag	<ts>
  ⋮
  cfg-delta-000000000000000000000000000000000000000000000000000004	Delta archived	fernet(delta-bearer-token-0004)	\N	Bulk board	\N	\N	\N	\N	\N	heartbeat.status	0	1	\N	\N	\N	\N	\N	\N	<ts>	\N	False	False	\N	\N	False	2	\N	False	True	False	OK	\N	\N	\N	\N	False	24	\N	\N	\N	60	True	5	1	300	False	\N	\N	60	\N	False	\N	\N	\N	True	True
  cfg-echo-0000000000000000000000000000000000000000000000000000005	Echo rotate	fernet(zYO5k4z6QX7qvig0rZZFLLSbxCsInqNJ1ogWBGUVR-k)	\N	Bulk board	\N	\N	\N	\N	\N	heartbeat.status	0	1	\N	\N	\N	\N	\N	<ts>	<ts>	\N	False	False	\N	\N	False	0	\N	False	True	False	OK	\N	\N	\N	\N	False	24	\N	\N	<last4-ok>	60	True	5	1	300	False	<ts>	\N	60	\N	False	\N	\N	\N	True	True
  ## table webhook_log
- <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}	queued	\N	\N	<ts>	\N	{"Host": "127.0.0.1:[..]", "Connection": "close", "Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Content-Length": "58"}	\N	\N	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
- <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"rejected_body_sha256": "cb755fc252d5f15a58e660e781a8099fa5e0f3d84fba9d0f0356f6020a2cdf99", "rejected_body_bytes": 28, "preview": "{\"heartbeat\": {\"status\": 0}}", "preview_truncated": false}	failed	Missing Bearer Token	\N	<ts>	\N	{"Host": "127.0.0.1:[..]", "Connection": "close", "Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Content-Length": "28"}	\N	0.0	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	<ts>	\N	request_rejected	\N	\N	\N	\N	\N
+ <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}	queued	\N	\N	<ts>	\N	{"Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Accept": "*/*", "Host": "127.0.0.1:38773", "Content-Length": "58"}	\N	\N	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
+ <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"rejected_body_sha256": "cb755fc252d5f15a58e660e781a8099fa5e0f3d84fba9d0f0356f6020a2cdf99", "rejected_body_bytes": 28, "preview": "{\"heartbeat\": {\"status\": 0}}", "preview_truncated": false}	failed	Missing Bearer Token	\N	<ts>	\N	{"Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Accept": "*/*", "Host": "127.0.0.1:38773", "Content-Length": "28"}	\N	0.0	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	<ts>	\N	request_rejected	\N	\N	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	req-0000	{"heartbeat": {"status": 0}, "monitor": {"name": "web-0"}, "msg": "\u00dcn\u00efc\u00f8d\u00e9 \u2713"}	processed	\N	1000	<ts>	create	{"Content-Type": "application/json"}	\N	\N	203.0.113.7	0	\N	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	req-0001	{"heartbeat": {"status": 1}, "monitor": {"name": "web-1"}, "msg": "\u00dcn\u00efc\u00f8d\u00e9 \u2713"}	failed	\N	\N	<ts>	\N	{"Content-Type": "application/json"}	\N	\N	203.0.113.7	0	\N	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	req-0002	{"heartbeat": {"status": 0}, "monitor": {"name": "web-2"}, "msg": "\u00dcn\u00efc\u00f8d\u00e9 \u2713"}	dlq	\N	\N	<ts>	\N	{"Content-Type": "application/json"}	\N	\N	203.0.113.7	0	\N	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
  ⋮
  hookwise:user-sessions:[..] set expiring ["OhC8y2r430-aMBrUptIIh8vPavtwh3oxprczk6MAsCw"]
  hookwise:user-sessions:[..] set expiring ["MWhvYLqcs91atC1oyuaEJ46XxnwGJktwiuxtdjZf5BM"]
  ## queued jobs
- {"args": ["cfg-alpha-0000000000000000000000000000000000000000000000000001", {"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}, "[..]"], "kwargs": {"headers": {"Connection": "close", "Content-Length": "58", "Content-Type": "application/json", "Host": "127.0.0.1:[..]", "User-Agent": "hookwise-harness/1"}, "log_id": "[..]", "source_ip": "127.0.0.1"}, "task": "hookwise.process_webhook"}
+ {"args": ["cfg-alpha-0000000000000000000000000000000000000000000000000001", {"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}, "[..]"], "kwargs": {"headers": {"Accept": "*/*", "Content-Length": "58", "Content-Type": "application/json", "Host": "127.0.0.1:38773", "User-Agent": "hookwise-harness/1"}, "log_id": "[..]", "source_ip": "127.0.0.1"}, "task": "hookwise.process_webhook"}
```

### 286-bulk-update-no-ids

Arguments: `POST /endpoint/bulk/update`

at effects, line 51, column 237, char 5617: expected "….1\",\"headers\":{\"⟨H⟩ost\":\"127.0.0.1:", got "….1\",\"headers\":{\"⟨C⟩ontent-Type\":\"ap…"

effects:

```diff
  ⋮
  <uuid>	Charlie SOC	\N	cfg-charlie-0000000000000000000000000000000000000000000000000003	ACME	fernet(https://soc.example.com/hook)	$.score	5.0	\N	\N	True	<ts>	1	\N	hookwise	\N	$.severity	high	
  ## table customer_webhook_delivery
  ## table delivery_outbox
- <uuid>	<uuid>	hookwise.process_webhook	{"config_id":"cfg-alpha-0000000000000000000000000000000000000000000000000001","data":{"heartbeat":{"status":0},"monitor":{"name":"web-1"}},"request_id":"<uuid>","source_ip":"127.0.0.1","headers":{"Host":"127.0.0.1:[..]","Connection":"close","Content-Type":"application/json","User-Agent":"hookwise-harness/1","Content-Length":"58"},"log_id":"<uuid>"}	dispatched	1	\N	<ts>	<ts>
+ <uuid>	<uuid>	hookwise.process_webhook	{"config_id":"cfg-alpha-0000000000000000000000000000000000000000000000000001","data":{"heartbeat":{"status":0},"monitor":{"name":"web-1"}},"request_id":"<uuid>","source_ip":"127.0.0.1","headers":{"Content-Type":"application/json","User-Agent":"hookwise-harness/1","Accept":"*/*","Host":"127.0.0.1:38773","Content-Length":"58"},"log_id":"<uuid>"}	dispatched	1	\N	<ts>	<ts>
  ## table endpoint_tag
  <uuid>	db	<ts>
  <uuid>	newtag	<ts>
  ⋮
  cfg-delta-000000000000000000000000000000000000000000000000000004	Delta archived	fernet(delta-bearer-token-0004)	\N	Bulk board	\N	\N	\N	\N	\N	heartbeat.status	0	1	\N	\N	\N	\N	\N	\N	<ts>	\N	False	False	\N	\N	False	2	\N	False	True	False	OK	\N	\N	\N	\N	False	24	\N	\N	\N	60	True	5	1	300	False	\N	\N	60	\N	False	\N	\N	\N	True	True
  cfg-echo-0000000000000000000000000000000000000000000000000000005	Echo rotate	fernet(zYO5k4z6QX7qvig0rZZFLLSbxCsInqNJ1ogWBGUVR-k)	\N	Bulk board	\N	\N	\N	\N	\N	heartbeat.status	0	1	\N	\N	\N	\N	\N	<ts>	<ts>	\N	False	False	\N	\N	False	0	\N	False	True	False	OK	\N	\N	\N	\N	False	24	\N	\N	<last4-ok>	60	True	5	1	300	False	<ts>	\N	60	\N	False	\N	\N	\N	True	True
  ## table webhook_log
- <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}	queued	\N	\N	<ts>	\N	{"Host": "127.0.0.1:[..]", "Connection": "close", "Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Content-Length": "58"}	\N	\N	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
- <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"rejected_body_sha256": "cb755fc252d5f15a58e660e781a8099fa5e0f3d84fba9d0f0356f6020a2cdf99", "rejected_body_bytes": 28, "preview": "{\"heartbeat\": {\"status\": 0}}", "preview_truncated": false}	failed	Missing Bearer Token	\N	<ts>	\N	{"Host": "127.0.0.1:[..]", "Connection": "close", "Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Content-Length": "28"}	\N	0.0	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	<ts>	\N	request_rejected	\N	\N	\N	\N	\N
+ <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}	queued	\N	\N	<ts>	\N	{"Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Accept": "*/*", "Host": "127.0.0.1:38773", "Content-Length": "58"}	\N	\N	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
+ <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"rejected_body_sha256": "cb755fc252d5f15a58e660e781a8099fa5e0f3d84fba9d0f0356f6020a2cdf99", "rejected_body_bytes": 28, "preview": "{\"heartbeat\": {\"status\": 0}}", "preview_truncated": false}	failed	Missing Bearer Token	\N	<ts>	\N	{"Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Accept": "*/*", "Host": "127.0.0.1:38773", "Content-Length": "28"}	\N	0.0	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	<ts>	\N	request_rejected	\N	\N	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	req-0000	{"heartbeat": {"status": 0}, "monitor": {"name": "web-0"}, "msg": "\u00dcn\u00efc\u00f8d\u00e9 \u2713"}	processed	\N	1000	<ts>	create	{"Content-Type": "application/json"}	\N	\N	203.0.113.7	0	\N	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	req-0001	{"heartbeat": {"status": 1}, "monitor": {"name": "web-1"}, "msg": "\u00dcn\u00efc\u00f8d\u00e9 \u2713"}	failed	\N	\N	<ts>	\N	{"Content-Type": "application/json"}	\N	\N	203.0.113.7	0	\N	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	req-0002	{"heartbeat": {"status": 0}, "monitor": {"name": "web-2"}, "msg": "\u00dcn\u00efc\u00f8d\u00e9 \u2713"}	dlq	\N	\N	<ts>	\N	{"Content-Type": "application/json"}	\N	\N	203.0.113.7	0	\N	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
  ⋮
  hookwise:user-sessions:[..] set expiring ["OhC8y2r430-aMBrUptIIh8vPavtwh3oxprczk6MAsCw"]
  hookwise:user-sessions:[..] set expiring ["MWhvYLqcs91atC1oyuaEJ46XxnwGJktwiuxtdjZf5BM"]
  ## queued jobs
- {"args": ["cfg-alpha-0000000000000000000000000000000000000000000000000001", {"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}, "[..]"], "kwargs": {"headers": {"Connection": "close", "Content-Length": "58", "Content-Type": "application/json", "Host": "127.0.0.1:[..]", "User-Agent": "hookwise-harness/1"}, "log_id": "[..]", "source_ip": "127.0.0.1"}, "task": "hookwise.process_webhook"}
+ {"args": ["cfg-alpha-0000000000000000000000000000000000000000000000000001", {"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}, "[..]"], "kwargs": {"headers": {"Accept": "*/*", "Content-Length": "58", "Content-Type": "application/json", "Host": "127.0.0.1:38773", "User-Agent": "hookwise-harness/1"}, "log_id": "[..]", "source_ip": "127.0.0.1"}, "task": "hookwise.process_webhook"}
```

### 287-bulk-export

Arguments: `POST /endpoint/bulk/export`

at effects, line 51, column 237, char 5617: expected "….1\",\"headers\":{\"⟨H⟩ost\":\"127.0.0.1:", got "….1\",\"headers\":{\"⟨C⟩ontent-Type\":\"ap…"

effects:

```diff
  ⋮
  <uuid>	Charlie SOC	\N	cfg-charlie-0000000000000000000000000000000000000000000000000003	ACME	fernet(https://soc.example.com/hook)	$.score	5.0	\N	\N	True	<ts>	1	\N	hookwise	\N	$.severity	high	
  ## table customer_webhook_delivery
  ## table delivery_outbox
- <uuid>	<uuid>	hookwise.process_webhook	{"config_id":"cfg-alpha-0000000000000000000000000000000000000000000000000001","data":{"heartbeat":{"status":0},"monitor":{"name":"web-1"}},"request_id":"<uuid>","source_ip":"127.0.0.1","headers":{"Host":"127.0.0.1:[..]","Connection":"close","Content-Type":"application/json","User-Agent":"hookwise-harness/1","Content-Length":"58"},"log_id":"<uuid>"}	dispatched	1	\N	<ts>	<ts>
+ <uuid>	<uuid>	hookwise.process_webhook	{"config_id":"cfg-alpha-0000000000000000000000000000000000000000000000000001","data":{"heartbeat":{"status":0},"monitor":{"name":"web-1"}},"request_id":"<uuid>","source_ip":"127.0.0.1","headers":{"Content-Type":"application/json","User-Agent":"hookwise-harness/1","Accept":"*/*","Host":"127.0.0.1:38773","Content-Length":"58"},"log_id":"<uuid>"}	dispatched	1	\N	<ts>	<ts>
  ## table endpoint_tag
  <uuid>	db	<ts>
  <uuid>	newtag	<ts>
  ⋮
  cfg-delta-000000000000000000000000000000000000000000000000000004	Delta archived	fernet(delta-bearer-token-0004)	\N	Bulk board	\N	\N	\N	\N	\N	heartbeat.status	0	1	\N	\N	\N	\N	\N	\N	<ts>	\N	False	False	\N	\N	False	2	\N	False	True	False	OK	\N	\N	\N	\N	False	24	\N	\N	\N	60	True	5	1	300	False	\N	\N	60	\N	False	\N	\N	\N	True	True
  cfg-echo-0000000000000000000000000000000000000000000000000000005	Echo rotate	fernet(zYO5k4z6QX7qvig0rZZFLLSbxCsInqNJ1ogWBGUVR-k)	\N	Bulk board	\N	\N	\N	\N	\N	heartbeat.status	0	1	\N	\N	\N	\N	\N	<ts>	<ts>	\N	False	False	\N	\N	False	0	\N	False	True	False	OK	\N	\N	\N	\N	False	24	\N	\N	<last4-ok>	60	True	5	1	300	False	<ts>	\N	60	\N	False	\N	\N	\N	True	True
  ## table webhook_log
- <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}	queued	\N	\N	<ts>	\N	{"Host": "127.0.0.1:[..]", "Connection": "close", "Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Content-Length": "58"}	\N	\N	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
- <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"rejected_body_sha256": "cb755fc252d5f15a58e660e781a8099fa5e0f3d84fba9d0f0356f6020a2cdf99", "rejected_body_bytes": 28, "preview": "{\"heartbeat\": {\"status\": 0}}", "preview_truncated": false}	failed	Missing Bearer Token	\N	<ts>	\N	{"Host": "127.0.0.1:[..]", "Connection": "close", "Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Content-Length": "28"}	\N	0.0	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	<ts>	\N	request_rejected	\N	\N	\N	\N	\N
+ <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}	queued	\N	\N	<ts>	\N	{"Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Accept": "*/*", "Host": "127.0.0.1:38773", "Content-Length": "58"}	\N	\N	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
+ <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"rejected_body_sha256": "cb755fc252d5f15a58e660e781a8099fa5e0f3d84fba9d0f0356f6020a2cdf99", "rejected_body_bytes": 28, "preview": "{\"heartbeat\": {\"status\": 0}}", "preview_truncated": false}	failed	Missing Bearer Token	\N	<ts>	\N	{"Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Accept": "*/*", "Host": "127.0.0.1:38773", "Content-Length": "28"}	\N	0.0	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	<ts>	\N	request_rejected	\N	\N	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	req-0000	{"heartbeat": {"status": 0}, "monitor": {"name": "web-0"}, "msg": "\u00dcn\u00efc\u00f8d\u00e9 \u2713"}	processed	\N	1000	<ts>	create	{"Content-Type": "application/json"}	\N	\N	203.0.113.7	0	\N	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	req-0001	{"heartbeat": {"status": 1}, "monitor": {"name": "web-1"}, "msg": "\u00dcn\u00efc\u00f8d\u00e9 \u2713"}	failed	\N	\N	<ts>	\N	{"Content-Type": "application/json"}	\N	\N	203.0.113.7	0	\N	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	req-0002	{"heartbeat": {"status": 0}, "monitor": {"name": "web-2"}, "msg": "\u00dcn\u00efc\u00f8d\u00e9 \u2713"}	dlq	\N	\N	<ts>	\N	{"Content-Type": "application/json"}	\N	\N	203.0.113.7	0	\N	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
  ⋮
  hookwise:user-sessions:[..] set expiring ["OhC8y2r430-aMBrUptIIh8vPavtwh3oxprczk6MAsCw"]
  hookwise:user-sessions:[..] set expiring ["MWhvYLqcs91atC1oyuaEJ46XxnwGJktwiuxtdjZf5BM"]
  ## queued jobs
- {"args": ["cfg-alpha-0000000000000000000000000000000000000000000000000001", {"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}, "[..]"], "kwargs": {"headers": {"Connection": "close", "Content-Length": "58", "Content-Type": "application/json", "Host": "127.0.0.1:[..]", "User-Agent": "hookwise-harness/1"}, "log_id": "[..]", "source_ip": "127.0.0.1"}, "task": "hookwise.process_webhook"}
+ {"args": ["cfg-alpha-0000000000000000000000000000000000000000000000000001", {"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}, "[..]"], "kwargs": {"headers": {"Accept": "*/*", "Content-Length": "58", "Content-Type": "application/json", "Host": "127.0.0.1:38773", "User-Agent": "hookwise-harness/1"}, "log_id": "[..]", "source_ip": "127.0.0.1"}, "task": "hookwise.process_webhook"}
```

### 288-bulk-export-none

Arguments: `POST /endpoint/bulk/export`

at effects, line 51, column 237, char 5617: expected "….1\",\"headers\":{\"⟨H⟩ost\":\"127.0.0.1:", got "….1\",\"headers\":{\"⟨C⟩ontent-Type\":\"ap…"

effects:

```diff
  ⋮
  <uuid>	Charlie SOC	\N	cfg-charlie-0000000000000000000000000000000000000000000000000003	ACME	fernet(https://soc.example.com/hook)	$.score	5.0	\N	\N	True	<ts>	1	\N	hookwise	\N	$.severity	high	
  ## table customer_webhook_delivery
  ## table delivery_outbox
- <uuid>	<uuid>	hookwise.process_webhook	{"config_id":"cfg-alpha-0000000000000000000000000000000000000000000000000001","data":{"heartbeat":{"status":0},"monitor":{"name":"web-1"}},"request_id":"<uuid>","source_ip":"127.0.0.1","headers":{"Host":"127.0.0.1:[..]","Connection":"close","Content-Type":"application/json","User-Agent":"hookwise-harness/1","Content-Length":"58"},"log_id":"<uuid>"}	dispatched	1	\N	<ts>	<ts>
+ <uuid>	<uuid>	hookwise.process_webhook	{"config_id":"cfg-alpha-0000000000000000000000000000000000000000000000000001","data":{"heartbeat":{"status":0},"monitor":{"name":"web-1"}},"request_id":"<uuid>","source_ip":"127.0.0.1","headers":{"Content-Type":"application/json","User-Agent":"hookwise-harness/1","Accept":"*/*","Host":"127.0.0.1:38773","Content-Length":"58"},"log_id":"<uuid>"}	dispatched	1	\N	<ts>	<ts>
  ## table endpoint_tag
  <uuid>	db	<ts>
  <uuid>	newtag	<ts>
  ⋮
  cfg-delta-000000000000000000000000000000000000000000000000000004	Delta archived	fernet(delta-bearer-token-0004)	\N	Bulk board	\N	\N	\N	\N	\N	heartbeat.status	0	1	\N	\N	\N	\N	\N	\N	<ts>	\N	False	False	\N	\N	False	2	\N	False	True	False	OK	\N	\N	\N	\N	False	24	\N	\N	\N	60	True	5	1	300	False	\N	\N	60	\N	False	\N	\N	\N	True	True
  cfg-echo-0000000000000000000000000000000000000000000000000000005	Echo rotate	fernet(zYO5k4z6QX7qvig0rZZFLLSbxCsInqNJ1ogWBGUVR-k)	\N	Bulk board	\N	\N	\N	\N	\N	heartbeat.status	0	1	\N	\N	\N	\N	\N	<ts>	<ts>	\N	False	False	\N	\N	False	0	\N	False	True	False	OK	\N	\N	\N	\N	False	24	\N	\N	<last4-ok>	60	True	5	1	300	False	<ts>	\N	60	\N	False	\N	\N	\N	True	True
  ## table webhook_log
- <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}	queued	\N	\N	<ts>	\N	{"Host": "127.0.0.1:[..]", "Connection": "close", "Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Content-Length": "58"}	\N	\N	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
- <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"rejected_body_sha256": "cb755fc252d5f15a58e660e781a8099fa5e0f3d84fba9d0f0356f6020a2cdf99", "rejected_body_bytes": 28, "preview": "{\"heartbeat\": {\"status\": 0}}", "preview_truncated": false}	failed	Missing Bearer Token	\N	<ts>	\N	{"Host": "127.0.0.1:[..]", "Connection": "close", "Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Content-Length": "28"}	\N	0.0	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	<ts>	\N	request_rejected	\N	\N	\N	\N	\N
+ <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}	queued	\N	\N	<ts>	\N	{"Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Accept": "*/*", "Host": "127.0.0.1:38773", "Content-Length": "58"}	\N	\N	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
+ <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"rejected_body_sha256": "cb755fc252d5f15a58e660e781a8099fa5e0f3d84fba9d0f0356f6020a2cdf99", "rejected_body_bytes": 28, "preview": "{\"heartbeat\": {\"status\": 0}}", "preview_truncated": false}	failed	Missing Bearer Token	\N	<ts>	\N	{"Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Accept": "*/*", "Host": "127.0.0.1:38773", "Content-Length": "28"}	\N	0.0	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	<ts>	\N	request_rejected	\N	\N	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	req-0000	{"heartbeat": {"status": 0}, "monitor": {"name": "web-0"}, "msg": "\u00dcn\u00efc\u00f8d\u00e9 \u2713"}	processed	\N	1000	<ts>	create	{"Content-Type": "application/json"}	\N	\N	203.0.113.7	0	\N	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	req-0001	{"heartbeat": {"status": 1}, "monitor": {"name": "web-1"}, "msg": "\u00dcn\u00efc\u00f8d\u00e9 \u2713"}	failed	\N	\N	<ts>	\N	{"Content-Type": "application/json"}	\N	\N	203.0.113.7	0	\N	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	req-0002	{"heartbeat": {"status": 0}, "monitor": {"name": "web-2"}, "msg": "\u00dcn\u00efc\u00f8d\u00e9 \u2713"}	dlq	\N	\N	<ts>	\N	{"Content-Type": "application/json"}	\N	\N	203.0.113.7	0	\N	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
  ⋮
  hookwise:user-sessions:[..] set expiring ["OhC8y2r430-aMBrUptIIh8vPavtwh3oxprczk6MAsCw"]
  hookwise:user-sessions:[..] set expiring ["MWhvYLqcs91atC1oyuaEJ46XxnwGJktwiuxtdjZf5BM"]
  ## queued jobs
- {"args": ["cfg-alpha-0000000000000000000000000000000000000000000000000001", {"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}, "[..]"], "kwargs": {"headers": {"Connection": "close", "Content-Length": "58", "Content-Type": "application/json", "Host": "127.0.0.1:[..]", "User-Agent": "hookwise-harness/1"}, "log_id": "[..]", "source_ip": "127.0.0.1"}, "task": "hookwise.process_webhook"}
+ {"args": ["cfg-alpha-0000000000000000000000000000000000000000000000000001", {"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}, "[..]"], "kwargs": {"headers": {"Accept": "*/*", "Content-Length": "58", "Content-Type": "application/json", "Host": "127.0.0.1:38773", "User-Agent": "hookwise-harness/1"}, "log_id": "[..]", "source_ip": "127.0.0.1"}, "task": "hookwise.process_webhook"}
```

### 289-bulk-archive

Arguments: `POST /endpoint/bulk/archive`

at effects, line 52, column 237, char 5868: expected "….1\",\"headers\":{\"⟨H⟩ost\":\"127.0.0.1:", got "….1\",\"headers\":{\"⟨C⟩ontent-Type\":\"ap…"

effects:

```diff
  ⋮
  <uuid>	Charlie SOC	\N	cfg-charlie-0000000000000000000000000000000000000000000000000003	ACME	fernet(https://soc.example.com/hook)	$.score	5.0	\N	\N	True	<ts>	1	\N	hookwise	\N	$.severity	high	
  ## table customer_webhook_delivery
  ## table delivery_outbox
- <uuid>	<uuid>	hookwise.process_webhook	{"config_id":"cfg-alpha-0000000000000000000000000000000000000000000000000001","data":{"heartbeat":{"status":0},"monitor":{"name":"web-1"}},"request_id":"<uuid>","source_ip":"127.0.0.1","headers":{"Host":"127.0.0.1:[..]","Connection":"close","Content-Type":"application/json","User-Agent":"hookwise-harness/1","Content-Length":"58"},"log_id":"<uuid>"}	dispatched	1	\N	<ts>	<ts>
+ <uuid>	<uuid>	hookwise.process_webhook	{"config_id":"cfg-alpha-0000000000000000000000000000000000000000000000000001","data":{"heartbeat":{"status":0},"monitor":{"name":"web-1"}},"request_id":"<uuid>","source_ip":"127.0.0.1","headers":{"Content-Type":"application/json","User-Agent":"hookwise-harness/1","Accept":"*/*","Host":"127.0.0.1:38773","Content-Length":"58"},"log_id":"<uuid>"}	dispatched	1	\N	<ts>	<ts>
  ## table endpoint_tag
  <uuid>	db	<ts>
  <uuid>	newtag	<ts>
  ⋮
  cfg-delta-000000000000000000000000000000000000000000000000000004	Delta archived	fernet(delta-bearer-token-0004)	\N	Bulk board	\N	\N	\N	\N	\N	heartbeat.status	0	1	\N	\N	\N	\N	\N	\N	<ts>	\N	False	False	\N	\N	False	2	\N	False	True	False	OK	\N	\N	\N	\N	False	24	\N	\N	\N	60	True	5	1	300	False	<ts>	\N	60	\N	False	\N	\N	\N	True	True
  cfg-echo-0000000000000000000000000000000000000000000000000000005	Echo rotate	fernet(zYO5k4z6QX7qvig0rZZFLLSbxCsInqNJ1ogWBGUVR-k)	\N	Bulk board	\N	\N	\N	\N	\N	heartbeat.status	0	1	\N	\N	\N	\N	\N	<ts>	<ts>	\N	False	False	\N	\N	False	0	\N	False	True	False	OK	\N	\N	\N	\N	False	24	\N	\N	<last4-ok>	60	True	5	1	300	False	<ts>	\N	60	\N	False	\N	\N	\N	True	True
  ## table webhook_log
- <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}	queued	\N	\N	<ts>	\N	{"Host": "127.0.0.1:[..]", "Connection": "close", "Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Content-Length": "58"}	\N	\N	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
- <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"rejected_body_sha256": "cb755fc252d5f15a58e660e781a8099fa5e0f3d84fba9d0f0356f6020a2cdf99", "rejected_body_bytes": 28, "preview": "{\"heartbeat\": {\"status\": 0}}", "preview_truncated": false}	failed	Missing Bearer Token	\N	<ts>	\N	{"Host": "127.0.0.1:[..]", "Connection": "close", "Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Content-Length": "28"}	\N	0.0	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	<ts>	\N	request_rejected	\N	\N	\N	\N	\N
+ <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}	queued	\N	\N	<ts>	\N	{"Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Accept": "*/*", "Host": "127.0.0.1:38773", "Content-Length": "58"}	\N	\N	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
+ <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"rejected_body_sha256": "cb755fc252d5f15a58e660e781a8099fa5e0f3d84fba9d0f0356f6020a2cdf99", "rejected_body_bytes": 28, "preview": "{\"heartbeat\": {\"status\": 0}}", "preview_truncated": false}	failed	Missing Bearer Token	\N	<ts>	\N	{"Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Accept": "*/*", "Host": "127.0.0.1:38773", "Content-Length": "28"}	\N	0.0	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	<ts>	\N	request_rejected	\N	\N	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	req-0000	{"heartbeat": {"status": 0}, "monitor": {"name": "web-0"}, "msg": "\u00dcn\u00efc\u00f8d\u00e9 \u2713"}	processed	\N	1000	<ts>	create	{"Content-Type": "application/json"}	\N	\N	203.0.113.7	0	\N	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	req-0001	{"heartbeat": {"status": 1}, "monitor": {"name": "web-1"}, "msg": "\u00dcn\u00efc\u00f8d\u00e9 \u2713"}	failed	\N	\N	<ts>	\N	{"Content-Type": "application/json"}	\N	\N	203.0.113.7	0	\N	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	req-0002	{"heartbeat": {"status": 0}, "monitor": {"name": "web-2"}, "msg": "\u00dcn\u00efc\u00f8d\u00e9 \u2713"}	dlq	\N	\N	<ts>	\N	{"Content-Type": "application/json"}	\N	\N	203.0.113.7	0	\N	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
  ⋮
  hookwise:user-sessions:[..] set expiring ["OhC8y2r430-aMBrUptIIh8vPavtwh3oxprczk6MAsCw"]
  hookwise:user-sessions:[..] set expiring ["MWhvYLqcs91atC1oyuaEJ46XxnwGJktwiuxtdjZf5BM"]
  ## queued jobs
- {"args": ["cfg-alpha-0000000000000000000000000000000000000000000000000001", {"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}, "[..]"], "kwargs": {"headers": {"Connection": "close", "Content-Length": "58", "Content-Type": "application/json", "Host": "127.0.0.1:[..]", "User-Agent": "hookwise-harness/1"}, "log_id": "[..]", "source_ip": "127.0.0.1"}, "task": "hookwise.process_webhook"}
+ {"args": ["cfg-alpha-0000000000000000000000000000000000000000000000000001", {"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}, "[..]"], "kwargs": {"headers": {"Accept": "*/*", "Content-Length": "58", "Content-Type": "application/json", "Host": "127.0.0.1:38773", "User-Agent": "hookwise-harness/1"}, "log_id": "[..]", "source_ip": "127.0.0.1"}, "task": "hookwise.process_webhook"}
```

### 290-bulk-archive-bad-ids

Arguments: `POST /endpoint/bulk/archive`

at effects, line 52, column 237, char 5868: expected "….1\",\"headers\":{\"⟨H⟩ost\":\"127.0.0.1:", got "….1\",\"headers\":{\"⟨C⟩ontent-Type\":\"ap…"

effects:

```diff
  ⋮
  <uuid>	Charlie SOC	\N	cfg-charlie-0000000000000000000000000000000000000000000000000003	ACME	fernet(https://soc.example.com/hook)	$.score	5.0	\N	\N	True	<ts>	1	\N	hookwise	\N	$.severity	high	
  ## table customer_webhook_delivery
  ## table delivery_outbox
- <uuid>	<uuid>	hookwise.process_webhook	{"config_id":"cfg-alpha-0000000000000000000000000000000000000000000000000001","data":{"heartbeat":{"status":0},"monitor":{"name":"web-1"}},"request_id":"<uuid>","source_ip":"127.0.0.1","headers":{"Host":"127.0.0.1:[..]","Connection":"close","Content-Type":"application/json","User-Agent":"hookwise-harness/1","Content-Length":"58"},"log_id":"<uuid>"}	dispatched	1	\N	<ts>	<ts>
+ <uuid>	<uuid>	hookwise.process_webhook	{"config_id":"cfg-alpha-0000000000000000000000000000000000000000000000000001","data":{"heartbeat":{"status":0},"monitor":{"name":"web-1"}},"request_id":"<uuid>","source_ip":"127.0.0.1","headers":{"Content-Type":"application/json","User-Agent":"hookwise-harness/1","Accept":"*/*","Host":"127.0.0.1:38773","Content-Length":"58"},"log_id":"<uuid>"}	dispatched	1	\N	<ts>	<ts>
  ## table endpoint_tag
  <uuid>	db	<ts>
  <uuid>	newtag	<ts>
  ⋮
  cfg-delta-000000000000000000000000000000000000000000000000000004	Delta archived	fernet(delta-bearer-token-0004)	\N	Bulk board	\N	\N	\N	\N	\N	heartbeat.status	0	1	\N	\N	\N	\N	\N	\N	<ts>	\N	False	False	\N	\N	False	2	\N	False	True	False	OK	\N	\N	\N	\N	False	24	\N	\N	\N	60	True	5	1	300	False	<ts>	\N	60	\N	False	\N	\N	\N	True	True
  cfg-echo-0000000000000000000000000000000000000000000000000000005	Echo rotate	fernet(zYO5k4z6QX7qvig0rZZFLLSbxCsInqNJ1ogWBGUVR-k)	\N	Bulk board	\N	\N	\N	\N	\N	heartbeat.status	0	1	\N	\N	\N	\N	\N	<ts>	<ts>	\N	False	False	\N	\N	False	0	\N	False	True	False	OK	\N	\N	\N	\N	False	24	\N	\N	<last4-ok>	60	True	5	1	300	False	<ts>	\N	60	\N	False	\N	\N	\N	True	True
  ## table webhook_log
- <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}	queued	\N	\N	<ts>	\N	{"Host": "127.0.0.1:[..]", "Connection": "close", "Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Content-Length": "58"}	\N	\N	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
- <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"rejected_body_sha256": "cb755fc252d5f15a58e660e781a8099fa5e0f3d84fba9d0f0356f6020a2cdf99", "rejected_body_bytes": 28, "preview": "{\"heartbeat\": {\"status\": 0}}", "preview_truncated": false}	failed	Missing Bearer Token	\N	<ts>	\N	{"Host": "127.0.0.1:[..]", "Connection": "close", "Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Content-Length": "28"}	\N	0.0	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	<ts>	\N	request_rejected	\N	\N	\N	\N	\N
+ <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}	queued	\N	\N	<ts>	\N	{"Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Accept": "*/*", "Host": "127.0.0.1:38773", "Content-Length": "58"}	\N	\N	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
+ <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"rejected_body_sha256": "cb755fc252d5f15a58e660e781a8099fa5e0f3d84fba9d0f0356f6020a2cdf99", "rejected_body_bytes": 28, "preview": "{\"heartbeat\": {\"status\": 0}}", "preview_truncated": false}	failed	Missing Bearer Token	\N	<ts>	\N	{"Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Accept": "*/*", "Host": "127.0.0.1:38773", "Content-Length": "28"}	\N	0.0	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	<ts>	\N	request_rejected	\N	\N	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	req-0000	{"heartbeat": {"status": 0}, "monitor": {"name": "web-0"}, "msg": "\u00dcn\u00efc\u00f8d\u00e9 \u2713"}	processed	\N	1000	<ts>	create	{"Content-Type": "application/json"}	\N	\N	203.0.113.7	0	\N	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	req-0001	{"heartbeat": {"status": 1}, "monitor": {"name": "web-1"}, "msg": "\u00dcn\u00efc\u00f8d\u00e9 \u2713"}	failed	\N	\N	<ts>	\N	{"Content-Type": "application/json"}	\N	\N	203.0.113.7	0	\N	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	req-0002	{"heartbeat": {"status": 0}, "monitor": {"name": "web-2"}, "msg": "\u00dcn\u00efc\u00f8d\u00e9 \u2713"}	dlq	\N	\N	<ts>	\N	{"Content-Type": "application/json"}	\N	\N	203.0.113.7	0	\N	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
  ⋮
  hookwise:user-sessions:[..] set expiring ["OhC8y2r430-aMBrUptIIh8vPavtwh3oxprczk6MAsCw"]
  hookwise:user-sessions:[..] set expiring ["MWhvYLqcs91atC1oyuaEJ46XxnwGJktwiuxtdjZf5BM"]
  ## queued jobs
- {"args": ["cfg-alpha-0000000000000000000000000000000000000000000000000001", {"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}, "[..]"], "kwargs": {"headers": {"Connection": "close", "Content-Length": "58", "Content-Type": "application/json", "Host": "127.0.0.1:[..]", "User-Agent": "hookwise-harness/1"}, "log_id": "[..]", "source_ip": "127.0.0.1"}, "task": "hookwise.process_webhook"}
+ {"args": ["cfg-alpha-0000000000000000000000000000000000000000000000000001", {"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}, "[..]"], "kwargs": {"headers": {"Accept": "*/*", "Content-Length": "58", "Content-Type": "application/json", "Host": "127.0.0.1:38773", "User-Agent": "hookwise-harness/1"}, "log_id": "[..]", "source_ip": "127.0.0.1"}, "task": "hookwise.process_webhook"}
```

### 291-bulk-pause-empty

Arguments: `POST /endpoint/bulk/pause`

at effects, line 52, column 237, char 5868: expected "….1\",\"headers\":{\"⟨H⟩ost\":\"127.0.0.1:", got "….1\",\"headers\":{\"⟨C⟩ontent-Type\":\"ap…"

effects:

```diff
  ⋮
  <uuid>	Charlie SOC	\N	cfg-charlie-0000000000000000000000000000000000000000000000000003	ACME	fernet(https://soc.example.com/hook)	$.score	5.0	\N	\N	True	<ts>	1	\N	hookwise	\N	$.severity	high	
  ## table customer_webhook_delivery
  ## table delivery_outbox
- <uuid>	<uuid>	hookwise.process_webhook	{"config_id":"cfg-alpha-0000000000000000000000000000000000000000000000000001","data":{"heartbeat":{"status":0},"monitor":{"name":"web-1"}},"request_id":"<uuid>","source_ip":"127.0.0.1","headers":{"Host":"127.0.0.1:[..]","Connection":"close","Content-Type":"application/json","User-Agent":"hookwise-harness/1","Content-Length":"58"},"log_id":"<uuid>"}	dispatched	1	\N	<ts>	<ts>
+ <uuid>	<uuid>	hookwise.process_webhook	{"config_id":"cfg-alpha-0000000000000000000000000000000000000000000000000001","data":{"heartbeat":{"status":0},"monitor":{"name":"web-1"}},"request_id":"<uuid>","source_ip":"127.0.0.1","headers":{"Content-Type":"application/json","User-Agent":"hookwise-harness/1","Accept":"*/*","Host":"127.0.0.1:38773","Content-Length":"58"},"log_id":"<uuid>"}	dispatched	1	\N	<ts>	<ts>
  ## table endpoint_tag
  <uuid>	db	<ts>
  <uuid>	newtag	<ts>
  ⋮
  cfg-delta-000000000000000000000000000000000000000000000000000004	Delta archived	fernet(delta-bearer-token-0004)	\N	Bulk board	\N	\N	\N	\N	\N	heartbeat.status	0	1	\N	\N	\N	\N	\N	\N	<ts>	\N	False	False	\N	\N	False	2	\N	False	True	False	OK	\N	\N	\N	\N	False	24	\N	\N	\N	60	True	5	1	300	False	<ts>	\N	60	\N	False	\N	\N	\N	True	True
  cfg-echo-0000000000000000000000000000000000000000000000000000005	Echo rotate	fernet(zYO5k4z6QX7qvig0rZZFLLSbxCsInqNJ1ogWBGUVR-k)	\N	Bulk board	\N	\N	\N	\N	\N	heartbeat.status	0	1	\N	\N	\N	\N	\N	<ts>	<ts>	\N	False	False	\N	\N	False	0	\N	False	True	False	OK	\N	\N	\N	\N	False	24	\N	\N	<last4-ok>	60	True	5	1	300	False	<ts>	\N	60	\N	False	\N	\N	\N	True	True
  ## table webhook_log
- <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}	queued	\N	\N	<ts>	\N	{"Host": "127.0.0.1:[..]", "Connection": "close", "Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Content-Length": "58"}	\N	\N	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
- <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"rejected_body_sha256": "cb755fc252d5f15a58e660e781a8099fa5e0f3d84fba9d0f0356f6020a2cdf99", "rejected_body_bytes": 28, "preview": "{\"heartbeat\": {\"status\": 0}}", "preview_truncated": false}	failed	Missing Bearer Token	\N	<ts>	\N	{"Host": "127.0.0.1:[..]", "Connection": "close", "Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Content-Length": "28"}	\N	0.0	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	<ts>	\N	request_rejected	\N	\N	\N	\N	\N
+ <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}	queued	\N	\N	<ts>	\N	{"Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Accept": "*/*", "Host": "127.0.0.1:38773", "Content-Length": "58"}	\N	\N	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
+ <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"rejected_body_sha256": "cb755fc252d5f15a58e660e781a8099fa5e0f3d84fba9d0f0356f6020a2cdf99", "rejected_body_bytes": 28, "preview": "{\"heartbeat\": {\"status\": 0}}", "preview_truncated": false}	failed	Missing Bearer Token	\N	<ts>	\N	{"Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Accept": "*/*", "Host": "127.0.0.1:38773", "Content-Length": "28"}	\N	0.0	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	<ts>	\N	request_rejected	\N	\N	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	req-0000	{"heartbeat": {"status": 0}, "monitor": {"name": "web-0"}, "msg": "\u00dcn\u00efc\u00f8d\u00e9 \u2713"}	processed	\N	1000	<ts>	create	{"Content-Type": "application/json"}	\N	\N	203.0.113.7	0	\N	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	req-0001	{"heartbeat": {"status": 1}, "monitor": {"name": "web-1"}, "msg": "\u00dcn\u00efc\u00f8d\u00e9 \u2713"}	failed	\N	\N	<ts>	\N	{"Content-Type": "application/json"}	\N	\N	203.0.113.7	0	\N	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	req-0002	{"heartbeat": {"status": 0}, "monitor": {"name": "web-2"}, "msg": "\u00dcn\u00efc\u00f8d\u00e9 \u2713"}	dlq	\N	\N	<ts>	\N	{"Content-Type": "application/json"}	\N	\N	203.0.113.7	0	\N	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
  ⋮
  hookwise:user-sessions:[..] set expiring ["OhC8y2r430-aMBrUptIIh8vPavtwh3oxprczk6MAsCw"]
  hookwise:user-sessions:[..] set expiring ["MWhvYLqcs91atC1oyuaEJ46XxnwGJktwiuxtdjZf5BM"]
  ## queued jobs
- {"args": ["cfg-alpha-0000000000000000000000000000000000000000000000000001", {"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}, "[..]"], "kwargs": {"headers": {"Connection": "close", "Content-Length": "58", "Content-Type": "application/json", "Host": "127.0.0.1:[..]", "User-Agent": "hookwise-harness/1"}, "log_id": "[..]", "source_ip": "127.0.0.1"}, "task": "hookwise.process_webhook"}
+ {"args": ["cfg-alpha-0000000000000000000000000000000000000000000000000001", {"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}, "[..]"], "kwargs": {"headers": {"Accept": "*/*", "Content-Length": "58", "Content-Type": "application/json", "Host": "127.0.0.1:38773", "User-Agent": "hookwise-harness/1"}, "log_id": "[..]", "source_ip": "127.0.0.1"}, "task": "hookwise.process_webhook"}
```

### 292-bulk-resume-form

Arguments: `POST /endpoint/bulk/resume`

at effects, line 52, column 237, char 5868: expected "….1\",\"headers\":{\"⟨H⟩ost\":\"127.0.0.1:", got "….1\",\"headers\":{\"⟨C⟩ontent-Type\":\"ap…"

effects:

```diff
  ⋮
  <uuid>	Charlie SOC	\N	cfg-charlie-0000000000000000000000000000000000000000000000000003	ACME	fernet(https://soc.example.com/hook)	$.score	5.0	\N	\N	True	<ts>	1	\N	hookwise	\N	$.severity	high	
  ## table customer_webhook_delivery
  ## table delivery_outbox
- <uuid>	<uuid>	hookwise.process_webhook	{"config_id":"cfg-alpha-0000000000000000000000000000000000000000000000000001","data":{"heartbeat":{"status":0},"monitor":{"name":"web-1"}},"request_id":"<uuid>","source_ip":"127.0.0.1","headers":{"Host":"127.0.0.1:[..]","Connection":"close","Content-Type":"application/json","User-Agent":"hookwise-harness/1","Content-Length":"58"},"log_id":"<uuid>"}	dispatched	1	\N	<ts>	<ts>
+ <uuid>	<uuid>	hookwise.process_webhook	{"config_id":"cfg-alpha-0000000000000000000000000000000000000000000000000001","data":{"heartbeat":{"status":0},"monitor":{"name":"web-1"}},"request_id":"<uuid>","source_ip":"127.0.0.1","headers":{"Content-Type":"application/json","User-Agent":"hookwise-harness/1","Accept":"*/*","Host":"127.0.0.1:38773","Content-Length":"58"},"log_id":"<uuid>"}	dispatched	1	\N	<ts>	<ts>
  ## table endpoint_tag
  <uuid>	db	<ts>
  <uuid>	newtag	<ts>
  ⋮
  cfg-delta-000000000000000000000000000000000000000000000000000004	Delta archived	fernet(delta-bearer-token-0004)	\N	Bulk board	\N	\N	\N	\N	\N	heartbeat.status	0	1	\N	\N	\N	\N	\N	\N	<ts>	\N	False	False	\N	\N	False	2	\N	False	True	False	OK	\N	\N	\N	\N	False	24	\N	\N	\N	60	True	5	1	300	False	<ts>	\N	60	\N	False	\N	\N	\N	True	True
  cfg-echo-0000000000000000000000000000000000000000000000000000005	Echo rotate	fernet(zYO5k4z6QX7qvig0rZZFLLSbxCsInqNJ1ogWBGUVR-k)	\N	Bulk board	\N	\N	\N	\N	\N	heartbeat.status	0	1	\N	\N	\N	\N	\N	<ts>	<ts>	\N	False	False	\N	\N	False	0	\N	False	True	False	OK	\N	\N	\N	\N	False	24	\N	\N	<last4-ok>	60	True	5	1	300	False	<ts>	\N	60	\N	False	\N	\N	\N	True	True
  ## table webhook_log
- <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}	queued	\N	\N	<ts>	\N	{"Host": "127.0.0.1:[..]", "Connection": "close", "Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Content-Length": "58"}	\N	\N	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
- <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"rejected_body_sha256": "cb755fc252d5f15a58e660e781a8099fa5e0f3d84fba9d0f0356f6020a2cdf99", "rejected_body_bytes": 28, "preview": "{\"heartbeat\": {\"status\": 0}}", "preview_truncated": false}	failed	Missing Bearer Token	\N	<ts>	\N	{"Host": "127.0.0.1:[..]", "Connection": "close", "Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Content-Length": "28"}	\N	0.0	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	<ts>	\N	request_rejected	\N	\N	\N	\N	\N
+ <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}	queued	\N	\N	<ts>	\N	{"Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Accept": "*/*", "Host": "127.0.0.1:38773", "Content-Length": "58"}	\N	\N	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
+ <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"rejected_body_sha256": "cb755fc252d5f15a58e660e781a8099fa5e0f3d84fba9d0f0356f6020a2cdf99", "rejected_body_bytes": 28, "preview": "{\"heartbeat\": {\"status\": 0}}", "preview_truncated": false}	failed	Missing Bearer Token	\N	<ts>	\N	{"Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Accept": "*/*", "Host": "127.0.0.1:38773", "Content-Length": "28"}	\N	0.0	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	<ts>	\N	request_rejected	\N	\N	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	req-0000	{"heartbeat": {"status": 0}, "monitor": {"name": "web-0"}, "msg": "\u00dcn\u00efc\u00f8d\u00e9 \u2713"}	processed	\N	1000	<ts>	create	{"Content-Type": "application/json"}	\N	\N	203.0.113.7	0	\N	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	req-0001	{"heartbeat": {"status": 1}, "monitor": {"name": "web-1"}, "msg": "\u00dcn\u00efc\u00f8d\u00e9 \u2713"}	failed	\N	\N	<ts>	\N	{"Content-Type": "application/json"}	\N	\N	203.0.113.7	0	\N	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	req-0002	{"heartbeat": {"status": 0}, "monitor": {"name": "web-2"}, "msg": "\u00dcn\u00efc\u00f8d\u00e9 \u2713"}	dlq	\N	\N	<ts>	\N	{"Content-Type": "application/json"}	\N	\N	203.0.113.7	0	\N	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
  ⋮
  hookwise:user-sessions:[..] set expiring ["OhC8y2r430-aMBrUptIIh8vPavtwh3oxprczk6MAsCw"]
  hookwise:user-sessions:[..] set expiring ["MWhvYLqcs91atC1oyuaEJ46XxnwGJktwiuxtdjZf5BM"]
  ## queued jobs
- {"args": ["cfg-alpha-0000000000000000000000000000000000000000000000000001", {"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}, "[..]"], "kwargs": {"headers": {"Connection": "close", "Content-Length": "58", "Content-Type": "application/json", "Host": "127.0.0.1:[..]", "User-Agent": "hookwise-harness/1"}, "log_id": "[..]", "source_ip": "127.0.0.1"}, "task": "hookwise.process_webhook"}
+ {"args": ["cfg-alpha-0000000000000000000000000000000000000000000000000001", {"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}, "[..]"], "kwargs": {"headers": {"Accept": "*/*", "Content-Length": "58", "Content-Type": "application/json", "Host": "127.0.0.1:38773", "User-Agent": "hookwise-harness/1"}, "log_id": "[..]", "source_ip": "127.0.0.1"}, "task": "hookwise.process_webhook"}
```

### 293-bulk-pause-viewer

Arguments: `POST /endpoint/bulk/pause`

at effects, line 53, column 237, char 5955: expected "….1\",\"headers\":{\"⟨H⟩ost\":\"127.0.0.1:", got "….1\",\"headers\":{\"⟨C⟩ontent-Type\":\"ap…"

effects:

```diff
  ⋮
  <uuid>	Charlie SOC	\N	cfg-charlie-0000000000000000000000000000000000000000000000000003	ACME	fernet(https://soc.example.com/hook)	$.score	5.0	\N	\N	True	<ts>	1	\N	hookwise	\N	$.severity	high	
  ## table customer_webhook_delivery
  ## table delivery_outbox
- <uuid>	<uuid>	hookwise.process_webhook	{"config_id":"cfg-alpha-0000000000000000000000000000000000000000000000000001","data":{"heartbeat":{"status":0},"monitor":{"name":"web-1"}},"request_id":"<uuid>","source_ip":"127.0.0.1","headers":{"Host":"127.0.0.1:[..]","Connection":"close","Content-Type":"application/json","User-Agent":"hookwise-harness/1","Content-Length":"58"},"log_id":"<uuid>"}	dispatched	1	\N	<ts>	<ts>
+ <uuid>	<uuid>	hookwise.process_webhook	{"config_id":"cfg-alpha-0000000000000000000000000000000000000000000000000001","data":{"heartbeat":{"status":0},"monitor":{"name":"web-1"}},"request_id":"<uuid>","source_ip":"127.0.0.1","headers":{"Content-Type":"application/json","User-Agent":"hookwise-harness/1","Accept":"*/*","Host":"127.0.0.1:38773","Content-Length":"58"},"log_id":"<uuid>"}	dispatched	1	\N	<ts>	<ts>
  ## table endpoint_tag
  <uuid>	db	<ts>
  <uuid>	newtag	<ts>
  ⋮
  cfg-delta-000000000000000000000000000000000000000000000000000004	Delta archived	fernet(delta-bearer-token-0004)	\N	Bulk board	\N	\N	\N	\N	\N	heartbeat.status	0	1	\N	\N	\N	\N	\N	\N	<ts>	\N	False	False	\N	\N	False	2	\N	False	True	False	OK	\N	\N	\N	\N	False	24	\N	\N	\N	60	True	5	1	300	False	<ts>	\N	60	\N	False	\N	\N	\N	True	True
  cfg-echo-0000000000000000000000000000000000000000000000000000005	Echo rotate	fernet(zYO5k4z6QX7qvig0rZZFLLSbxCsInqNJ1ogWBGUVR-k)	\N	Bulk board	\N	\N	\N	\N	\N	heartbeat.status	0	1	\N	\N	\N	\N	\N	<ts>	<ts>	\N	False	False	\N	\N	False	0	\N	False	True	False	OK	\N	\N	\N	\N	False	24	\N	\N	<last4-ok>	60	True	5	1	300	False	<ts>	\N	60	\N	False	\N	\N	\N	True	True
  ## table webhook_log
- <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}	queued	\N	\N	<ts>	\N	{"Host": "127.0.0.1:[..]", "Connection": "close", "Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Content-Length": "58"}	\N	\N	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
- <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"rejected_body_sha256": "cb755fc252d5f15a58e660e781a8099fa5e0f3d84fba9d0f0356f6020a2cdf99", "rejected_body_bytes": 28, "preview": "{\"heartbeat\": {\"status\": 0}}", "preview_truncated": false}	failed	Missing Bearer Token	\N	<ts>	\N	{"Host": "127.0.0.1:[..]", "Connection": "close", "Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Content-Length": "28"}	\N	0.0	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	<ts>	\N	request_rejected	\N	\N	\N	\N	\N
+ <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}	queued	\N	\N	<ts>	\N	{"Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Accept": "*/*", "Host": "127.0.0.1:38773", "Content-Length": "58"}	\N	\N	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
+ <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"rejected_body_sha256": "cb755fc252d5f15a58e660e781a8099fa5e0f3d84fba9d0f0356f6020a2cdf99", "rejected_body_bytes": 28, "preview": "{\"heartbeat\": {\"status\": 0}}", "preview_truncated": false}	failed	Missing Bearer Token	\N	<ts>	\N	{"Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Accept": "*/*", "Host": "127.0.0.1:38773", "Content-Length": "28"}	\N	0.0	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	<ts>	\N	request_rejected	\N	\N	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	req-0000	{"heartbeat": {"status": 0}, "monitor": {"name": "web-0"}, "msg": "\u00dcn\u00efc\u00f8d\u00e9 \u2713"}	processed	\N	1000	<ts>	create	{"Content-Type": "application/json"}	\N	\N	203.0.113.7	0	\N	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	req-0001	{"heartbeat": {"status": 1}, "monitor": {"name": "web-1"}, "msg": "\u00dcn\u00efc\u00f8d\u00e9 \u2713"}	failed	\N	\N	<ts>	\N	{"Content-Type": "application/json"}	\N	\N	203.0.113.7	0	\N	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	req-0002	{"heartbeat": {"status": 0}, "monitor": {"name": "web-2"}, "msg": "\u00dcn\u00efc\u00f8d\u00e9 \u2713"}	dlq	\N	\N	<ts>	\N	{"Content-Type": "application/json"}	\N	\N	203.0.113.7	0	\N	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
  ⋮
  hookwise:user-sessions:[..] set expiring ["OhC8y2r430-aMBrUptIIh8vPavtwh3oxprczk6MAsCw"]
  hookwise:user-sessions:[..] set expiring ["MWhvYLqcs91atC1oyuaEJ46XxnwGJktwiuxtdjZf5BM"]
  ## queued jobs
- {"args": ["cfg-alpha-0000000000000000000000000000000000000000000000000001", {"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}, "[..]"], "kwargs": {"headers": {"Connection": "close", "Content-Length": "58", "Content-Type": "application/json", "Host": "127.0.0.1:[..]", "User-Agent": "hookwise-harness/1"}, "log_id": "[..]", "source_ip": "127.0.0.1"}, "task": "hookwise.process_webhook"}
+ {"args": ["cfg-alpha-0000000000000000000000000000000000000000000000000001", {"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}, "[..]"], "kwargs": {"headers": {"Accept": "*/*", "Content-Length": "58", "Content-Type": "application/json", "Host": "127.0.0.1:38773", "User-Agent": "hookwise-harness/1"}, "log_id": "[..]", "source_ip": "127.0.0.1"}, "task": "hookwise.process_webhook"}
```

### 294-bulk-archive-viewer

Arguments: `POST /endpoint/bulk/archive`

at effects, line 54, column 237, char 6046: expected "….1\",\"headers\":{\"⟨H⟩ost\":\"127.0.0.1:", got "….1\",\"headers\":{\"⟨C⟩ontent-Type\":\"ap…"

effects:

```diff
  ⋮
  <uuid>	Charlie SOC	\N	cfg-charlie-0000000000000000000000000000000000000000000000000003	ACME	fernet(https://soc.example.com/hook)	$.score	5.0	\N	\N	True	<ts>	1	\N	hookwise	\N	$.severity	high	
  ## table customer_webhook_delivery
  ## table delivery_outbox
- <uuid>	<uuid>	hookwise.process_webhook	{"config_id":"cfg-alpha-0000000000000000000000000000000000000000000000000001","data":{"heartbeat":{"status":0},"monitor":{"name":"web-1"}},"request_id":"<uuid>","source_ip":"127.0.0.1","headers":{"Host":"127.0.0.1:[..]","Connection":"close","Content-Type":"application/json","User-Agent":"hookwise-harness/1","Content-Length":"58"},"log_id":"<uuid>"}	dispatched	1	\N	<ts>	<ts>
+ <uuid>	<uuid>	hookwise.process_webhook	{"config_id":"cfg-alpha-0000000000000000000000000000000000000000000000000001","data":{"heartbeat":{"status":0},"monitor":{"name":"web-1"}},"request_id":"<uuid>","source_ip":"127.0.0.1","headers":{"Content-Type":"application/json","User-Agent":"hookwise-harness/1","Accept":"*/*","Host":"127.0.0.1:38773","Content-Length":"58"},"log_id":"<uuid>"}	dispatched	1	\N	<ts>	<ts>
  ## table endpoint_tag
  <uuid>	db	<ts>
  <uuid>	newtag	<ts>
  ⋮
  cfg-delta-000000000000000000000000000000000000000000000000000004	Delta archived	fernet(delta-bearer-token-0004)	\N	Bulk board	\N	\N	\N	\N	\N	heartbeat.status	0	1	\N	\N	\N	\N	\N	\N	<ts>	\N	False	False	\N	\N	False	2	\N	False	True	False	OK	\N	\N	\N	\N	False	24	\N	\N	\N	60	True	5	1	300	False	<ts>	\N	60	\N	False	\N	\N	\N	True	True
  cfg-echo-0000000000000000000000000000000000000000000000000000005	Echo rotate	fernet(zYO5k4z6QX7qvig0rZZFLLSbxCsInqNJ1ogWBGUVR-k)	\N	Bulk board	\N	\N	\N	\N	\N	heartbeat.status	0	1	\N	\N	\N	\N	\N	<ts>	<ts>	\N	False	False	\N	\N	False	0	\N	False	True	False	OK	\N	\N	\N	\N	False	24	\N	\N	<last4-ok>	60	True	5	1	300	False	<ts>	\N	60	\N	False	\N	\N	\N	True	True
  ## table webhook_log
- <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}	queued	\N	\N	<ts>	\N	{"Host": "127.0.0.1:[..]", "Connection": "close", "Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Content-Length": "58"}	\N	\N	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
- <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"rejected_body_sha256": "cb755fc252d5f15a58e660e781a8099fa5e0f3d84fba9d0f0356f6020a2cdf99", "rejected_body_bytes": 28, "preview": "{\"heartbeat\": {\"status\": 0}}", "preview_truncated": false}	failed	Missing Bearer Token	\N	<ts>	\N	{"Host": "127.0.0.1:[..]", "Connection": "close", "Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Content-Length": "28"}	\N	0.0	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	<ts>	\N	request_rejected	\N	\N	\N	\N	\N
+ <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}	queued	\N	\N	<ts>	\N	{"Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Accept": "*/*", "Host": "127.0.0.1:38773", "Content-Length": "58"}	\N	\N	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
+ <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"rejected_body_sha256": "cb755fc252d5f15a58e660e781a8099fa5e0f3d84fba9d0f0356f6020a2cdf99", "rejected_body_bytes": 28, "preview": "{\"heartbeat\": {\"status\": 0}}", "preview_truncated": false}	failed	Missing Bearer Token	\N	<ts>	\N	{"Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Accept": "*/*", "Host": "127.0.0.1:38773", "Content-Length": "28"}	\N	0.0	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	<ts>	\N	request_rejected	\N	\N	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	req-0000	{"heartbeat": {"status": 0}, "monitor": {"name": "web-0"}, "msg": "\u00dcn\u00efc\u00f8d\u00e9 \u2713"}	processed	\N	1000	<ts>	create	{"Content-Type": "application/json"}	\N	\N	203.0.113.7	0	\N	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	req-0001	{"heartbeat": {"status": 1}, "monitor": {"name": "web-1"}, "msg": "\u00dcn\u00efc\u00f8d\u00e9 \u2713"}	failed	\N	\N	<ts>	\N	{"Content-Type": "application/json"}	\N	\N	203.0.113.7	0	\N	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	req-0002	{"heartbeat": {"status": 0}, "monitor": {"name": "web-2"}, "msg": "\u00dcn\u00efc\u00f8d\u00e9 \u2713"}	dlq	\N	\N	<ts>	\N	{"Content-Type": "application/json"}	\N	\N	203.0.113.7	0	\N	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
  ⋮
  hookwise:user-sessions:[..] set expiring ["OhC8y2r430-aMBrUptIIh8vPavtwh3oxprczk6MAsCw"]
  hookwise:user-sessions:[..] set expiring ["MWhvYLqcs91atC1oyuaEJ46XxnwGJktwiuxtdjZf5BM"]
  ## queued jobs
- {"args": ["cfg-alpha-0000000000000000000000000000000000000000000000000001", {"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}, "[..]"], "kwargs": {"headers": {"Connection": "close", "Content-Length": "58", "Content-Type": "application/json", "Host": "127.0.0.1:[..]", "User-Agent": "hookwise-harness/1"}, "log_id": "[..]", "source_ip": "127.0.0.1"}, "task": "hookwise.process_webhook"}
+ {"args": ["cfg-alpha-0000000000000000000000000000000000000000000000000001", {"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}, "[..]"], "kwargs": {"headers": {"Accept": "*/*", "Content-Length": "58", "Content-Type": "application/json", "Host": "127.0.0.1:38773", "User-Agent": "hookwise-harness/1"}, "log_id": "[..]", "source_ip": "127.0.0.1"}, "task": "hookwise.process_webhook"}
```

### 295-bulk-export-not-list

Arguments: `POST /endpoint/bulk/export`

at effects, line 54, column 237, char 6046: expected "….1\",\"headers\":{\"⟨H⟩ost\":\"127.0.0.1:", got "….1\",\"headers\":{\"⟨C⟩ontent-Type\":\"ap…"

effects:

```diff
  ⋮
  <uuid>	Charlie SOC	\N	cfg-charlie-0000000000000000000000000000000000000000000000000003	ACME	fernet(https://soc.example.com/hook)	$.score	5.0	\N	\N	True	<ts>	1	\N	hookwise	\N	$.severity	high	
  ## table customer_webhook_delivery
  ## table delivery_outbox
- <uuid>	<uuid>	hookwise.process_webhook	{"config_id":"cfg-alpha-0000000000000000000000000000000000000000000000000001","data":{"heartbeat":{"status":0},"monitor":{"name":"web-1"}},"request_id":"<uuid>","source_ip":"127.0.0.1","headers":{"Host":"127.0.0.1:[..]","Connection":"close","Content-Type":"application/json","User-Agent":"hookwise-harness/1","Content-Length":"58"},"log_id":"<uuid>"}	dispatched	1	\N	<ts>	<ts>
+ <uuid>	<uuid>	hookwise.process_webhook	{"config_id":"cfg-alpha-0000000000000000000000000000000000000000000000000001","data":{"heartbeat":{"status":0},"monitor":{"name":"web-1"}},"request_id":"<uuid>","source_ip":"127.0.0.1","headers":{"Content-Type":"application/json","User-Agent":"hookwise-harness/1","Accept":"*/*","Host":"127.0.0.1:38773","Content-Length":"58"},"log_id":"<uuid>"}	dispatched	1	\N	<ts>	<ts>
  ## table endpoint_tag
  <uuid>	db	<ts>
  <uuid>	newtag	<ts>
  ⋮
  cfg-delta-000000000000000000000000000000000000000000000000000004	Delta archived	fernet(delta-bearer-token-0004)	\N	Bulk board	\N	\N	\N	\N	\N	heartbeat.status	0	1	\N	\N	\N	\N	\N	\N	<ts>	\N	False	False	\N	\N	False	2	\N	False	True	False	OK	\N	\N	\N	\N	False	24	\N	\N	\N	60	True	5	1	300	False	<ts>	\N	60	\N	False	\N	\N	\N	True	True
  cfg-echo-0000000000000000000000000000000000000000000000000000005	Echo rotate	fernet(zYO5k4z6QX7qvig0rZZFLLSbxCsInqNJ1ogWBGUVR-k)	\N	Bulk board	\N	\N	\N	\N	\N	heartbeat.status	0	1	\N	\N	\N	\N	\N	<ts>	<ts>	\N	False	False	\N	\N	False	0	\N	False	True	False	OK	\N	\N	\N	\N	False	24	\N	\N	<last4-ok>	60	True	5	1	300	False	<ts>	\N	60	\N	False	\N	\N	\N	True	True
  ## table webhook_log
- <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}	queued	\N	\N	<ts>	\N	{"Host": "127.0.0.1:[..]", "Connection": "close", "Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Content-Length": "58"}	\N	\N	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
- <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"rejected_body_sha256": "cb755fc252d5f15a58e660e781a8099fa5e0f3d84fba9d0f0356f6020a2cdf99", "rejected_body_bytes": 28, "preview": "{\"heartbeat\": {\"status\": 0}}", "preview_truncated": false}	failed	Missing Bearer Token	\N	<ts>	\N	{"Host": "127.0.0.1:[..]", "Connection": "close", "Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Content-Length": "28"}	\N	0.0	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	<ts>	\N	request_rejected	\N	\N	\N	\N	\N
+ <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}	queued	\N	\N	<ts>	\N	{"Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Accept": "*/*", "Host": "127.0.0.1:38773", "Content-Length": "58"}	\N	\N	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
+ <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"rejected_body_sha256": "cb755fc252d5f15a58e660e781a8099fa5e0f3d84fba9d0f0356f6020a2cdf99", "rejected_body_bytes": 28, "preview": "{\"heartbeat\": {\"status\": 0}}", "preview_truncated": false}	failed	Missing Bearer Token	\N	<ts>	\N	{"Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Accept": "*/*", "Host": "127.0.0.1:38773", "Content-Length": "28"}	\N	0.0	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	<ts>	\N	request_rejected	\N	\N	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	req-0000	{"heartbeat": {"status": 0}, "monitor": {"name": "web-0"}, "msg": "\u00dcn\u00efc\u00f8d\u00e9 \u2713"}	processed	\N	1000	<ts>	create	{"Content-Type": "application/json"}	\N	\N	203.0.113.7	0	\N	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	req-0001	{"heartbeat": {"status": 1}, "monitor": {"name": "web-1"}, "msg": "\u00dcn\u00efc\u00f8d\u00e9 \u2713"}	failed	\N	\N	<ts>	\N	{"Content-Type": "application/json"}	\N	\N	203.0.113.7	0	\N	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	req-0002	{"heartbeat": {"status": 0}, "monitor": {"name": "web-2"}, "msg": "\u00dcn\u00efc\u00f8d\u00e9 \u2713"}	dlq	\N	\N	<ts>	\N	{"Content-Type": "application/json"}	\N	\N	203.0.113.7	0	\N	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
  ⋮
  hookwise:user-sessions:[..] set expiring ["OhC8y2r430-aMBrUptIIh8vPavtwh3oxprczk6MAsCw"]
  hookwise:user-sessions:[..] set expiring ["MWhvYLqcs91atC1oyuaEJ46XxnwGJktwiuxtdjZf5BM"]
  ## queued jobs
- {"args": ["cfg-alpha-0000000000000000000000000000000000000000000000000001", {"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}, "[..]"], "kwargs": {"headers": {"Connection": "close", "Content-Length": "58", "Content-Type": "application/json", "Host": "127.0.0.1:[..]", "User-Agent": "hookwise-harness/1"}, "log_id": "[..]", "source_ip": "127.0.0.1"}, "task": "hookwise.process_webhook"}
+ {"args": ["cfg-alpha-0000000000000000000000000000000000000000000000000001", {"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}, "[..]"], "kwargs": {"headers": {"Accept": "*/*", "Content-Length": "58", "Content-Type": "application/json", "Host": "127.0.0.1:38773", "User-Agent": "hookwise-harness/1"}, "log_id": "[..]", "source_ip": "127.0.0.1"}, "task": "hookwise.process_webhook"}
```

### 296-reorder-int-duplicates

Arguments: `POST /endpoint/reorder`

at effects, line 54, column 237, char 6046: expected "….1\",\"headers\":{\"⟨H⟩ost\":\"127.0.0.1:", got "….1\",\"headers\":{\"⟨C⟩ontent-Type\":\"ap…"

effects:

```diff
  ⋮
  <uuid>	Charlie SOC	\N	cfg-charlie-0000000000000000000000000000000000000000000000000003	ACME	fernet(https://soc.example.com/hook)	$.score	5.0	\N	\N	True	<ts>	1	\N	hookwise	\N	$.severity	high	
  ## table customer_webhook_delivery
  ## table delivery_outbox
- <uuid>	<uuid>	hookwise.process_webhook	{"config_id":"cfg-alpha-0000000000000000000000000000000000000000000000000001","data":{"heartbeat":{"status":0},"monitor":{"name":"web-1"}},"request_id":"<uuid>","source_ip":"127.0.0.1","headers":{"Host":"127.0.0.1:[..]","Connection":"close","Content-Type":"application/json","User-Agent":"hookwise-harness/1","Content-Length":"58"},"log_id":"<uuid>"}	dispatched	1	\N	<ts>	<ts>
+ <uuid>	<uuid>	hookwise.process_webhook	{"config_id":"cfg-alpha-0000000000000000000000000000000000000000000000000001","data":{"heartbeat":{"status":0},"monitor":{"name":"web-1"}},"request_id":"<uuid>","source_ip":"127.0.0.1","headers":{"Content-Type":"application/json","User-Agent":"hookwise-harness/1","Accept":"*/*","Host":"127.0.0.1:38773","Content-Length":"58"},"log_id":"<uuid>"}	dispatched	1	\N	<ts>	<ts>
  ## table endpoint_tag
  <uuid>	db	<ts>
  <uuid>	newtag	<ts>
  ⋮
  cfg-delta-000000000000000000000000000000000000000000000000000004	Delta archived	fernet(delta-bearer-token-0004)	\N	Bulk board	\N	\N	\N	\N	\N	heartbeat.status	0	1	\N	\N	\N	\N	\N	\N	<ts>	\N	False	False	\N	\N	False	2	\N	False	True	False	OK	\N	\N	\N	\N	False	24	\N	\N	\N	60	True	5	1	300	False	<ts>	\N	60	\N	False	\N	\N	\N	True	True
  cfg-echo-0000000000000000000000000000000000000000000000000000005	Echo rotate	fernet(zYO5k4z6QX7qvig0rZZFLLSbxCsInqNJ1ogWBGUVR-k)	\N	Bulk board	\N	\N	\N	\N	\N	heartbeat.status	0	1	\N	\N	\N	\N	\N	<ts>	<ts>	\N	False	False	\N	\N	False	0	\N	False	True	False	OK	\N	\N	\N	\N	False	24	\N	\N	<last4-ok>	60	True	5	1	300	False	<ts>	\N	60	\N	False	\N	\N	\N	True	True
  ## table webhook_log
- <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}	queued	\N	\N	<ts>	\N	{"Host": "127.0.0.1:[..]", "Connection": "close", "Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Content-Length": "58"}	\N	\N	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
- <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"rejected_body_sha256": "cb755fc252d5f15a58e660e781a8099fa5e0f3d84fba9d0f0356f6020a2cdf99", "rejected_body_bytes": 28, "preview": "{\"heartbeat\": {\"status\": 0}}", "preview_truncated": false}	failed	Missing Bearer Token	\N	<ts>	\N	{"Host": "127.0.0.1:[..]", "Connection": "close", "Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Content-Length": "28"}	\N	0.0	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	<ts>	\N	request_rejected	\N	\N	\N	\N	\N
+ <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}	queued	\N	\N	<ts>	\N	{"Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Accept": "*/*", "Host": "127.0.0.1:38773", "Content-Length": "58"}	\N	\N	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
+ <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"rejected_body_sha256": "cb755fc252d5f15a58e660e781a8099fa5e0f3d84fba9d0f0356f6020a2cdf99", "rejected_body_bytes": 28, "preview": "{\"heartbeat\": {\"status\": 0}}", "preview_truncated": false}	failed	Missing Bearer Token	\N	<ts>	\N	{"Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Accept": "*/*", "Host": "127.0.0.1:38773", "Content-Length": "28"}	\N	0.0	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	<ts>	\N	request_rejected	\N	\N	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	req-0000	{"heartbeat": {"status": 0}, "monitor": {"name": "web-0"}, "msg": "\u00dcn\u00efc\u00f8d\u00e9 \u2713"}	processed	\N	1000	<ts>	create	{"Content-Type": "application/json"}	\N	\N	203.0.113.7	0	\N	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	req-0001	{"heartbeat": {"status": 1}, "monitor": {"name": "web-1"}, "msg": "\u00dcn\u00efc\u00f8d\u00e9 \u2713"}	failed	\N	\N	<ts>	\N	{"Content-Type": "application/json"}	\N	\N	203.0.113.7	0	\N	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	req-0002	{"heartbeat": {"status": 0}, "monitor": {"name": "web-2"}, "msg": "\u00dcn\u00efc\u00f8d\u00e9 \u2713"}	dlq	\N	\N	<ts>	\N	{"Content-Type": "application/json"}	\N	\N	203.0.113.7	0	\N	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
  ⋮
  hookwise:user-sessions:[..] set expiring ["OhC8y2r430-aMBrUptIIh8vPavtwh3oxprczk6MAsCw"]
  hookwise:user-sessions:[..] set expiring ["MWhvYLqcs91atC1oyuaEJ46XxnwGJktwiuxtdjZf5BM"]
  ## queued jobs
- {"args": ["cfg-alpha-0000000000000000000000000000000000000000000000000001", {"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}, "[..]"], "kwargs": {"headers": {"Connection": "close", "Content-Length": "58", "Content-Type": "application/json", "Host": "127.0.0.1:[..]", "User-Agent": "hookwise-harness/1"}, "log_id": "[..]", "source_ip": "127.0.0.1"}, "task": "hookwise.process_webhook"}
+ {"args": ["cfg-alpha-0000000000000000000000000000000000000000000000000001", {"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}, "[..]"], "kwargs": {"headers": {"Accept": "*/*", "Content-Length": "58", "Content-Type": "application/json", "Host": "127.0.0.1:38773", "User-Agent": "hookwise-harness/1"}, "log_id": "[..]", "source_ip": "127.0.0.1"}, "task": "hookwise.process_webhook"}
```

### 297-reorder-null-unknown

Arguments: `POST /endpoint/reorder`

at effects, line 54, column 237, char 6046: expected "….1\",\"headers\":{\"⟨H⟩ost\":\"127.0.0.1:", got "….1\",\"headers\":{\"⟨C⟩ontent-Type\":\"ap…"

effects:

```diff
  ⋮
  <uuid>	Charlie SOC	\N	cfg-charlie-0000000000000000000000000000000000000000000000000003	ACME	fernet(https://soc.example.com/hook)	$.score	5.0	\N	\N	True	<ts>	1	\N	hookwise	\N	$.severity	high	
  ## table customer_webhook_delivery
  ## table delivery_outbox
- <uuid>	<uuid>	hookwise.process_webhook	{"config_id":"cfg-alpha-0000000000000000000000000000000000000000000000000001","data":{"heartbeat":{"status":0},"monitor":{"name":"web-1"}},"request_id":"<uuid>","source_ip":"127.0.0.1","headers":{"Host":"127.0.0.1:[..]","Connection":"close","Content-Type":"application/json","User-Agent":"hookwise-harness/1","Content-Length":"58"},"log_id":"<uuid>"}	dispatched	1	\N	<ts>	<ts>
+ <uuid>	<uuid>	hookwise.process_webhook	{"config_id":"cfg-alpha-0000000000000000000000000000000000000000000000000001","data":{"heartbeat":{"status":0},"monitor":{"name":"web-1"}},"request_id":"<uuid>","source_ip":"127.0.0.1","headers":{"Content-Type":"application/json","User-Agent":"hookwise-harness/1","Accept":"*/*","Host":"127.0.0.1:38773","Content-Length":"58"},"log_id":"<uuid>"}	dispatched	1	\N	<ts>	<ts>
  ## table endpoint_tag
  <uuid>	db	<ts>
  <uuid>	newtag	<ts>
  ⋮
  cfg-delta-000000000000000000000000000000000000000000000000000004	Delta archived	fernet(delta-bearer-token-0004)	\N	Bulk board	\N	\N	\N	\N	\N	heartbeat.status	0	1	\N	\N	\N	\N	\N	\N	<ts>	\N	False	False	\N	\N	False	2	\N	False	True	False	OK	\N	\N	\N	\N	False	24	\N	\N	\N	60	True	5	1	300	False	<ts>	\N	60	\N	False	\N	\N	\N	True	True
  cfg-echo-0000000000000000000000000000000000000000000000000000005	Echo rotate	fernet(zYO5k4z6QX7qvig0rZZFLLSbxCsInqNJ1ogWBGUVR-k)	\N	Bulk board	\N	\N	\N	\N	\N	heartbeat.status	0	1	\N	\N	\N	\N	\N	<ts>	<ts>	\N	False	False	\N	\N	False	0	\N	False	True	False	OK	\N	\N	\N	\N	False	24	\N	\N	<last4-ok>	60	True	5	1	300	False	<ts>	\N	60	\N	False	\N	\N	\N	True	True
  ## table webhook_log
- <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}	queued	\N	\N	<ts>	\N	{"Host": "127.0.0.1:[..]", "Connection": "close", "Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Content-Length": "58"}	\N	\N	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
- <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"rejected_body_sha256": "cb755fc252d5f15a58e660e781a8099fa5e0f3d84fba9d0f0356f6020a2cdf99", "rejected_body_bytes": 28, "preview": "{\"heartbeat\": {\"status\": 0}}", "preview_truncated": false}	failed	Missing Bearer Token	\N	<ts>	\N	{"Host": "127.0.0.1:[..]", "Connection": "close", "Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Content-Length": "28"}	\N	0.0	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	<ts>	\N	request_rejected	\N	\N	\N	\N	\N
+ <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}	queued	\N	\N	<ts>	\N	{"Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Accept": "*/*", "Host": "127.0.0.1:38773", "Content-Length": "58"}	\N	\N	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
+ <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"rejected_body_sha256": "cb755fc252d5f15a58e660e781a8099fa5e0f3d84fba9d0f0356f6020a2cdf99", "rejected_body_bytes": 28, "preview": "{\"heartbeat\": {\"status\": 0}}", "preview_truncated": false}	failed	Missing Bearer Token	\N	<ts>	\N	{"Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Accept": "*/*", "Host": "127.0.0.1:38773", "Content-Length": "28"}	\N	0.0	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	<ts>	\N	request_rejected	\N	\N	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	req-0000	{"heartbeat": {"status": 0}, "monitor": {"name": "web-0"}, "msg": "\u00dcn\u00efc\u00f8d\u00e9 \u2713"}	processed	\N	1000	<ts>	create	{"Content-Type": "application/json"}	\N	\N	203.0.113.7	0	\N	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	req-0001	{"heartbeat": {"status": 1}, "monitor": {"name": "web-1"}, "msg": "\u00dcn\u00efc\u00f8d\u00e9 \u2713"}	failed	\N	\N	<ts>	\N	{"Content-Type": "application/json"}	\N	\N	203.0.113.7	0	\N	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	req-0002	{"heartbeat": {"status": 0}, "monitor": {"name": "web-2"}, "msg": "\u00dcn\u00efc\u00f8d\u00e9 \u2713"}	dlq	\N	\N	<ts>	\N	{"Content-Type": "application/json"}	\N	\N	203.0.113.7	0	\N	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
  ⋮
  hookwise:user-sessions:[..] set expiring ["OhC8y2r430-aMBrUptIIh8vPavtwh3oxprczk6MAsCw"]
  hookwise:user-sessions:[..] set expiring ["MWhvYLqcs91atC1oyuaEJ46XxnwGJktwiuxtdjZf5BM"]
  ## queued jobs
- {"args": ["cfg-alpha-0000000000000000000000000000000000000000000000000001", {"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}, "[..]"], "kwargs": {"headers": {"Connection": "close", "Content-Length": "58", "Content-Type": "application/json", "Host": "127.0.0.1:[..]", "User-Agent": "hookwise-harness/1"}, "log_id": "[..]", "source_ip": "127.0.0.1"}, "task": "hookwise.process_webhook"}
+ {"args": ["cfg-alpha-0000000000000000000000000000000000000000000000000001", {"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}, "[..]"], "kwargs": {"headers": {"Accept": "*/*", "Content-Length": "58", "Content-Type": "application/json", "Host": "127.0.0.1:38773", "User-Agent": "hookwise-harness/1"}, "log_id": "[..]", "source_ip": "127.0.0.1"}, "task": "hookwise.process_webhook"}
```

### 298-edit-stale-placeholder

Arguments: `POST /endpoint/edit/cfg-echo-0000000000000000000000000000000000000000000000000000005`

at effects, line 54, column 237, char 6046: expected "….1\",\"headers\":{\"⟨H⟩ost\":\"127.0.0.1:", got "….1\",\"headers\":{\"⟨C⟩ontent-Type\":\"ap…"

effects:

```diff
  ⋮
  <uuid>	Charlie SOC	\N	cfg-charlie-0000000000000000000000000000000000000000000000000003	ACME	fernet(https://soc.example.com/hook)	$.score	5.0	\N	\N	True	<ts>	1	\N	hookwise	\N	$.severity	high	
  ## table customer_webhook_delivery
  ## table delivery_outbox
- <uuid>	<uuid>	hookwise.process_webhook	{"config_id":"cfg-alpha-0000000000000000000000000000000000000000000000000001","data":{"heartbeat":{"status":0},"monitor":{"name":"web-1"}},"request_id":"<uuid>","source_ip":"127.0.0.1","headers":{"Host":"127.0.0.1:[..]","Connection":"close","Content-Type":"application/json","User-Agent":"hookwise-harness/1","Content-Length":"58"},"log_id":"<uuid>"}	dispatched	1	\N	<ts>	<ts>
+ <uuid>	<uuid>	hookwise.process_webhook	{"config_id":"cfg-alpha-0000000000000000000000000000000000000000000000000001","data":{"heartbeat":{"status":0},"monitor":{"name":"web-1"}},"request_id":"<uuid>","source_ip":"127.0.0.1","headers":{"Content-Type":"application/json","User-Agent":"hookwise-harness/1","Accept":"*/*","Host":"127.0.0.1:38773","Content-Length":"58"},"log_id":"<uuid>"}	dispatched	1	\N	<ts>	<ts>
  ## table endpoint_tag
  <uuid>	db	<ts>
  <uuid>	newtag	<ts>
  ⋮
  cfg-delta-000000000000000000000000000000000000000000000000000004	Delta archived	fernet(delta-bearer-token-0004)	\N	Bulk board	\N	\N	\N	\N	\N	heartbeat.status	0	1	\N	\N	\N	\N	\N	\N	<ts>	\N	False	False	\N	\N	False	2	\N	False	True	False	OK	\N	\N	\N	\N	False	24	\N	\N	\N	60	True	5	1	300	False	<ts>	\N	60	\N	False	\N	\N	\N	True	True
  cfg-echo-0000000000000000000000000000000000000000000000000000005	Echo rotate	fernet(zYO5k4z6QX7qvig0rZZFLLSbxCsInqNJ1ogWBGUVR-k)	\N	Bulk board	\N	\N	\N	\N	\N	heartbeat.status	0	1	\N	\N	\N	\N	\N	<ts>	<ts>	\N	False	False	\N	\N	False	0	\N	False	True	False	OK	\N	\N	\N	\N	False	24	\N	\N	<last4-ok>	60	True	5	1	300	False	<ts>	\N	60	\N	False	\N	\N	\N	True	True
  ## table webhook_log
- <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}	queued	\N	\N	<ts>	\N	{"Host": "127.0.0.1:[..]", "Connection": "close", "Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Content-Length": "58"}	\N	\N	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
- <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"rejected_body_sha256": "cb755fc252d5f15a58e660e781a8099fa5e0f3d84fba9d0f0356f6020a2cdf99", "rejected_body_bytes": 28, "preview": "{\"heartbeat\": {\"status\": 0}}", "preview_truncated": false}	failed	Missing Bearer Token	\N	<ts>	\N	{"Host": "127.0.0.1:[..]", "Connection": "close", "Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Content-Length": "28"}	\N	0.0	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	<ts>	\N	request_rejected	\N	\N	\N	\N	\N
+ <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}	queued	\N	\N	<ts>	\N	{"Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Accept": "*/*", "Host": "127.0.0.1:38773", "Content-Length": "58"}	\N	\N	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
+ <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"rejected_body_sha256": "cb755fc252d5f15a58e660e781a8099fa5e0f3d84fba9d0f0356f6020a2cdf99", "rejected_body_bytes": 28, "preview": "{\"heartbeat\": {\"status\": 0}}", "preview_truncated": false}	failed	Missing Bearer Token	\N	<ts>	\N	{"Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Accept": "*/*", "Host": "127.0.0.1:38773", "Content-Length": "28"}	\N	0.0	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	<ts>	\N	request_rejected	\N	\N	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	req-0000	{"heartbeat": {"status": 0}, "monitor": {"name": "web-0"}, "msg": "\u00dcn\u00efc\u00f8d\u00e9 \u2713"}	processed	\N	1000	<ts>	create	{"Content-Type": "application/json"}	\N	\N	203.0.113.7	0	\N	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	req-0001	{"heartbeat": {"status": 1}, "monitor": {"name": "web-1"}, "msg": "\u00dcn\u00efc\u00f8d\u00e9 \u2713"}	failed	\N	\N	<ts>	\N	{"Content-Type": "application/json"}	\N	\N	203.0.113.7	0	\N	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	req-0002	{"heartbeat": {"status": 0}, "monitor": {"name": "web-2"}, "msg": "\u00dcn\u00efc\u00f8d\u00e9 \u2713"}	dlq	\N	\N	<ts>	\N	{"Content-Type": "application/json"}	\N	\N	203.0.113.7	0	\N	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
  ⋮
  hookwise:user-sessions:[..] set expiring ["OhC8y2r430-aMBrUptIIh8vPavtwh3oxprczk6MAsCw"]
  hookwise:user-sessions:[..] set expiring ["MWhvYLqcs91atC1oyuaEJ46XxnwGJktwiuxtdjZf5BM"]
  ## queued jobs
- {"args": ["cfg-alpha-0000000000000000000000000000000000000000000000000001", {"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}, "[..]"], "kwargs": {"headers": {"Connection": "close", "Content-Length": "58", "Content-Type": "application/json", "Host": "127.0.0.1:[..]", "User-Agent": "hookwise-harness/1"}, "log_id": "[..]", "source_ip": "127.0.0.1"}, "task": "hookwise.process_webhook"}
+ {"args": ["cfg-alpha-0000000000000000000000000000000000000000000000000001", {"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}, "[..]"], "kwargs": {"headers": {"Accept": "*/*", "Content-Length": "58", "Content-Type": "application/json", "Host": "127.0.0.1:38773", "User-Agent": "hookwise-harness/1"}, "log_id": "[..]", "source_ip": "127.0.0.1"}, "task": "hookwise.process_webhook"}
```

### 999-unknown-route

Arguments: `GET /does-not-exist`

at effects, line 54, column 237, char 6046: expected "….1\",\"headers\":{\"⟨H⟩ost\":\"127.0.0.1:", got "….1\",\"headers\":{\"⟨C⟩ontent-Type\":\"ap…"

effects:

```diff
  ⋮
  <uuid>	Charlie SOC	\N	cfg-charlie-0000000000000000000000000000000000000000000000000003	ACME	fernet(https://soc.example.com/hook)	$.score	5.0	\N	\N	True	<ts>	1	\N	hookwise	\N	$.severity	high	
  ## table customer_webhook_delivery
  ## table delivery_outbox
- <uuid>	<uuid>	hookwise.process_webhook	{"config_id":"cfg-alpha-0000000000000000000000000000000000000000000000000001","data":{"heartbeat":{"status":0},"monitor":{"name":"web-1"}},"request_id":"<uuid>","source_ip":"127.0.0.1","headers":{"Host":"127.0.0.1:[..]","Connection":"close","Content-Type":"application/json","User-Agent":"hookwise-harness/1","Content-Length":"58"},"log_id":"<uuid>"}	dispatched	1	\N	<ts>	<ts>
+ <uuid>	<uuid>	hookwise.process_webhook	{"config_id":"cfg-alpha-0000000000000000000000000000000000000000000000000001","data":{"heartbeat":{"status":0},"monitor":{"name":"web-1"}},"request_id":"<uuid>","source_ip":"127.0.0.1","headers":{"Content-Type":"application/json","User-Agent":"hookwise-harness/1","Accept":"*/*","Host":"127.0.0.1:38773","Content-Length":"58"},"log_id":"<uuid>"}	dispatched	1	\N	<ts>	<ts>
  ## table endpoint_tag
  <uuid>	db	<ts>
  <uuid>	newtag	<ts>
  ⋮
  cfg-delta-000000000000000000000000000000000000000000000000000004	Delta archived	fernet(delta-bearer-token-0004)	\N	Bulk board	\N	\N	\N	\N	\N	heartbeat.status	0	1	\N	\N	\N	\N	\N	\N	<ts>	\N	False	False	\N	\N	False	2	\N	False	True	False	OK	\N	\N	\N	\N	False	24	\N	\N	\N	60	True	5	1	300	False	<ts>	\N	60	\N	False	\N	\N	\N	True	True
  cfg-echo-0000000000000000000000000000000000000000000000000000005	Echo rotate	fernet(zYO5k4z6QX7qvig0rZZFLLSbxCsInqNJ1ogWBGUVR-k)	\N	Bulk board	\N	\N	\N	\N	\N	heartbeat.status	0	1	\N	\N	\N	\N	\N	<ts>	<ts>	\N	False	False	\N	\N	False	0	\N	False	True	False	OK	\N	\N	\N	\N	False	24	\N	\N	<last4-ok>	60	True	5	1	300	False	<ts>	\N	60	\N	False	\N	\N	\N	True	True
  ## table webhook_log
- <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}	queued	\N	\N	<ts>	\N	{"Host": "127.0.0.1:[..]", "Connection": "close", "Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Content-Length": "58"}	\N	\N	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
- <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"rejected_body_sha256": "cb755fc252d5f15a58e660e781a8099fa5e0f3d84fba9d0f0356f6020a2cdf99", "rejected_body_bytes": 28, "preview": "{\"heartbeat\": {\"status\": 0}}", "preview_truncated": false}	failed	Missing Bearer Token	\N	<ts>	\N	{"Host": "127.0.0.1:[..]", "Connection": "close", "Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Content-Length": "28"}	\N	0.0	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	<ts>	\N	request_rejected	\N	\N	\N	\N	\N
+ <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}	queued	\N	\N	<ts>	\N	{"Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Accept": "*/*", "Host": "127.0.0.1:38773", "Content-Length": "58"}	\N	\N	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
+ <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	<uuid>	{"rejected_body_sha256": "cb755fc252d5f15a58e660e781a8099fa5e0f3d84fba9d0f0356f6020a2cdf99", "rejected_body_bytes": 28, "preview": "{\"heartbeat\": {\"status\": 0}}", "preview_truncated": false}	failed	Missing Bearer Token	\N	<ts>	\N	{"Content-Type": "application/json", "User-Agent": "hookwise-harness/1", "Accept": "*/*", "Host": "127.0.0.1:38773", "Content-Length": "28"}	\N	0.0	127.0.0.1	0	<uuid>	<ts>	<ts>	\N	\N	\N	<ts>	\N	request_rejected	\N	\N	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	req-0000	{"heartbeat": {"status": 0}, "monitor": {"name": "web-0"}, "msg": "\u00dcn\u00efc\u00f8d\u00e9 \u2713"}	processed	\N	1000	<ts>	create	{"Content-Type": "application/json"}	\N	\N	203.0.113.7	0	\N	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	req-0001	{"heartbeat": {"status": 1}, "monitor": {"name": "web-1"}, "msg": "\u00dcn\u00efc\u00f8d\u00e9 \u2713"}	failed	\N	\N	<ts>	\N	{"Content-Type": "application/json"}	\N	\N	203.0.113.7	0	\N	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	req-0002	{"heartbeat": {"status": 0}, "monitor": {"name": "web-2"}, "msg": "\u00dcn\u00efc\u00f8d\u00e9 \u2713"}	dlq	\N	\N	<ts>	\N	{"Content-Type": "application/json"}	\N	\N	203.0.113.7	0	\N	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
  ⋮
  hookwise:user-sessions:[..] set expiring ["OhC8y2r430-aMBrUptIIh8vPavtwh3oxprczk6MAsCw"]
  hookwise:user-sessions:[..] set expiring ["MWhvYLqcs91atC1oyuaEJ46XxnwGJktwiuxtdjZf5BM"]
  ## queued jobs
- {"args": ["cfg-alpha-0000000000000000000000000000000000000000000000000001", {"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}, "[..]"], "kwargs": {"headers": {"Connection": "close", "Content-Length": "58", "Content-Type": "application/json", "Host": "127.0.0.1:[..]", "User-Agent": "hookwise-harness/1"}, "log_id": "[..]", "source_ip": "127.0.0.1"}, "task": "hookwise.process_webhook"}
+ {"args": ["cfg-alpha-0000000000000000000000000000000000000000000000000001", {"heartbeat": {"status": 0}, "monitor": {"name": "web-1"}}, "[..]"], "kwargs": {"headers": {"Accept": "*/*", "Content-Length": "58", "Content-Type": "application/json", "Host": "127.0.0.1:38773", "User-Agent": "hookwise-harness/1"}, "log_id": "[..]", "source_ip": "127.0.0.1"}, "task": "hookwise.process_webhook"}
```
