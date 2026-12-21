# Ownership

This file owns the merge / convergent data module surface contract for Offline Sync `merge/convergent_data`. The planned target `src/merge/convergent_data/mod.rs` appears in the [pinned master](../../../OFFLINE-SYNC-DESIGN.md) at pinned source line 1354.

# Does not own

This file does not own Book profile selection, identity or grant issuance, security primitives, accounting, ledger posting or durable transaction implementation.

# Invariants

Distinguish equivalent delivery from concurrent inconsistent edits. Clock claims alone must not resolve protected conflicts, and absent records on partial replicas are not deletions. Expose only these mapped local interfaces: `convergence_validation.rs`, `operation_merge.rs`, `state_merge.rs`, `supported_type_binding.rs`. Importing the module changes no authority or durable state.

Ordinary nonfinancial fields may converge by explicitly declared strategy only; protected financial values remain owner decisions.

# Integration

```text
validated replica histories and explicit resolution policy
   ↓
merge / convergent data module surface
   ↓
conflict review or eligible owner application
```

Preserve original scoped source and exact evidence; locally saved, transport accepted, durably stored, applied by owner, and posted are distinct.

# Scalability

No semantic limit is imposed on eligible merge / convergent data module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `ConflictUnresolved`, `IncompleteReplica`, `PolicyUnavailable`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `replica_id`, `base_revision`, `conflict_ref`, `policy_edition`, `qualified_outcome`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Merge two independent preference labels using supported rules, then compare two differing protected balances. Labels converge deterministically; balances remain separate.

Original acceptance context: Apply [S05](../../../OFFLINE-SYNC-ACCEPTANCE-167.md#s05) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
