# App replay

Build: `/src/rust/app/target/debug/run-original`

Passed: 574/591

Fallback rate: 0.0% (0/591 cases answered by the original)

## Distinct differences

| Cases | Id | Where | Kind |
| ---: | --- | --- | --- |
| 17 | `e636aa60` | `effects` | lines missing |

## Failing cases

### 374-replay-api-rule

Arguments: `POST /api/logs/00000000-0000-4000-8000-000000000301/replay`

at effects (lines missing), line 253, length 34278 expected, 34768 got

effects:

```diff
  ⋮
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	replay_1796082060847_35d640a3_hist-req-301_retry	{"api_key": "s3cr3t", "score": 100.0, "nested": {"Password": "x", "ok": [1, 2.5]}, "name": "Zo\u00eb"}	queued	\N	\N	<ts>	\N	\N	\N	\N	\N	0	corr-0301	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	<uuid>	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	replay_1796082062360_736e7479_hist-req-304_edited	{"monitor": {"name": "edited", "token": "t"}, "n": 1.0, "u": "\u00fc"}	queued	\N	\N	<ts>	\N	\N	\N	\N	\N	0	hist-req-304	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	<uuid>	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	replay_1796082065741_9cd04f48_hist-req-303_dlq	{"monitor": {"name": "db-1"}, "heartbeat": {"status": 0}}	queued	\N	\N	<ts>	\N	\N	\N	\N	\N	0	hist-req-303	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	<uuid>	\N	\N	\N
- <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	replay_[..]_hist-req	{"monitor": {"name": "web-9"}}	queued	\N	\N	<ts>	\N	\N	\N	\N	\N	0	hist-req-304	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	<uuid>	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	replay_1796082068_48a0dd73_hist-req	{"api_key": "s3cr3t", "score": 100.0, "nested": {"Password": "x", "ok": [1, 2.5]}, "name": "Zo\u00eb"}	queued	\N	\N	<ts>	\N	\N	\N	\N	\N	0	corr-0301	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	<uuid>	\N	\N	\N
+ <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	replay_1796082068_48d00cb8_hist-req	{"monitor": {"name": "web-9"}}	queued	\N	\N	<ts>	\N	\N	\N	\N	\N	0	hist-req-304	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	<uuid>	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	req-0000	{"heartbeat": {"status": 0}, "monitor": {"name": "web-0"}, "msg": "\u00dcn\u00efc\u00f8d\u00e9 \u2713"}	processed	\N	1000	<ts>	create	{"Content-Type": "application/json"}	\N	\N	203.0.113.7	0	\N	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	req-0001	{"heartbeat": {"status": 1}, "monitor": {"name": "web-1"}, "msg": "\u00dcn\u00efc\u00f8d\u00e9 \u2713"}	failed	\N	\N	<ts>	\N	{"Content-Type": "application/json"}	\N	\N	203.0.113.7	0	\N	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	req-0002	{"heartbeat": {"status": 0}, "monitor": {"name": "web-2"}, "msg": "\u00dcn\u00efc\u00f8d\u00e9 \u2713"}	dlq	\N	\N	<ts>	\N	{"Content-Type": "application/json"}	\N	\N	203.0.113.7	0	\N	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
  ⋮
```

### 375-replay-paused

Arguments: `POST /history/replay/00000000-0000-4000-8000-000000000305`

at effects (lines missing), line 253, length 34278 expected, 34768 got

effects:

```diff
  ⋮
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	replay_1796082060847_35d640a3_hist-req-301_retry	{"api_key": "s3cr3t", "score": 100.0, "nested": {"Password": "x", "ok": [1, 2.5]}, "name": "Zo\u00eb"}	queued	\N	\N	<ts>	\N	\N	\N	\N	\N	0	corr-0301	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	<uuid>	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	replay_1796082062360_736e7479_hist-req-304_edited	{"monitor": {"name": "edited", "token": "t"}, "n": 1.0, "u": "\u00fc"}	queued	\N	\N	<ts>	\N	\N	\N	\N	\N	0	hist-req-304	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	<uuid>	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	replay_1796082065741_9cd04f48_hist-req-303_dlq	{"monitor": {"name": "db-1"}, "heartbeat": {"status": 0}}	queued	\N	\N	<ts>	\N	\N	\N	\N	\N	0	hist-req-303	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	<uuid>	\N	\N	\N
- <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	replay_[..]_hist-req	{"monitor": {"name": "web-9"}}	queued	\N	\N	<ts>	\N	\N	\N	\N	\N	0	hist-req-304	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	<uuid>	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	replay_1796082068_48a0dd73_hist-req	{"api_key": "s3cr3t", "score": 100.0, "nested": {"Password": "x", "ok": [1, 2.5]}, "name": "Zo\u00eb"}	queued	\N	\N	<ts>	\N	\N	\N	\N	\N	0	corr-0301	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	<uuid>	\N	\N	\N
+ <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	replay_1796082068_48d00cb8_hist-req	{"monitor": {"name": "web-9"}}	queued	\N	\N	<ts>	\N	\N	\N	\N	\N	0	hist-req-304	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	<uuid>	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	req-0000	{"heartbeat": {"status": 0}, "monitor": {"name": "web-0"}, "msg": "\u00dcn\u00efc\u00f8d\u00e9 \u2713"}	processed	\N	1000	<ts>	create	{"Content-Type": "application/json"}	\N	\N	203.0.113.7	0	\N	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	req-0001	{"heartbeat": {"status": 1}, "monitor": {"name": "web-1"}, "msg": "\u00dcn\u00efc\u00f8d\u00e9 \u2713"}	failed	\N	\N	<ts>	\N	{"Content-Type": "application/json"}	\N	\N	203.0.113.7	0	\N	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	req-0002	{"heartbeat": {"status": 0}, "monitor": {"name": "web-2"}, "msg": "\u00dcn\u00efc\u00f8d\u00e9 \u2713"}	dlq	\N	\N	<ts>	\N	{"Content-Type": "application/json"}	\N	\N	203.0.113.7	0	\N	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
  ⋮
```

### 376-replay-badjson

