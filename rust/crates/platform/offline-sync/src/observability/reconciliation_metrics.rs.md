<!-- Observability / reconciliation metrics; planned design only, no implementation claimed. -->

# Ownership

This file owns the reconciliation metrics contract for Offline Sync `observability`. The planned target `src/observability/reconciliation_metrics.rs` appears in the [pinned master](../../OFFLINE-SYNC-DESIGN.md) at source line 2389.

# Does not own

This file does not own Book profile selection, identity or grant issuance, security primitives, accounting, ledger posting or durable transaction implementation. No protected effect is executed here.

# Invariants

Verified contents alone cannot activate writers. Preserve unresolved operations and invalidate stale cache after authority changes. Check cross-references before cutover and stage incomplete migrations. For reconciliation metrics, enforce current scope and emit versioned, redacted output. Visibility and delivery outcome must not be interpreted as an authority decision. Keep locally recorded, staged, independently accepted and historical states distinct. This companion cannot initiate sync, replication, or owner effects.

# Integration

~~~text
qualified local checkpoints and frozen recovery inputs
   ↓
Observability / reconciliation metrics
   ↓
read-only restoration and restart verification
~~~

# Scalability

No semantic limit is imposed on eligible reconciliation metrics work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `RestoreUnverified`, `StaleWriter`, `CrosswalkMismatch`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `archive_ref`, `original_operation_id`, `scope_ref`, `checkpoint_revision`, `retention_class`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** At src/observability/reconciliation_metrics.rs, use an isolated fixture for this contract: For reconciliation metrics, enforce current scope and emit versioned, redacted output. Keep the display amount while varying the exact unit, currency or commercial version applicable to this file; reject unintended coercion and leave prior scope unchanged.
