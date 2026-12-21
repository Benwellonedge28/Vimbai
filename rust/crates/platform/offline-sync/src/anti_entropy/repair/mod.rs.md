# Ownership

This file owns the anti entropy / repair module surface contract for Offline Sync `anti_entropy/repair`. The planned target `src/anti_entropy/repair/mod.rs` appears in the [pinned master](../../../OFFLINE-SYNC-DESIGN.md) at source line 1451.

Exact owning design pin: [rust/crates/platform/offline-sync/OFFLINE-SYNC-DESIGN.md:1451](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/platform/offline-sync/OFFLINE-SYNC-DESIGN.md#L1451).

# Does not own

This file does not own Book profile selection, identity or grant issuance, security primitives, accounting, ledger posting or durable transaction implementation.

# Invariants

Distinguish equivalent delivery from concurrent inconsistent edits. Clock claims alone must not resolve protected conflicts, and absent records on partial replicas are not deletions. Expose only these mapped local interfaces: `repair_request.rs`, `repair_result.rs`, `repair_validation.rs`. Importing the module changes no authority or durable state.

**File-specific invariant:** Repair facade declares local proposal, validation and reported repair outcome interfaces. Incomplete candidate coverage cannot qualify replacement; module import performs no repair. Direct owner-local child contracts: `repair_request.rs.md`, `repair_result.rs.md`, `repair_validation.rs.md`.

# Integration

```text
validated replica histories and explicit resolution policy
   ↓
anti entropy / repair module surface
   ↓
conflict review or eligible owner application
```

Preserve original scoped source and exact evidence; locally saved, transport accepted, durably stored, applied by owner, and posted are distinct.

# Scalability

No semantic limit is imposed on eligible anti entropy / repair module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `ConflictUnresolved`, `IncompleteReplica`, `PolicyUnavailable`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `replica_id`, `base_revision`, `conflict_ref`, `policy_edition`, `qualified_outcome`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

Apply [S05](../../../OFFLINE-SYNC-ACCEPTANCE-167.md#s05) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.

**File-specific proposed acceptance (NotRun):** Toy repair proposal spans ranges A and B but proof reference only covers A. Return incomplete and preserve current replica observation.

Original acceptance trace: `rust/crates/platform/offline-sync/OFFLINE-SYNC-ACCEPTANCE-167.md#s05`. This is design qualification only; execution and owner acceptance remain NotRun.
