<!-- Concurrent push; planned design only, no implementation claimed. -->

# Ownership

This file owns the concurrent push contract for Offline Sync `concurrency`. The planned target `src/concurrency/concurrent_push.rs` appears in the pinned master at source line 1916. The pinned owner design declares `src/concurrency/concurrent_push.rs` at line 1916.

# Does not own

This file does not own Book profile selection, identity or grant issuance, security primitives, accounting, ledger posting or durable transaction implementation.

# Invariants

Verified contents alone cannot activate writers. Preserve unresolved operations and invalidate stale cache after authority changes. Check cross-references before cutover and stage incomplete migrations. For concurrent push, bind the concurrency record to a stable scoped reference and effective edition; separate the planned, applied and independently verified states.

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

**Proposed; NotRun.** Fixture expected outcome: A snapshot passes byte verification but its target Book membership is revoked. Keep isolated restored data and generate no writer activation or sync effect. Module assertion: Several provisional attempts after verified byte recovery gain no authority from each other's successful transfers. Current ownership rejection leaves effects unchanged.
