<!-- Offline-Sync dependency verification; planned design only, no implementation claimed. -->

# Ownership

This file owns the dependency verification contract for Offline Sync `verification`. The planned target `src/verification/dependency_verification.rs` appears in the pinned master at source line 1483.

# Does not own

This file does not own Book profile selection, identity or grant issuance, security primitives, accounting, ledger posting or durable transaction implementation; no action dispatch, authority change, live mutation or financial effect.

# Invariants

Verified contents alone cannot activate writers. Preserve unresolved operations and invalidate stale cache after authority changes. Check cross-references before cutover and stage incomplete migrations. For dependency verification, bind the verification record to a stable scoped reference and effective edition; separate the planned, applied and independently verified states.

# Integration

~~~text
qualified local checkpoints and frozen recovery inputs
   ↓
Offline-Sync dependency verification
   ↓
read-only restoration and restart verification
~~~

# Scalability

No semantic limit is imposed on eligible dependency verification work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `RestoreUnverified`, `StaleWriter`, `CrosswalkMismatch`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `archive_ref`, `original_operation_id`, `scope_ref`, `checkpoint_revision`, `retention_class`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** A snapshot passes byte verification but its target Book membership is revoked. Keep isolated restored data and generate no writer activation or sync effect. Separately verify this dependency verification read model reports unavailable rather than making an unqualified owner result appear complete.
