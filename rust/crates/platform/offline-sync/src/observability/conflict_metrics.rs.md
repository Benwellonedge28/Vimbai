<!-- Conflict metrics; planned design only, no implementation claimed. -->

# Ownership

This file owns the conflict metrics contract for Offline Sync `observability`. The planned target `src/observability/conflict_metrics.rs` appears in the pinned master at source line 2388. The pinned owner design declares `src/observability/conflict_metrics.rs` at line 2388.

# Does not own

This file does not own Book profile selection, identity or grant issuance, security primitives, accounting, ledger posting or durable transaction implementation.

# Invariants

Verified contents alone cannot activate writers. Preserve unresolved operations and invalidate stale cache after authority changes. Check cross-references before cutover and stage incomplete migrations. For conflict metrics, distinguish duplicate from divergent revision and keep all competing evidenced variants until approved resolution. Incomplete replica views do not imply absence or deletion.

# Integration

~~~text
qualified local checkpoints and frozen recovery inputs
   ↓
Conflict metrics
   ↓
read-only restoration and restart verification
~~~

# Scalability

No semantic limit is imposed on eligible conflict metrics work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `RestoreUnverified`, `StaleWriter`, `CrosswalkMismatch`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `archive_ref`, `original_operation_id`, `scope_ref`, `checkpoint_revision`, `retention_class`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** Fixture expected outcome: A snapshot passes byte verification but its target Book membership is revoked. Keep isolated restored data and generate no writer activation or sync effect. Module assertion: Restoration processing should not reset unresolved conflict counts to zero merely because no writer can start; distinguish complete observed inventory from unavailable coverage.