Arguments: `POST /history/replay/00000000-0000-4000-8000-000000000302`

at effects (lines missing), line 253, length 34278 expected, 34768 got

effects:

```diff
  ⋮
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	replay_1796082060847_35d640a3_hist-req-301_retry	{"api_key": "s3cr3t", "score": 100.0, "nested": {"Password": "x", "ok": [1, 2.5]}, "name": "Zo\u00eb"}	queued	\N	\N	<ts>	\N	\N	\N	\N	\N	0	corr-0301	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	<uuid>	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	replay_1796082062360_736e7479_hist-req-304_edited	{"monitor": {"name": "edited", "token": "t"}, "n": 1.0, "u": "\u00fc"}	queued	\N	\N	<ts>	\N	\N	\N	\N	\N	0	hist-req-304	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	<uuid>	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	replay_1796082065741_9cd04f48_hist-req-303_dlq	{"monitor": {"name": "db-1"}, "heartbeat": {"status": 0}}	queued	\N	\N	<ts>	\N	\N	\N	\N	\N	0	hist-req-303	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	<uuid>	\N	\N	\N
- <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	replay_[..]_hist-req	{"monitor": {"name": "web-9"}}	queued	\N	\N	<ts>	\N	\N	\N	\N	\N	0	hist-req-304	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	<uuid>	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	replay_1796082068_48a0dd73_hist-req	{"api_key": "s3cr3t", "score": 100.0, "nested": {"Password": "x", "ok": [1, 2.5]}, "name": "Zo\u00eb"}	queued	\N	\N	<ts>	\N	\N	\N	\N	\N	0	corr-0301	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	<uuid>	\N	\N	\N
+ <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	replay_1796082068_48d00cb8_hist-req	{"monitor": {"name": "web-9"}}	queued	\N	\N	<ts>	\N	\N	\N	\N	\N	0	hist-req-304	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	<uuid>	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	req-0000	{"heartbeat": {"status": 0}, "monitor": {"name": "web-0"}, "msg": "\u00dcn\u00efc\u00f8d\u00e9 \u2713"}	processed	\N	1000	<ts>	create	{"Content-Type": "application/json"}	\N	\N	203.0.113.7	0	\N	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	req-0001	{"heartbeat": {"status": 1}, "monitor": {"name": "web-1"}, "msg": "\u00dcn\u00efc\u00f8d\u00e9 \u2713"}	failed	\N	\N	<ts>	\N	{"Content-Type": "application/json"}	\N	\N	203.0.113.7	0	\N	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	req-0002	{"heartbeat": {"status": 0}, "monitor": {"name": "web-2"}, "msg": "\u00dcn\u00efc\u00f8d\u00e9 \u2713"}	dlq	\N	\N	<ts>	\N	{"Content-Type": "application/json"}	\N	\N	203.0.113.7	0	\N	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
  ⋮
```

### 377-replay-404

Arguments: `POST /api/logs/nope/replay`

at effects (lines missing), line 253, length 34278 expected, 34768 got

effects:

```diff
  ⋮
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	replay_1796082060847_35d640a3_hist-req-301_retry	{"api_key": "s3cr3t", "score": 100.0, "nested": {"Password": "x", "ok": [1, 2.5]}, "name": "Zo\u00eb"}	queued	\N	\N	<ts>	\N	\N	\N	\N	\N	0	corr-0301	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	<uuid>	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	replay_1796082062360_736e7479_hist-req-304_edited	{"monitor": {"name": "edited", "token": "t"}, "n": 1.0, "u": "\u00fc"}	queued	\N	\N	<ts>	\N	\N	\N	\N	\N	0	hist-req-304	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	<uuid>	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	replay_1796082065741_9cd04f48_hist-req-303_dlq	{"monitor": {"name": "db-1"}, "heartbeat": {"status": 0}}	queued	\N	\N	<ts>	\N	\N	\N	\N	\N	0	hist-req-303	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	<uuid>	\N	\N	\N
- <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	replay_[..]_hist-req	{"monitor": {"name": "web-9"}}	queued	\N	\N	<ts>	\N	\N	\N	\N	\N	0	hist-req-304	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	<uuid>	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	replay_1796082068_48a0dd73_hist-req	{"api_key": "s3cr3t", "score": 100.0, "nested": {"Password": "x", "ok": [1, 2.5]}, "name": "Zo\u00eb"}	queued	\N	\N	<ts>	\N	\N	\N	\N	\N	0	corr-0301	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	<uuid>	\N	\N	\N
+ <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	replay_1796082068_48d00cb8_hist-req	{"monitor": {"name": "web-9"}}	queued	\N	\N	<ts>	\N	\N	\N	\N	\N	0	hist-req-304	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	<uuid>	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	req-0000	{"heartbeat": {"status": 0}, "monitor": {"name": "web-0"}, "msg": "\u00dcn\u00efc\u00f8d\u00e9 \u2713"}	processed	\N	1000	<ts>	create	{"Content-Type": "application/json"}	\N	\N	203.0.113.7	0	\N	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	req-0001	{"heartbeat": {"status": 1}, "monitor": {"name": "web-1"}, "msg": "\u00dcn\u00efc\u00f8d\u00e9 \u2713"}	failed	\N	\N	<ts>	\N	{"Content-Type": "application/json"}	\N	\N	203.0.113.7	0	\N	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	req-0002	{"heartbeat": {"status": 0}, "monitor": {"name": "web-2"}, "msg": "\u00dcn\u00efc\u00f8d\u00e9 \u2713"}	dlq	\N	\N	<ts>	\N	{"Content-Type": "application/json"}	\N	\N	203.0.113.7	0	\N	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
  ⋮
```

### 378-replay-viewer

Arguments: `POST /history/replay/00000000-0000-4000-8000-000000000304`

at effects (lines missing), line 254, length 34366 expected, 34856 got

effects:

