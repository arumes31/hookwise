# App replay

Build: `/src/rust/app/target/debug/run-original`

Passed: 584/591

Fallback rate: not reported by this build

## Distinct differences

| Cases | Id | Where | Kind |
| ---: | --- | --- | --- |
| 2 | `4df2e5b0` | `body $.avg_processing_time` | value |
| 2 | `6b521040` | `body` | text |
| 2 | `56537ab4` | `body $[].date` | value |
| 1 | `d8abf081` | `body $.points[].average_latency` | value |

## Failing cases

### 011-api-stats-viewer

Arguments: `GET /api/stats`

at body $.avg_processing_time (value): expected 1.0, got 0.0

body:

```diff
- {"avg_processing_time":1.0,"closed_today":1,"created_today":2,"dlq_today":2,"failed_today":2,"non_action_today":2,"success_rate":54.5,"updated_today":1}
+ {"avg_processing_time":0.0,"closed_today":0,"created_today":0,"dlq_today":0,"failed_today":0,"non_action_today":0,"success_rate":100,"updated_today":0}
```

### 103-webhooks-admin

Arguments: `GET /webhooks`

at body, line 905, column 64, char 62926: expected "….0 L40,30.0 L60,⟨3⟩0.0 L80,17.0 L10…", got "….0 L40,30.0 L60,⟨1⟩7.0 L80,30.0 L10…"

body:

```diff
  ⋮
                      
                      <svg class="hw-cardspark" viewBox="0 0 120 34" preserveAspectRatio="none"
                           role="img" aria-label="Events in the last 7 days">
-                         <path d="M0,30.0 L20,30.0 L40,30.0 L60,30.0 L80,17.0 L100,30.0 L120,4.0
+                         <path d="M0,30.0 L20,30.0 L40,30.0 L60,17.0 L80,30.0 L100,4.0 L120,30.0
   L120,34 L0,34 Z"
                                fill="var(--accent)" fill-opacity=".10"/>
-                         <path d="M0,30.0 L20,30.0 L40,30.0 L60,30.0 L80,17.0 L100,30.0 L120,4.0"
+                         <path d="M0,30.0 L20,30.0 L40,30.0 L60,17.0 L80,30.0 L100,4.0 L120,30.0"
                                fill="none" stroke="var(--accent)" stroke-width="1.6"
                                stroke-linejoin="round" stroke-linecap="round"/>
                          
  ⋮
                              <title>4 days ago: 0 events</title>
                          </circle>
                          
-                         <circle cx="60" cy="30.0"
+                         <circle cx="60" cy="17.0"
                                  r="5" fill="transparent">
-                             <title>3 days ago: 0 events</title>
+                             <title>3 days ago: 1 events</title>
                          </circle>
                          
-                         <circle cx="80" cy="17.0"
+                         <circle cx="80" cy="30.0"
                                  r="5" fill="transparent">
-                             <title>2 days ago: 1 events</title>
+                             <title>2 days ago: 0 events</title>
                          </circle>
                          
-                         <circle cx="100" cy="30.0"
+                         <circle cx="100" cy="4.0"
                                  r="5" fill="transparent">
-                             <title>yesterday: 0 events</title>
+                             <title>yesterday: 2 events</title>
                          </circle>
                          
-                         <circle cx="120" cy="4.0"
+                         <circle cx="120" cy="30.0"
                                  r="2.6" fill="var(--accent)">
-                             <title>today: 2 events</title>
+                             <title>today: 0 events</title>
                          </circle>
                          
                      </svg>
  ⋮
                      
                      <svg class="hw-cardspark" viewBox="0 0 120 34" preserveAspectRatio="none"
                           role="img" aria-label="Events in the last 7 days">
-                         <path d="M0,30.0 L20,30.0 L40,30.0 L60,30.0 L80,30.0 L100,30.0 L120,4.0
+                         <path d="M0,30.0 L20,30.0 L40,30.0 L60,30.0 L80,30.0 L100,4.0 L120,24.2
   L120,34 L0,34 Z"
                                fill="var(--accent)" fill-opacity=".10"/>
-                         <path d="M0,30.0 L20,30.0 L40,30.0 L60,30.0 L80,30.0 L100,30.0 L120,4.0"
+                         <path d="M0,30.0 L20,30.0 L40,30.0 L60,30.0 L80,30.0 L100,4.0 L120,24.2"
                                fill="none" stroke="var(--accent)" stroke-width="1.6"
                                stroke-linejoin="round" stroke-linecap="round"/>
                          
  ⋮
                              <title>2 days ago: 0 events</title>
                          </circle>
                          
-                         <circle cx="100" cy="30.0"
+                         <circle cx="100" cy="4.0"
                                  r="5" fill="transparent">
-                             <title>yesterday: 0 events</title>
+                             <title>yesterday: 9 events</title>
                          </circle>
                          
-                         <circle cx="120" cy="4.0"
+                         <circle cx="120" cy="24.2"
                                  r="2.6" fill="var(--accent)">
-                             <title>today: 11 events</title>
+                             <title>today: 2 events</title>
                          </circle>
                          
                      </svg>
  ⋮
```

