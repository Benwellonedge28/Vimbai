# Ownership

This file owns the replication / planning module surface contract for Offline Sync `replication/planning`. The planned target `src/replication/planning/mod.rs` appears in the [pinned master](../../../OFFLINE-SYNC-DESIGN.md) at source line 974.

Exact repository placement verified against [pinned master](../../../OFFLINE-SYNC-DESIGN.md) line 974 for `rust/crates/platform/offline-sync/src/replication/planning/mod.rs`. Planned design only, not implementation evidence.

# Does not own

This file does not own Book profile selection, identity or grant issuance, security primitives, accounting, ledger posting or durable transaction implementation.

# Invariants

Distinguish equivalent delivery from concurrent inconsistent edits. Clock claims alone must not resolve protected conflicts, and absent records on partial replicas are not deletions. Expose only these mapped local interfaces: `dependency_plan.rs`, `missing_operation_plan.rs`, `replica_inventory.rs`, `transfer_plan.rs`. Importing the module changes no authority or durable state.

Reconciliation rule: Planning facade exposes dependency, missing operation, replica inventory and transfer plan descriptors as proposals, not network transfer or applied state.

Exact direct planned child contracts: `dependency_plan.rs.md`, `missing_operation_plan.rs.md`, `replica_inventory.rs.md`, `transfer_plan.rs.md`.

# Integration

```text
validated replica histories and explicit resolution policy
   ↓
replication / planning module surface
   ↓
conflict review or eligible owner application
```

Preserve original scoped source and exact evidence; locally saved, transport accepted, durably stored, applied by owner, and posted are distinct.

# Scalability

No semantic limit is imposed on eligible replication / planning module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `ConflictUnresolved`, `IncompleteReplica`, `PolicyUnavailable`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `replica_id`, `base_revision`, `conflict_ref`, `policy_edition`, `qualified_outcome`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): One fixture plan contains inventory cut X, missing range R and a proposed transfer descriptor T with no observed result; facade exposes all as separate evidence and no completion.

Case trace: [s05](../../../OFFLINE-SYNC-ACCEPTANCE-167.md#s05).

Apply [S05](../../../OFFLINE-SYNC-ACCEPTANCE-167.md#s05) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