```diff
  ⋮
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	replay_1796082060847_35d640a3_hist-req-301_retry	{"api_key": "s3cr3t", "score": 100.0, "nested": {"Password": "x", "ok": [1, 2.5]}, "name": "Zo\u00eb"}	queued	\N	\N	<ts>	\N	\N	\N	\N	\N	0	corr-0301	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	<uuid>	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	replay_1796082062360_736e7479_hist-req-304_edited	{"monitor": {"name": "edited", "token": "t"}, "n": 1.0, "u": "\u00fc"}	queued	\N	\N	<ts>	\N	\N	\N	\N	\N	0	hist-req-304	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	<uuid>	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	replay_1796082065741_9cd04f48_hist-req-303_dlq	{"monitor": {"name": "db-1"}, "heartbeat": {"status": 0}}	queued	\N	\N	<ts>	\N	\N	\N	\N	\N	0	hist-req-303	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	<uuid>	\N	\N	\N
- <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	replay_[..]_hist-req	{"monitor": {"name": "web-9"}}	queued	\N	\N	<ts>	\N	\N	\N	\N	\N	0	hist-req-304	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	<uuid>	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	replay_1796082068_48a0dd73_hist-req	{"api_key": "s3cr3t", "score": 100.0, "nested": {"Password": "x", "ok": [1, 2.5]}, "name": "Zo\u00eb"}	queued	\N	\N	<ts>	\N	\N	\N	\N	\N	0	corr-0301	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	<uuid>	\N	\N	\N
+ <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	replay_1796082068_48d00cb8_hist-req	{"monitor": {"name": "web-9"}}	queued	\N	\N	<ts>	\N	\N	\N	\N	\N	0	hist-req-304	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	<uuid>	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	req-0000	{"heartbeat": {"status": 0}, "monitor": {"name": "web-0"}, "msg": "\u00dcn\u00efc\u00f8d\u00e9 \u2713"}	processed	\N	1000	<ts>	create	{"Content-Type": "application/json"}	\N	\N	203.0.113.7	0	\N	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	req-0001	{"heartbeat": {"status": 1}, "monitor": {"name": "web-1"}, "msg": "\u00dcn\u00efc\u00f8d\u00e9 \u2713"}	failed	\N	\N	<ts>	\N	{"Content-Type": "application/json"}	\N	\N	203.0.113.7	0	\N	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	req-0002	{"heartbeat": {"status": 0}, "monitor": {"name": "web-2"}, "msg": "\u00dcn\u00efc\u00f8d\u00e9 \u2713"}	dlq	\N	\N	<ts>	\N	{"Content-Type": "application/json"}	\N	\N	203.0.113.7	0	\N	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
  ⋮
```

### 379-replay-anon

Arguments: `POST /api/logs/00000000-0000-4000-8000-000000000304/replay`

at effects (lines missing), line 254, length 34366 expected, 34856 got

effects:

```diff
  ⋮
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	replay_1796082060847_35d640a3_hist-req-301_retry	{"api_key": "s3cr3t", "score": 100.0, "nested": {"Password": "x", "ok": [1, 2.5]}, "name": "Zo\u00eb"}	queued	\N	\N	<ts>	\N	\N	\N	\N	\N	0	corr-0301	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	<uuid>	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	replay_1796082062360_736e7479_hist-req-304_edited	{"monitor": {"name": "edited", "token": "t"}, "n": 1.0, "u": "\u00fc"}	queued	\N	\N	<ts>	\N	\N	\N	\N	\N	0	hist-req-304	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	<uuid>	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	replay_1796082065741_9cd04f48_hist-req-303_dlq	{"monitor": {"name": "db-1"}, "heartbeat": {"status": 0}}	queued	\N	\N	<ts>	\N	\N	\N	\N	\N	0	hist-req-303	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	<uuid>	\N	\N	\N
- <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	replay_[..]_hist-req	{"monitor": {"name": "web-9"}}	queued	\N	\N	<ts>	\N	\N	\N	\N	\N	0	hist-req-304	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	<uuid>	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	replay_1796082068_48a0dd73_hist-req	{"api_key": "s3cr3t", "score": 100.0, "nested": {"Password": "x", "ok": [1, 2.5]}, "name": "Zo\u00eb"}	queued	\N	\N	<ts>	\N	\N	\N	\N	\N	0	corr-0301	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	<uuid>	\N	\N	\N
+ <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	replay_1796082068_48d00cb8_hist-req	{"monitor": {"name": "web-9"}}	queued	\N	\N	<ts>	\N	\N	\N	\N	\N	0	hist-req-304	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	<uuid>	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	req-0000	{"heartbeat": {"status": 0}, "monitor": {"name": "web-0"}, "msg": "\u00dcn\u00efc\u00f8d\u00e9 \u2713"}	processed	\N	1000	<ts>	create	{"Content-Type": "application/json"}	\N	\N	203.0.113.7	0	\N	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	req-0001	{"heartbeat": {"status": 1}, "monitor": {"name": "web-1"}, "msg": "\u00dcn\u00efc\u00f8d\u00e9 \u2713"}	failed	\N	\N	<ts>	\N	{"Content-Type": "application/json"}	\N	\N	203.0.113.7	0	\N	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	req-0002	{"heartbeat": {"status": 0}, "monitor": {"name": "web-2"}, "msg": "\u00dcn\u00efc\u00f8d\u00e9 \u2713"}	dlq	\N	\N	<ts>	\N	{"Content-Type": "application/json"}	\N	\N	203.0.113.7	0	\N	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
  ⋮
```

### 380-bulk-empty

Arguments: `POST /history/bulk-delete`

at effects (lines missing), line 254, length 34366 expected, 34856 got

effects:

