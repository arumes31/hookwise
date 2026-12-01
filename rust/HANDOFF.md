# Handoff (2026-12-01)

State: the port is finished. HookWise is the Rust `hookwise` binary; the Python app was removed in the last commit
(ADR-001). Git tag `python-oracle` is the last commit with the Python app; tag `harness-final` the last with the record/replay
harness and its 591 recordings, both removed from the branch to keep it small.

Proof (all at `python-oracle` unless noted): 591/591 recorded cases against the lifted binary (fallback 0), ten
environment profiles (`rust/harness/profiles.sh`), worker check 17/17, migrate-check (fresh + 13 revisions),
socketio-check, two cutover rehearsals on Python-written data (13/13 checks; the regex gate refuses Python-only
patterns), integration suite 7/7 on both stacks. After the removal: image builds, `stack_smoke.py` passes and the
integration suite passes 7/7 against the final image.

Re-recording or comparing with Python: see "Comparing with Python" in `rust/core/PORTING.md` (a `python-oracle`
worktree with the current `rust/` copied over it; `record.sh` + `replay-rust.sh`, `worker-check.sh`). The harness needs
the Python app, so it only runs there.

Open items: see "Known deviations" in DECISIONS.md ADR-010 (metrics runtime series, Socket.IO framing, QR bytes, Entra
token handling like msal, PCRE2, the soft time limit only at network calls). Cutover edge cases are rehearsed (worker
stopped mid-task, drain timeout, failed migrate, unhealthy Rust web, re-run). Not exercised: Entra enabled end to end,
successful forwarding delivery to a public HTTPS target. Worker soft limit verified in worker-check (21/21).

State: PR #483 open, CI green, CodeRabbit skipped it for size (local CLI review done, its finding fixed). Merging and
the production cutover are the user's call.