### 104-webhooks-viewer

Arguments: `GET '/webhooks?partial=true'`

at body, line 824, column 64, char 57264: expected "….0 L40,30.0 L60,⟨3⟩0.0 L80,17.0 L10…", got "….0 L40,30.0 L60,⟨1⟩7.0 L80,30.0 L10…"

body:

```diff
  ⋮
                      
                      <svg class="hw-cardspark" viewBox="0 0 120 34" preserveAspectRatio="none"
                           role="img" aria-label="Events in the last 7 days">
-                         <path d="M0,30.0 L20,30.0 L40,30.0 L60,30.0 L80,17.0 L100,30.0 L120,4.0
+                         <path d="M0,30.0 L20,30.0 L40,30.0 L60,17.0 L80,30.0 L100,4.0 L120,30.0
   L120,34 L0,34 Z"
                                fill="var(--accent)" fill-opacity=".10"/>
-                         <path d="M0,30.0 L20,30.0 L40,30.0 L60,30.0 L80,17.0 L100,30.0 L120,4.0"
+                         <path d="M0,30.0 L20,30.0 L40,30.0 L60,17.0 L80,30.0 L100,4.0 L120,30.0"
                                fill="none" stroke="var(--accent)" stroke-width="1.6"
                                stroke-linejoin="round" stroke-linecap="round"/>
                          
  ⋮
                              <title>4 days ago: 0 events</title>
                          </circle>
                          
-                         <circle cx="60" cy="30.0"
+                         <circle cx="60" cy="17.0"
                                  r="5" fill="transparent">
-                             <title>3 days ago: 0 events</title>
+                             <title>3 days ago: 1 events</title>
                          </circle>
                          
-                         <circle cx="80" cy="17.0"
+                         <circle cx="80" cy="30.0"
                                  r="5" fill="transparent">
-                             <title>2 days ago: 1 events</title>
+                             <title>2 days ago: 0 events</title>
                          </circle>
                          
-                         <circle cx="100" cy="30.0"
+                         <circle cx="100" cy="4.0"
                                  r="5" fill="transparent">
-                             <title>yesterday: 0 events</title>
+                             <title>yesterday: 2 events</title>
                          </circle>
                          
-                         <circle cx="120" cy="4.0"
+                         <circle cx="120" cy="30.0"
                                  r="2.6" fill="var(--accent)">
-                             <title>today: 2 events</title>
+                             <title>today: 0 events</title>
                          </circle>
                          
                      </svg>
  ⋮
                      
                      <svg class="hw-cardspark" viewBox="0 0 120 34" preserveAspectRatio="none"
                           role="img" aria-label="Events in the last 7 days">
-                         <path d="M0,30.0 L20,30.0 L40,30.0 L60,30.0 L80,30.0 L100,30.0 L120,4.0
+                         <path d="M0,30.0 L20,30.0 L40,30.0 L60,30.0 L80,30.0 L100,4.0 L120,24.2
   L120,34 L0,34 Z"
                                fill="var(--accent)" fill-opacity=".10"/>
-                         <path d="M0,30.0 L20,30.0 L40,30.0 L60,30.0 L80,30.0 L100,30.0 L120,4.0"
+                         <path d="M0,30.0 L20,30.0 L40,30.0 L60,30.0 L80,30.0 L100,4.0 L120,24.2"
                                fill="none" stroke="var(--accent)" stroke-width="1.6"
                                stroke-linejoin="round" stroke-linecap="round"/>
                          
  ⋮
                              <title>2 days ago: 0 events</title>
                          </circle>
                          
-                         <circle cx="100" cy="30.0"
+                         <circle cx="100" cy="4.0"
                                  r="5" fill="transparent">
-                             <title>yesterday: 0 events</title>
+                             <title>yesterday: 9 events</title>
                          </circle>
                          
-                         <circle cx="120" cy="4.0"
+                         <circle cx="120" cy="24.2"
                                  r="2.6" fill="var(--accent)">
-                             <title>today: 11 events</title>
+                             <title>today: 2 events</title>
                          </circle>
                          
                      </svg>
  ⋮
```