```diff
  ⋮
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	replay_1796082060847_35d640a3_hist-req-301_retry	{"api_key": "s3cr3t", "score": 100.0, "nested": {"Password": "x", "ok": [1, 2.5]}, "name": "Zo\u00eb"}	queued	\N	\N	<ts>	\N	\N	\N	\N	\N	0	corr-0301	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	<uuid>	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	replay_1796082062360_736e7479_hist-req-304_edited	{"monitor": {"name": "edited", "token": "t"}, "n": 1.0, "u": "\u00fc"}	queued	\N	\N	<ts>	\N	\N	\N	\N	\N	0	hist-req-304	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	<uuid>	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	replay_1796082065741_9cd04f48_hist-req-303_dlq	{"monitor": {"name": "db-1"}, "heartbeat": {"status": 0}}	queued	\N	\N	<ts>	\N	\N	\N	\N	\N	0	hist-req-303	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	<uuid>	\N	\N	\N
- <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	replay_[..]_hist-req	{"monitor": {"name": "web-9"}}	queued	\N	\N	<ts>	\N	\N	\N	\N	\N	0	hist-req-304	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	<uuid>	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	replay_1796082068_48a0dd73_hist-req	{"api_key": "s3cr3t", "score": 100.0, "nested": {"Password": "x", "ok": [1, 2.5]}, "name": "Zo\u00eb"}	queued	\N	\N	<ts>	\N	\N	\N	\N	\N	0	corr-0301	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	<uuid>	\N	\N	\N
+ <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	replay_1796082068_48d00cb8_hist-req	{"monitor": {"name": "web-9"}}	queued	\N	\N	<ts>	\N	\N	\N	\N	\N	0	hist-req-304	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	<uuid>	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	req-0000	{"heartbeat": {"status": 0}, "monitor": {"name": "web-0"}, "msg": "\u00dcn\u00efc\u00f8d\u00e9 \u2713"}	processed	\N	1000	<ts>	create	{"Content-Type": "application/json"}	\N	\N	203.0.113.7	0	\N	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	req-0001	{"heartbeat": {"status": 1}, "monitor": {"name": "web-1"}, "msg": "\u00dcn\u00efc\u00f8d\u00e9 \u2713"}	failed	\N	\N	<ts>	\N	{"Content-Type": "application/json"}	\N	\N	203.0.113.7	0	\N	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	req-0002	{"heartbeat": {"status": 0}, "monitor": {"name": "web-2"}, "msg": "\u00dcn\u00efc\u00f8d\u00e9 \u2713"}	dlq	\N	\N	<ts>	\N	{"Content-Type": "application/json"}	\N	\N	203.0.113.7	0	\N	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
  ⋮
```

### 381-bulk-form

Arguments: `POST /history/bulk-delete`

at effects (lines missing), line 254, length 34366 expected, 34856 got

effects:

```diff
  ⋮
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	replay_1796082060847_35d640a3_hist-req-301_retry	{"api_key": "s3cr3t", "score": 100.0, "nested": {"Password": "x", "ok": [1, 2.5]}, "name": "Zo\u00eb"}	queued	\N	\N	<ts>	\N	\N	\N	\N	\N	0	corr-0301	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	<uuid>	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	replay_1796082062360_736e7479_hist-req-304_edited	{"monitor": {"name": "edited", "token": "t"}, "n": 1.0, "u": "\u00fc"}	queued	\N	\N	<ts>	\N	\N	\N	\N	\N	0	hist-req-304	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	<uuid>	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	replay_1796082065741_9cd04f48_hist-req-303_dlq	{"monitor": {"name": "db-1"}, "heartbeat": {"status": 0}}	queued	\N	\N	<ts>	\N	\N	\N	\N	\N	0	hist-req-303	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	<uuid>	\N	\N	\N
- <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	replay_[..]_hist-req	{"monitor": {"name": "web-9"}}	queued	\N	\N	<ts>	\N	\N	\N	\N	\N	0	hist-req-304	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	<uuid>	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	replay_1796082068_48a0dd73_hist-req	{"api_key": "s3cr3t", "score": 100.0, "nested": {"Password": "x", "ok": [1, 2.5]}, "name": "Zo\u00eb"}	queued	\N	\N	<ts>	\N	\N	\N	\N	\N	0	corr-0301	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	<uuid>	\N	\N	\N
+ <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	replay_1796082068_48d00cb8_hist-req	{"monitor": {"name": "web-9"}}	queued	\N	\N	<ts>	\N	\N	\N	\N	\N	0	hist-req-304	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	<uuid>	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	req-0000	{"heartbeat": {"status": 0}, "monitor": {"name": "web-0"}, "msg": "\u00dcn\u00efc\u00f8d\u00e9 \u2713"}	processed	\N	1000	<ts>	create	{"Content-Type": "application/json"}	\N	\N	203.0.113.7	0	\N	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	req-0001	{"heartbeat": {"status": 1}, "monitor": {"name": "web-1"}, "msg": "\u00dcn\u00efc\u00f8d\u00e9 \u2713"}	failed	\N	\N	<ts>	\N	{"Content-Type": "application/json"}	\N	\N	203.0.113.7	0	\N	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	req-0002	{"heartbeat": {"status": 0}, "monitor": {"name": "web-2"}, "msg": "\u00dcn\u00efc\u00f8d\u00e9 \u2713"}	dlq	\N	\N	<ts>	\N	{"Content-Type": "application/json"}	\N	\N	203.0.113.7	0	\N	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
  ⋮
```

### 382-bulk-malformed

Arguments: `POST /history/bulk-delete`

at effects (lines missing), line 254, length 34366 expected, 34856 got

effects:

