# Ownership

This file owns the replication module surface contract for Offline Sync `replication`. The planned target `src/replication/mod.rs` appears in the [pinned master](../../OFFLINE-SYNC-DESIGN.md) at source line 967.

Exact owning design pin: [rust/crates/platform/offline-sync/OFFLINE-SYNC-DESIGN.md:967](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/platform/offline-sync/OFFLINE-SYNC-DESIGN.md#L967).

# Does not own

This file does not own Book profile selection, identity or grant issuance, security primitives, accounting, ledger posting or durable transaction implementation.

# Invariants

Distinguish equivalent delivery from concurrent inconsistent edits. Clock claims alone must not resolve protected conflicts, and absent records on partial replicas are not deletions. Expose only these mapped local interfaces: `completion/`, `execution/`, `planning/`, `replication_context.rs`, `replication_plan.rs`, `replication_policy.rs`, `replication_result.rs`. Importing the module changes no authority or durable state.

**File-specific invariant:** Expose exactly these owner-local direct contracts: completion/mod.rs, execution/mod.rs, planning/mod.rs, replication_context.rs, replication_plan.rs, replication_policy.rs, replication_result.rs; complete declaration closure preserves interfaces and scope, not authorization issuance, current membership, execution or owner effect. Direct owner-local child contracts: `completion/mod.rs.md`, `execution/mod.rs.md`, `planning/mod.rs.md`, `replication_context.rs.md`, `replication_plan.rs.md`, `replication_policy.rs.md`, `replication_result.rs.md`.

# Integration

```text
validated replica histories and explicit resolution policy
   ↓
replication module surface
   ↓
conflict review or eligible owner application
```

Preserve original scoped source and exact evidence; locally saved, transport accepted, durably stored, applied by owner, and posted are distinct.

# Scalability

No semantic limit is imposed on eligible replication module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `ConflictUnresolved`, `IncompleteReplica`, `PolicyUnavailable`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `replica_id`, `base_revision`, `conflict_ref`, `policy_edition`, `qualified_outcome`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

Apply [S05](../../OFFLINE-SYNC-ACCEPTANCE-167.md#s05) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.

**File-specific proposed acceptance (NotRun):** Proposed isolated interface-manifest fixture for src/replication expects all 7 direct children. Omit replication_result.rs to obtain incomplete interface closure, then restore descriptor; closure alone grants no access or operation and runtime is NotRun.

Original acceptance trace: `rust/crates/platform/offline-sync/OFFLINE-SYNC-ACCEPTANCE-167.md#s05`. This is design qualification only; execution and owner acceptance remain NotRun.
