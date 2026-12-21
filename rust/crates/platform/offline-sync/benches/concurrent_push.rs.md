<!-- Concurrent push; planned design only, no implementation claimed. -->

# Ownership

This file owns the concurrent push contract for Offline Sync `benches`. The pinned owner design declares `benches/concurrent_push.rs` at line 3410.

# Does not own

This file does not own Book profile selection, identity or grant issuance, security primitives, accounting, ledger posting or durable transaction implementation.

# Invariants

Concurrent delivery behavior preserves per-scope identity, operation ordering and unknown result independently. Verified contents alone cannot activate writers. Preserve unresolved operations and invalidate stale cache after authority changes. Check cross-references before cutover and stage incomplete migrations. Run concurrent push with isolated synthetic data; capture owned outcomes and cross-scope negative assertions. A benchmark cannot qualify semantic acceptance.

# Integration

~~~text
qualified local checkpoints and frozen recovery inputs
   ↓
Concurrent push
   ↓
read-only restoration and restart verification
~~~

# Scalability

No semantic limit is imposed on eligible concurrent push work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `RestoreUnverified`, `StaleWriter`, `CrosswalkMismatch`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `archive_ref`, `original_operation_id`, `scope_ref`, `checkpoint_revision`, `retention_class`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** Archived integration scenario: NotRun. A snapshot passes byte verification but its target Book membership is revoked. Keep isolated restored data and generate no writer activation or sync effect. Isolated module check: Mock two isolated batches with same labels but distinct scope. Require each retains correct exact receipt or unresolved state, never merging by label.