```diff
  ⋮
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	replay_1796082060847_35d640a3_hist-req-301_retry	{"api_key": "s3cr3t", "score": 100.0, "nested": {"Password": "x", "ok": [1, 2.5]}, "name": "Zo\u00eb"}	queued	\N	\N	<ts>	\N	\N	\N	\N	\N	0	corr-0301	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	<uuid>	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	replay_1796082062360_736e7479_hist-req-304_edited	{"monitor": {"name": "edited", "token": "t"}, "n": 1.0, "u": "\u00fc"}	queued	\N	\N	<ts>	\N	\N	\N	\N	\N	0	hist-req-304	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	<uuid>	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	replay_1796082065741_9cd04f48_hist-req-303_dlq	{"monitor": {"name": "db-1"}, "heartbeat": {"status": 0}}	queued	\N	\N	<ts>	\N	\N	\N	\N	\N	0	hist-req-303	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	<uuid>	\N	\N	\N
- <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	replay_[..]_hist-req	{"monitor": {"name": "web-9"}}	queued	\N	\N	<ts>	\N	\N	\N	\N	\N	0	hist-req-304	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	<uuid>	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	replay_1796082068_48a0dd73_hist-req	{"api_key": "s3cr3t", "score": 100.0, "nested": {"Password": "x", "ok": [1, 2.5]}, "name": "Zo\u00eb"}	queued	\N	\N	<ts>	\N	\N	\N	\N	\N	0	corr-0301	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	<uuid>	\N	\N	\N
+ <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	replay_1796082068_48d00cb8_hist-req	{"monitor": {"name": "web-9"}}	queued	\N	\N	<ts>	\N	\N	\N	\N	\N	0	hist-req-304	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	<uuid>	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	req-0000	{"heartbeat": {"status": 0}, "monitor": {"name": "web-0"}, "msg": "\u00dcn\u00efc\u00f8d\u00e9 \u2713"}	processed	\N	1000	<ts>	create	{"Content-Type": "application/json"}	\N	\N	203.0.113.7	0	\N	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	req-0001	{"heartbeat": {"status": 1}, "monitor": {"name": "web-1"}, "msg": "\u00dcn\u00efc\u00f8d\u00e9 \u2713"}	failed	\N	\N	<ts>	\N	{"Content-Type": "application/json"}	\N	\N	203.0.113.7	0	\N	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	req-0002	{"heartbeat": {"status": 0}, "monitor": {"name": "web-2"}, "msg": "\u00dcn\u00efc\u00f8d\u00e9 \u2713"}	dlq	\N	\N	<ts>	\N	{"Content-Type": "application/json"}	\N	\N	203.0.113.7	0	\N	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
  ⋮
```

### 383-bulk-operator

Arguments: `POST /history/bulk-delete`

at effects (lines missing), line 255, length 34457 expected, 34947 got

effects:

```diff
  ⋮
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	replay_1796082060847_35d640a3_hist-req-301_retry	{"api_key": "s3cr3t", "score": 100.0, "nested": {"Password": "x", "ok": [1, 2.5]}, "name": "Zo\u00eb"}	queued	\N	\N	<ts>	\N	\N	\N	\N	\N	0	corr-0301	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	<uuid>	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	replay_1796082062360_736e7479_hist-req-304_edited	{"monitor": {"name": "edited", "token": "t"}, "n": 1.0, "u": "\u00fc"}	queued	\N	\N	<ts>	\N	\N	\N	\N	\N	0	hist-req-304	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	<uuid>	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	replay_1796082065741_9cd04f48_hist-req-303_dlq	{"monitor": {"name": "db-1"}, "heartbeat": {"status": 0}}	queued	\N	\N	<ts>	\N	\N	\N	\N	\N	0	hist-req-303	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	<uuid>	\N	\N	\N
- <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	replay_[..]_hist-req	{"monitor": {"name": "web-9"}}	queued	\N	\N	<ts>	\N	\N	\N	\N	\N	0	hist-req-304	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	<uuid>	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	replay_1796082068_48a0dd73_hist-req	{"api_key": "s3cr3t", "score": 100.0, "nested": {"Password": "x", "ok": [1, 2.5]}, "name": "Zo\u00eb"}	queued	\N	\N	<ts>	\N	\N	\N	\N	\N	0	corr-0301	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	<uuid>	\N	\N	\N
+ <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	replay_1796082068_48d00cb8_hist-req	{"monitor": {"name": "web-9"}}	queued	\N	\N	<ts>	\N	\N	\N	\N	\N	0	hist-req-304	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	<uuid>	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	req-0000	{"heartbeat": {"status": 0}, "monitor": {"name": "web-0"}, "msg": "\u00dcn\u00efc\u00f8d\u00e9 \u2713"}	processed	\N	1000	<ts>	create	{"Content-Type": "application/json"}	\N	\N	203.0.113.7	0	\N	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	req-0001	{"heartbeat": {"status": 1}, "monitor": {"name": "web-1"}, "msg": "\u00dcn\u00efc\u00f8d\u00e9 \u2713"}	failed	\N	\N	<ts>	\N	{"Content-Type": "application/json"}	\N	\N	203.0.113.7	0	\N	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	req-0002	{"heartbeat": {"status": 0}, "monitor": {"name": "web-2"}, "msg": "\u00dcn\u00efc\u00f8d\u00e9 \u2713"}	dlq	\N	\N	<ts>	\N	{"Content-Type": "application/json"}	\N	\N	203.0.113.7	0	\N	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
  ⋮
```

### 384-bulk-ok

Arguments: `POST /history/bulk-delete`

at effects (lines missing), line 254, length 34255 expected, 34745 got

effects:

```diff
  ⋮
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	replay_1796082060847_35d640a3_hist-req-301_retry	{"api_key": "s3cr3t", "score": 100.0, "nested": {"Password": "x", "ok": [1, 2.5]}, "name": "Zo\u00eb"}	queued	\N	\N	<ts>	\N	\N	\N	\N	\N	0	corr-0301	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	<uuid>	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	replay_1796082062360_736e7479_hist-req-304_edited	{"monitor": {"name": "edited", "token": "t"}, "n": 1.0, "u": "\u00fc"}	queued	\N	\N	<ts>	\N	\N	\N	\N	\N	0	hist-req-304	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	<uuid>	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	replay_1796082065741_9cd04f48_hist-req-303_dlq	{"monitor": {"name": "db-1"}, "heartbeat": {"status": 0}}	queued	\N	\N	<ts>	\N	\N	\N	\N	\N	0	hist-req-303	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	<uuid>	\N	\N	\N
- <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	replay_[..]_hist-req	{"monitor": {"name": "web-9"}}	queued	\N	\N	<ts>	\N	\N	\N	\N	\N	0	hist-req-304	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	<uuid>	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	replay_1796082068_48a0dd73_hist-req	{"api_key": "s3cr3t", "score": 100.0, "nested": {"Password": "x", "ok": [1, 2.5]}, "name": "Zo\u00eb"}	queued	\N	\N	<ts>	\N	\N	\N	\N	\N	0	corr-0301	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	<uuid>	\N	\N	\N
+ <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	replay_1796082068_48d00cb8_hist-req	{"monitor": {"name": "web-9"}}	queued	\N	\N	<ts>	\N	\N	\N	\N	\N	0	hist-req-304	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	<uuid>	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	req-0000	{"heartbeat": {"status": 0}, "monitor": {"name": "web-0"}, "msg": "\u00dcn\u00efc\u00f8d\u00e9 \u2713"}	processed	\N	1000	<ts>	create	{"Content-Type": "application/json"}	\N	\N	203.0.113.7	0	\N	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	req-0001	{"heartbeat": {"status": 1}, "monitor": {"name": "web-1"}, "msg": "\u00dcn\u00efc\u00f8d\u00e9 \u2713"}	failed	\N	\N	<ts>	\N	{"Content-Type": "application/json"}	\N	\N	203.0.113.7	0	\N	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	req-0002	{"heartbeat": {"status": 0}, "monitor": {"name": "web-2"}, "msg": "\u00dcn\u00efc\u00f8d\u00e9 \u2713"}	dlq	\N	\N	<ts>	\N	{"Content-Type": "application/json"}	\N	\N	203.0.113.7	0	\N	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
  ⋮
```

