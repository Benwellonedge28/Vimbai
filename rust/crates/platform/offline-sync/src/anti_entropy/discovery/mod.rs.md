# Ownership

This file owns the anti entropy / discovery module surface contract for Offline Sync `anti_entropy/discovery`. The planned target `src/anti_entropy/discovery/mod.rs` appears in the [pinned master](../../../OFFLINE-SYNC-DESIGN.md) at source line 1444.

Exact repository placement verified against [pinned master](../../../OFFLINE-SYNC-DESIGN.md) line 1444 for `rust/crates/platform/offline-sync/src/anti_entropy/discovery/mod.rs`. Planned design only, not implementation evidence.

# Does not own

This file does not own Book profile selection, identity or grant issuance, security primitives, accounting, ledger posting or durable transaction implementation.

# Invariants

Distinguish equivalent delivery from concurrent inconsistent edits. Clock claims alone must not resolve protected conflicts, and absent records on partial replicas are not deletions. Expose only these mapped local interfaces: `discovery_plan.rs`, `divergent_range.rs`, `missing_range.rs`, `operation_discovery.rs`. Importing the module changes no authority or durable state.

Reconciliation rule: Discovery module is the owner-local read-only boundary for discovery plan, missing and divergent range and original-operation observation descriptors, not a peer connection or repair execution interface.

Exact direct planned child contracts: `discovery_plan.rs.md`, `divergent_range.rs.md`, `missing_range.rs.md`, `operation_discovery.rs.md`.

# Integration

```text
validated replica histories and explicit resolution policy
   ↓
anti entropy / discovery module surface
   ↓
conflict review or eligible owner application
```

Preserve original scoped source and exact evidence; locally saved, transport accepted, durably stored, applied by owner, and posted are distinct.

# Scalability

No semantic limit is imposed on eligible anti entropy / discovery module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `ConflictUnresolved`, `IncompleteReplica`, `PolicyUnavailable`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `replica_id`, `base_revision`, `conflict_ref`, `policy_edition`, `qualified_outcome`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): A fixture has an incomplete discovery-plan descriptor, a divergent range descriptor B and a missing range C; facade exposes each as separate metadata and imports without generating repair or owner outcomes.

Case trace: [s05](../../../OFFLINE-SYNC-ACCEPTANCE-167.md#s05).

Apply [S05](../../../OFFLINE-SYNC-ACCEPTANCE-167.md#s05) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
