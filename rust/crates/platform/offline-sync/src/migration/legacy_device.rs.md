# Ownership

This file owns the legacy device contract for Offline Sync `migration`. The planned target `src/migration/legacy_device.rs` appears in the [pinned master](../../OFFLINE-SYNC-DESIGN.md) at pinned source line 2486.

# Does not own

This file does not own Book profile selection, identity or grant issuance, security primitives, accounting, ledger posting or durable transaction implementation.

# Invariants

Verified contents alone cannot activate writers. Preserve unresolved operations and invalidate stale cache after authority changes. Check cross-references before cutover and stage incomplete migrations. For legacy device, bind the migration record to a stable scoped reference and effective edition; separate the planned, applied and independently verified states.

A legacy device conversion preserves the historical reference and records an explicit unknown mapping when old IDs are ambiguous.

# Integration

```text
qualified local checkpoints and frozen recovery inputs
   ↓
legacy device
   ↓
read-only restoration and restart verification
```

Preserve original scoped source and exact evidence; locally saved, transport accepted, durably stored, applied by owner, and posted are distinct.

# Scalability

No semantic limit is imposed on eligible legacy device work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `RestoreUnverified`, `StaleWriter`, `CrosswalkMismatch`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `archive_ref`, `original_operation_id`, `scope_ref`, `checkpoint_revision`, `retention_class`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Import two old device records sharing a display name but different historical IDs. Keep two records and leave unmapped owner identity unresolved.

Original acceptance context: Apply [S06](../../OFFLINE-SYNC-ACCEPTANCE-167.md#s06) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