### 386-delete-operator

Arguments: `POST /history/delete/00000000-0000-4000-8000-000000000308`

at effects (lines missing), line 255, length 34348 expected, 34838 got

effects:

```diff
  ⋮
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	replay_1796082060847_35d640a3_hist-req-301_retry	{"api_key": "s3cr3t", "score": 100.0, "nested": {"Password": "x", "ok": [1, 2.5]}, "name": "Zo\u00eb"}	queued	\N	\N	<ts>	\N	\N	\N	\N	\N	0	corr-0301	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	<uuid>	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	replay_1796082062360_736e7479_hist-req-304_edited	{"monitor": {"name": "edited", "token": "t"}, "n": 1.0, "u": "\u00fc"}	queued	\N	\N	<ts>	\N	\N	\N	\N	\N	0	hist-req-304	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	<uuid>	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	replay_1796082065741_9cd04f48_hist-req-303_dlq	{"monitor": {"name": "db-1"}, "heartbeat": {"status": 0}}	queued	\N	\N	<ts>	\N	\N	\N	\N	\N	0	hist-req-303	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	<uuid>	\N	\N	\N
- <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	replay_[..]_hist-req	{"monitor": {"name": "web-9"}}	queued	\N	\N	<ts>	\N	\N	\N	\N	\N	0	hist-req-304	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	<uuid>	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	replay_1796082068_48a0dd73_hist-req	{"api_key": "s3cr3t", "score": 100.0, "nested": {"Password": "x", "ok": [1, 2.5]}, "name": "Zo\u00eb"}	queued	\N	\N	<ts>	\N	\N	\N	\N	\N	0	corr-0301	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	<uuid>	\N	\N	\N
+ <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	replay_1796082068_48d00cb8_hist-req	{"monitor": {"name": "web-9"}}	queued	\N	\N	<ts>	\N	\N	\N	\N	\N	0	hist-req-304	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	<uuid>	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	req-0000	{"heartbeat": {"status": 0}, "monitor": {"name": "web-0"}, "msg": "\u00dcn\u00efc\u00f8d\u00e9 \u2713"}	processed	\N	1000	<ts>	create	{"Content-Type": "application/json"}	\N	\N	203.0.113.7	0	\N	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	req-0001	{"heartbeat": {"status": 1}, "monitor": {"name": "web-1"}, "msg": "\u00dcn\u00efc\u00f8d\u00e9 \u2713"}	failed	\N	\N	<ts>	\N	{"Content-Type": "application/json"}	\N	\N	203.0.113.7	0	\N	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	req-0002	{"heartbeat": {"status": 0}, "monitor": {"name": "web-2"}, "msg": "\u00dcn\u00efc\u00f8d\u00e9 \u2713"}	dlq	\N	\N	<ts>	\N	{"Content-Type": "application/json"}	\N	\N	203.0.113.7	0	\N	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
  ⋮
```

### 387-delete-404

Arguments: `POST /history/delete/nope`

at effects (lines missing), line 255, length 34348 expected, 34838 got

effects:

```diff
  ⋮
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	replay_1796082060847_35d640a3_hist-req-301_retry	{"api_key": "s3cr3t", "score": 100.0, "nested": {"Password": "x", "ok": [1, 2.5]}, "name": "Zo\u00eb"}	queued	\N	\N	<ts>	\N	\N	\N	\N	\N	0	corr-0301	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	<uuid>	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	replay_1796082062360_736e7479_hist-req-304_edited	{"monitor": {"name": "edited", "token": "t"}, "n": 1.0, "u": "\u00fc"}	queued	\N	\N	<ts>	\N	\N	\N	\N	\N	0	hist-req-304	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	<uuid>	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	replay_1796082065741_9cd04f48_hist-req-303_dlq	{"monitor": {"name": "db-1"}, "heartbeat": {"status": 0}}	queued	\N	\N	<ts>	\N	\N	\N	\N	\N	0	hist-req-303	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	<uuid>	\N	\N	\N
- <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	replay_[..]_hist-req	{"monitor": {"name": "web-9"}}	queued	\N	\N	<ts>	\N	\N	\N	\N	\N	0	hist-req-304	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	<uuid>	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	replay_1796082068_48a0dd73_hist-req	{"api_key": "s3cr3t", "score": 100.0, "nested": {"Password": "x", "ok": [1, 2.5]}, "name": "Zo\u00eb"}	queued	\N	\N	<ts>	\N	\N	\N	\N	\N	0	corr-0301	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	<uuid>	\N	\N	\N
+ <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	replay_1796082068_48d00cb8_hist-req	{"monitor": {"name": "web-9"}}	queued	\N	\N	<ts>	\N	\N	\N	\N	\N	0	hist-req-304	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	<uuid>	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	req-0000	{"heartbeat": {"status": 0}, "monitor": {"name": "web-0"}, "msg": "\u00dcn\u00efc\u00f8d\u00e9 \u2713"}	processed	\N	1000	<ts>	create	{"Content-Type": "application/json"}	\N	\N	203.0.113.7	0	\N	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	req-0001	{"heartbeat": {"status": 1}, "monitor": {"name": "web-1"}, "msg": "\u00dcn\u00efc\u00f8d\u00e9 \u2713"}	failed	\N	\N	<ts>	\N	{"Content-Type": "application/json"}	\N	\N	203.0.113.7	0	\N	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	req-0002	{"heartbeat": {"status": 0}, "monitor": {"name": "web-2"}, "msg": "\u00dcn\u00efc\u00f8d\u00e9 \u2713"}	dlq	\N	\N	<ts>	\N	{"Content-Type": "application/json"}	\N	\N	203.0.113.7	0	\N	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
  ⋮
```

