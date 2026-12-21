# Ownership

This file owns the migration / execution module surface contract for Offline Sync `migration/execution`. The planned target `src/migration/execution/mod.rs` appears in the [pinned master](../../../OFFLINE-SYNC-DESIGN.md) at pinned source line 2508.

# Does not own

This file does not own Book profile selection, identity or grant issuance, security primitives, accounting, ledger posting or durable transaction implementation.

# Invariants

Verified contents alone cannot activate writers. Preserve unresolved operations and invalidate stale cache after authority changes. Check cross-references before cutover and stage incomplete migrations. Expose only these mapped local interfaces: `migration_checkpoint.rs`, `migration_plan.rs`, `migration_reconciliation.rs`, `migration_validation.rs`. Importing the module changes no authority or durable state.

Migration stages versioned records in isolation and publishes only after coverage, references and required owner qualification are established.

# Integration

```text
qualified local checkpoints and frozen recovery inputs
   ↓
migration / execution module surface
   ↓
read-only restoration and restart verification
```

Preserve original scoped source and exact evidence; locally saved, transport accepted, durably stored, applied by owner, and posted are distinct.

# Scalability

No semantic limit is imposed on eligible migration / execution module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `RestoreUnverified`, `StaleWriter`, `CrosswalkMismatch`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `archive_ref`, `original_operation_id`, `scope_ref`, `checkpoint_revision`, `retention_class`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Stage a snapshot with the expected row count but one missing owner link. Validation is incomplete and the original active dataset remains unchanged.

Original acceptance context: Apply [S06](../../../OFFLINE-SYNC-ACCEPTANCE-167.md#s06) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