### 122-analytics-admin

Arguments: `GET /api/dashboard/analytics`

at body $.points[0].average_latency (value): expected 0.67, got 0.838

body:

```diff
- {"endpoint_activity":[{"failed":5,"id":"cfg-alpha-0000000000000000000000000000000000000000000000000001","name":"Alpha uptime","processed":11},{"failed":0,"id":"cfg-charlie-000000000000000000000000000000000000000000000000003","name":"Charlie heartbeat","processed":2}],"points":[{"anomaly":false,"average_latency":0.67,"busiest":true,"failed":5,"failure_rate":38.5,"highest_failure":true,"label":"2026-11-30","p50":0.5,"p95":1.45,"p99":1.49,"processed":4,"successful":6,"volume":13}],"range":"24h","timezone":"UTC","updated_at":"[..]"}
+ {"endpoint_activity":[{"failed":5,"id":"cfg-alpha-0000000000000000000000000000000000000000000000000001","name":"Alpha uptime","processed":11},{"failed":0,"id":"cfg-charlie-000000000000000000000000000000000000000000000000003","name":"Charlie heartbeat","processed":2}],"points":[{"anomaly":false,"average_latency":0.838,"busiest":true,"failed":4,"failure_rate":36.4,"highest_failure":false,"label":"2026-11-30","p50":0.875,"p95":1.462,"p99":1.493,"processed":4,"successful":6,"volume":11},{"anomaly":false,"average_latency":0.0,"busiest":false,"failed":1,"failure_rate":50.0,"highest_failure":true,"label":"2026-12-01","p50":0.0,"p95":0.0,"p99":0.0,"processed":0,"successful":0,"volume":2}],"range":"24h","timezone":"UTC","updated_at":"[..]"}
```

### 172-stats-admin

Arguments: `GET /api/stats`

at body $.avg_processing_time (value): expected 1.0, got 0.0

body:

```diff
- {"avg_processing_time":1.0,"closed_today":1,"created_today":2,"dlq_today":2,"failed_today":3,"non_action_today":2,"success_rate":46.2,"updated_today":1}
+ {"avg_processing_time":0.0,"closed_today":0,"created_today":0,"dlq_today":0,"failed_today":1,"non_action_today":0,"success_rate":0.0,"updated_today":0}
```

### 173-stats-history-daily

Arguments: `GET /api/stats/history`

at body $[0].date, char 4: expected "11-2⟨4⟩", got "11-2⟨5⟩"

body:

```diff
- [{"closed":0,"created":0,"date":"11-24","updated":0},{"closed":0,"created":0,"date":"11-25","updated":0},{"closed":0,"created":0,"date":"11-26","updated":0},{"closed":0,"created":0,"date":"11-27","updated":0},{"closed":1,"created":0,"date":"11-28","updated":0},{"closed":0,"created":0,"date":"11-29","updated":0},{"closed":1,"created":2,"date":"11-30","updated":1}]
+ [{"closed":0,"created":0,"date":"11-25","updated":0},{"closed":0,"created":0,"date":"11-26","updated":0},{"closed":0,"created":0,"date":"11-27","updated":0},{"closed":1,"created":0,"date":"11-28","updated":0},{"closed":0,"created":0,"date":"11-29","updated":0},{"closed":1,"created":2,"date":"11-30","updated":1},{"closed":0,"created":0,"date":"12-01","updated":0}]
```

### 175-stats-history-monthly

Arguments: `GET '/api/stats/history?period=monthly'`

at body $[0].date, char 2: expected "Ju⟨n⟩", got "Ju⟨l⟩"

body:

```diff
- [{"closed":0,"created":0,"date":"Jun","updated":0},{"closed":0,"created":0,"date":"Jul","updated":0},{"closed":0,"created":0,"date":"Aug","updated":0},{"closed":0,"created":0,"date":"Sep","updated":0},{"closed":0,"created":0,"date":"Oct","updated":0},{"closed":2,"created":2,"date":"Nov","updated":1}]
+ [{"closed":0,"created":0,"date":"Jul","updated":0},{"closed":0,"created":0,"date":"Aug","updated":0},{"closed":0,"created":0,"date":"Sep","updated":0},{"closed":0,"created":0,"date":"Oct","updated":0},{"closed":2,"created":2,"date":"Nov","updated":1},{"closed":0,"created":0,"date":"Dec","updated":0}]
```