### 388-delete-ok

Arguments: `POST /history/delete/00000000-0000-4000-8000-000000000308`

at effects (lines missing), line 254, length 34138 expected, 34628 got

effects:

```diff
  ⋮
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	replay_1796082060847_35d640a3_hist-req-301_retry	{"api_key": "s3cr3t", "score": 100.0, "nested": {"Password": "x", "ok": [1, 2.5]}, "name": "Zo\u00eb"}	queued	\N	\N	<ts>	\N	\N	\N	\N	\N	0	corr-0301	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	<uuid>	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	replay_1796082062360_736e7479_hist-req-304_edited	{"monitor": {"name": "edited", "token": "t"}, "n": 1.0, "u": "\u00fc"}	queued	\N	\N	<ts>	\N	\N	\N	\N	\N	0	hist-req-304	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	<uuid>	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	replay_1796082065741_9cd04f48_hist-req-303_dlq	{"monitor": {"name": "db-1"}, "heartbeat": {"status": 0}}	queued	\N	\N	<ts>	\N	\N	\N	\N	\N	0	hist-req-303	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	<uuid>	\N	\N	\N
- <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	replay_[..]_hist-req	{"monitor": {"name": "web-9"}}	queued	\N	\N	<ts>	\N	\N	\N	\N	\N	0	hist-req-304	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	<uuid>	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	replay_1796082068_48a0dd73_hist-req	{"api_key": "s3cr3t", "score": 100.0, "nested": {"Password": "x", "ok": [1, 2.5]}, "name": "Zo\u00eb"}	queued	\N	\N	<ts>	\N	\N	\N	\N	\N	0	corr-0301	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	<uuid>	\N	\N	\N
+ <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	replay_1796082068_48d00cb8_hist-req	{"monitor": {"name": "web-9"}}	queued	\N	\N	<ts>	\N	\N	\N	\N	\N	0	hist-req-304	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	<uuid>	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	req-0000	{"heartbeat": {"status": 0}, "monitor": {"name": "web-0"}, "msg": "\u00dcn\u00efc\u00f8d\u00e9 \u2713"}	processed	\N	1000	<ts>	create	{"Content-Type": "application/json"}	\N	\N	203.0.113.7	0	\N	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	req-0001	{"heartbeat": {"status": 1}, "monitor": {"name": "web-1"}, "msg": "\u00dcn\u00efc\u00f8d\u00e9 \u2713"}	failed	\N	\N	<ts>	\N	{"Content-Type": "application/json"}	\N	\N	203.0.113.7	0	\N	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	req-0002	{"heartbeat": {"status": 0}, "monitor": {"name": "web-2"}, "msg": "\u00dcn\u00efc\u00f8d\u00e9 \u2713"}	dlq	\N	\N	<ts>	\N	{"Content-Type": "application/json"}	\N	\N	203.0.113.7	0	\N	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
  ⋮
```

### 389-history-after-deletes

Arguments: `GET '/history?partial=true'`

at effects (lines missing), line 254, length 34138 expected, 34628 got

effects:

```diff
  ⋮
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	replay_1796082060847_35d640a3_hist-req-301_retry	{"api_key": "s3cr3t", "score": 100.0, "nested": {"Password": "x", "ok": [1, 2.5]}, "name": "Zo\u00eb"}	queued	\N	\N	<ts>	\N	\N	\N	\N	\N	0	corr-0301	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	<uuid>	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	replay_1796082062360_736e7479_hist-req-304_edited	{"monitor": {"name": "edited", "token": "t"}, "n": 1.0, "u": "\u00fc"}	queued	\N	\N	<ts>	\N	\N	\N	\N	\N	0	hist-req-304	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	<uuid>	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	replay_1796082065741_9cd04f48_hist-req-303_dlq	{"monitor": {"name": "db-1"}, "heartbeat": {"status": 0}}	queued	\N	\N	<ts>	\N	\N	\N	\N	\N	0	hist-req-303	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	<uuid>	\N	\N	\N
- <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	replay_[..]_hist-req	{"monitor": {"name": "web-9"}}	queued	\N	\N	<ts>	\N	\N	\N	\N	\N	0	hist-req-304	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	<uuid>	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	replay_1796082068_48a0dd73_hist-req	{"api_key": "s3cr3t", "score": 100.0, "nested": {"Password": "x", "ok": [1, 2.5]}, "name": "Zo\u00eb"}	queued	\N	\N	<ts>	\N	\N	\N	\N	\N	0	corr-0301	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	<uuid>	\N	\N	\N
+ <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	replay_1796082068_48d00cb8_hist-req	{"monitor": {"name": "web-9"}}	queued	\N	\N	<ts>	\N	\N	\N	\N	\N	0	hist-req-304	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	<uuid>	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	req-0000	{"heartbeat": {"status": 0}, "monitor": {"name": "web-0"}, "msg": "\u00dcn\u00efc\u00f8d\u00e9 \u2713"}	processed	\N	1000	<ts>	create	{"Content-Type": "application/json"}	\N	\N	203.0.113.7	0	\N	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	req-0001	{"heartbeat": {"status": 1}, "monitor": {"name": "web-1"}, "msg": "\u00dcn\u00efc\u00f8d\u00e9 \u2713"}	failed	\N	\N	<ts>	\N	{"Content-Type": "application/json"}	\N	\N	203.0.113.7	0	\N	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	req-0002	{"heartbeat": {"status": 0}, "monitor": {"name": "web-2"}, "msg": "\u00dcn\u00efc\u00f8d\u00e9 \u2713"}	dlq	\N	\N	<ts>	\N	{"Content-Type": "application/json"}	\N	\N	203.0.113.7	0	\N	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
  ⋮
```

