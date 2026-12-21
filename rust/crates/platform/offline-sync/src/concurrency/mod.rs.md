# Ownership

This file owns the concurrency module surface contract for Offline Sync `concurrency`. The planned target `src/concurrency/mod.rs` appears in the [pinned master](../../OFFLINE-SYNC-DESIGN.md) at pinned source line 1909.

# Does not own

This file does not own Book profile selection, identity or grant issuance, security primitives, accounting, ledger posting or durable transaction implementation.

# Invariants

Verified contents alone cannot activate writers. Preserve unresolved operations and invalidate stale cache after authority changes. Check cross-references before cutover and stage incomplete migrations. Expose only these mapped local interfaces: `authority_epoch_binding.rs`, `concurrency_reconciliation.rs`, `concurrent_application.rs`, `concurrent_pull.rs`, `concurrent_push.rs`, `expected_revision.rs`, `fencing_reference.rs`, `lease_binding.rs`, `replica_generation_binding.rs`, `replication_claim.rs`. Importing the module changes no authority or durable state.

Concurrent work for independent Books may advance separately, but one scope’s partially applied group cannot become visible as complete.

# Integration

```text
qualified local checkpoints and frozen recovery inputs
   ↓
concurrency module surface
   ↓
read-only restoration and restart verification
```

Preserve original scoped source and exact evidence; locally saved, transport accepted, durably stored, applied by owner, and posted are distinct.

# Scalability

No semantic limit is imposed on eligible concurrency module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `RestoreUnverified`, `StaleWriter`, `CrosswalkMismatch`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `archive_ref`, `original_operation_id`, `scope_ref`, `checkpoint_revision`, `retention_class`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Run A and B in parallel; interrupt A after one accepted member. B finishes, A remains partial and no joined success is exposed.

Original acceptance context: Apply [S06](../../OFFLINE-SYNC-ACCEPTANCE-167.md#s06) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
