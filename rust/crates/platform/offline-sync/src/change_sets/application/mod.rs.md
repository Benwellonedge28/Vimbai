# Ownership

This file owns the change sets / application module surface contract for Offline Sync `change_sets/application`. The planned target `src/change_sets/application/mod.rs` appears in the [pinned master](../../../OFFLINE-SYNC-DESIGN.md) at pinned source line 918.

# Does not own

This file does not own Book profile selection, identity or grant issuance, security primitives, accounting, ledger posting or durable transaction implementation.

# Invariants

Separate local save, transport acceptance, durable sync storage, owner application and posting. Resolve unknown effects by original scoped ID; same identity with changed payload is conflict, not retry. Expose only these mapped local interfaces: `change_set_application.rs`, `change_set_plan.rs`, `change_set_result.rs`. Importing the module changes no authority or durable state.

Application advances only from authoritative owner acceptance, recording exact original operation identity per group member.

# Integration

```text
source operation and versioned change references
   ↓
change sets / application module surface
   ↓
authorized delivery and qualified effect lookup
```

Preserve original scoped source and exact evidence; locally saved, transport accepted, durably stored, applied by owner, and posted are distinct.

# Scalability

No semantic limit is imposed on eligible change sets / application module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `PayloadConflict`, `OutcomeUnknown`, `SequenceGap`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `original_operation_id`, `change_digest_ref`, `stream_sequence`, `causal_ref`, `outcome_kind`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Send a group of two draft changes and return one owner acceptance before interruption. Recovery shows one applied and one pending rather than applying the whole group again.

Original acceptance context: Apply [S03](../../../OFFLINE-SYNC-ACCEPTANCE-167.md#s03) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