### 390-delete-all-viewer

Arguments: `POST /history/delete-all`

at effects (lines missing), line 255, length 34224 expected, 34714 got

effects:

```diff
  ⋮
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	replay_1796082060847_35d640a3_hist-req-301_retry	{"api_key": "s3cr3t", "score": 100.0, "nested": {"Password": "x", "ok": [1, 2.5]}, "name": "Zo\u00eb"}	queued	\N	\N	<ts>	\N	\N	\N	\N	\N	0	corr-0301	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	<uuid>	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	replay_1796082062360_736e7479_hist-req-304_edited	{"monitor": {"name": "edited", "token": "t"}, "n": 1.0, "u": "\u00fc"}	queued	\N	\N	<ts>	\N	\N	\N	\N	\N	0	hist-req-304	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	<uuid>	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	replay_1796082065741_9cd04f48_hist-req-303_dlq	{"monitor": {"name": "db-1"}, "heartbeat": {"status": 0}}	queued	\N	\N	<ts>	\N	\N	\N	\N	\N	0	hist-req-303	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	<uuid>	\N	\N	\N
- <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	replay_[..]_hist-req	{"monitor": {"name": "web-9"}}	queued	\N	\N	<ts>	\N	\N	\N	\N	\N	0	hist-req-304	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	<uuid>	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	replay_1796082068_48a0dd73_hist-req	{"api_key": "s3cr3t", "score": 100.0, "nested": {"Password": "x", "ok": [1, 2.5]}, "name": "Zo\u00eb"}	queued	\N	\N	<ts>	\N	\N	\N	\N	\N	0	corr-0301	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	<uuid>	\N	\N	\N
+ <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	replay_1796082068_48d00cb8_hist-req	{"monitor": {"name": "web-9"}}	queued	\N	\N	<ts>	\N	\N	\N	\N	\N	0	hist-req-304	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	<uuid>	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	req-0000	{"heartbeat": {"status": 0}, "monitor": {"name": "web-0"}, "msg": "\u00dcn\u00efc\u00f8d\u00e9 \u2713"}	processed	\N	1000	<ts>	create	{"Content-Type": "application/json"}	\N	\N	203.0.113.7	0	\N	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	req-0001	{"heartbeat": {"status": 1}, "monitor": {"name": "web-1"}, "msg": "\u00dcn\u00efc\u00f8d\u00e9 \u2713"}	failed	\N	\N	<ts>	\N	{"Content-Type": "application/json"}	\N	\N	203.0.113.7	0	\N	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	req-0002	{"heartbeat": {"status": 0}, "monitor": {"name": "web-2"}, "msg": "\u00dcn\u00efc\u00f8d\u00e9 \u2713"}	dlq	\N	\N	<ts>	\N	{"Content-Type": "application/json"}	\N	\N	203.0.113.7	0	\N	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
  ⋮
```

### 391-delete-all-no-csrf

Arguments: `POST /history/delete-all`

at effects (lines missing), line 255, length 34224 expected, 34714 got

effects:

```diff
  ⋮
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	replay_1796082060847_35d640a3_hist-req-301_retry	{"api_key": "s3cr3t", "score": 100.0, "nested": {"Password": "x", "ok": [1, 2.5]}, "name": "Zo\u00eb"}	queued	\N	\N	<ts>	\N	\N	\N	\N	\N	0	corr-0301	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	<uuid>	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	replay_1796082062360_736e7479_hist-req-304_edited	{"monitor": {"name": "edited", "token": "t"}, "n": 1.0, "u": "\u00fc"}	queued	\N	\N	<ts>	\N	\N	\N	\N	\N	0	hist-req-304	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	<uuid>	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	replay_1796082065741_9cd04f48_hist-req-303_dlq	{"monitor": {"name": "db-1"}, "heartbeat": {"status": 0}}	queued	\N	\N	<ts>	\N	\N	\N	\N	\N	0	hist-req-303	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	<uuid>	\N	\N	\N
- <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	replay_[..]_hist-req	{"monitor": {"name": "web-9"}}	queued	\N	\N	<ts>	\N	\N	\N	\N	\N	0	hist-req-304	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	<uuid>	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	replay_1796082068_48a0dd73_hist-req	{"api_key": "s3cr3t", "score": 100.0, "nested": {"Password": "x", "ok": [1, 2.5]}, "name": "Zo\u00eb"}	queued	\N	\N	<ts>	\N	\N	\N	\N	\N	0	corr-0301	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	<uuid>	\N	\N	\N
+ <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	replay_1796082068_48d00cb8_hist-req	{"monitor": {"name": "web-9"}}	queued	\N	\N	<ts>	\N	\N	\N	\N	\N	0	hist-req-304	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	<uuid>	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	req-0000	{"heartbeat": {"status": 0}, "monitor": {"name": "web-0"}, "msg": "\u00dcn\u00efc\u00f8d\u00e9 \u2713"}	processed	\N	1000	<ts>	create	{"Content-Type": "application/json"}	\N	\N	203.0.113.7	0	\N	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	req-0001	{"heartbeat": {"status": 1}, "monitor": {"name": "web-1"}, "msg": "\u00dcn\u00efc\u00f8d\u00e9 \u2713"}	failed	\N	\N	<ts>	\N	{"Content-Type": "application/json"}	\N	\N	203.0.113.7	0	\N	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
  <uuid>	cfg-alpha-0000000000000000000000000000000000000000000000000001	req-0002	{"heartbeat": {"status": 0}, "monitor": {"name": "web-2"}, "msg": "\u00dcn\u00efc\u00f8d\u00e9 \u2713"}	dlq	\N	\N	<ts>	\N	{"Content-Type": "application/json"}	\N	\N	203.0.113.7	0	\N	<ts>	<ts>	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N	\N
  ⋮
```
