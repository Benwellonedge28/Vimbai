# Ownership

This file owns the distributed conformance contract for Wire `distributed_binding`. The planned target `src/distributed_binding/distributed_conformance.rs` appears in the [pinned master](../../WIRE-DESIGN.md) at source line 2653.

Exact repository placement verified against pinned master line 2653; planned design only, not implementation evidence.

# Does not own

This file does not own network routing, application authorization, execution, recognition, data source authority, cash movement or ledger posting.

# Invariants

Separate received, accepted, durable storage, owner application and posting. Retry ownership belongs to owning service; deterministic wire response preserves unresolved status. For distributed conformance, bind the distributed binding record to approved scope, version and original evidence. A typed attachment or request is data, never an authorization or command.

Reconciliation rule: Distributed conformance reporting retains original wire representation edition and measured coverage independently from any owner result.

# Integration

```text
owned operation evidence and qualified typed response
   ↓
distributed conformance
   ↓
request lifecycle and authorized readers
```

Preserve original scoped source and exact evidence; captured, extracted, reviewed, transported, applied and independently posted are distinct.

# Scalability

No semantic limit is imposed on eligible distributed conformance work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `EffectUnknown`, `EditionStale`, `DuplicateConflict`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `original_operation_id`, `scope_ref`, `state_kind`, `owner_effect_ref`, `writer_epoch`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Two synthetic samples share the same declared edition but have different tested coverage; report each coverage and leave owner outcomes unknown.

Apply [W04](../../WIRE-ACCEPTANCE-173.md#w04) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
