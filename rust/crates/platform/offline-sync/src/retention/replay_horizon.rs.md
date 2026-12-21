<!-- Replay horizon; planned design only, no implementation claimed. -->

# Ownership

This file owns the replay horizon contract for Offline Sync `retention`. The pinned owner design declares `src/retention/replay_horizon.rs` at line 2321.

# Does not own

This file does not own Book profile selection, identity or grant issuance, security primitives, accounting, ledger posting or durable transaction implementation.

# Invariants

Replay horizon describes exact retained history and returns an unavailable state for earlier requests. Verified contents alone cannot activate writers. Preserve unresolved operations and invalidate stale cache after authority changes. Check cross-references before cutover and stage incomplete migrations. For replay horizon, bind original scoped identity and durable evidence; resume only the qualified range or operation. Transport acknowledgment never proves business application or posting.

# Integration

~~~text
qualified local checkpoints and frozen recovery inputs
   ↓
Replay horizon
   ↓
read-only restoration and restart verification
~~~

# Scalability

No semantic limit is imposed on eligible replay horizon work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `RestoreUnverified`, `StaleWriter`, `CrosswalkMismatch`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `archive_ref`, `original_operation_id`, `scope_ref`, `checkpoint_revision`, `retention_class`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** Archived integration scenario: A snapshot passes byte verification but its target Book membership is revoked. Keep isolated restored data and generate no writer activation or sync effect. Isolated module check: Ask a fixture with retained cut C12 onward for C11; report unavailable with earliest retained C12 and do not pretend complete recovery.
