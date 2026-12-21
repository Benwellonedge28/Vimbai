# Ownership

This file owns the operation identity binding contract for Wire `application_binding`. The planned target `src/application_binding/operation_identity_binding.rs` appears in the [pinned master](../../WIRE-DESIGN.md) at source line 2567.

Exact planned placement: [pinned master](../../WIRE-DESIGN.md) at source line 2567; design contract only, not source implementation or execution assertion.

# Does not own

This file does not own network routing, application authorization, execution, recognition, data source authority, cash movement or ledger posting.

# Invariants

Separate received, accepted, durable storage, owner application and posting. Retry ownership belongs to owning service; deterministic wire response preserves unresolved status. For operation identity binding, use current scope and established security-owner interfaces. Do not disclose unauthorized source content or metadata; no new cryptographic primitives and no elevation from input.

Reconciliation rule: A local wire operation identity representation preserves supplied record reference without interpreting it as completed effect.

# Integration

```text
owned operation evidence and qualified typed response
   ↓
operation identity binding
   ↓
request lifecycle and authorized readers
```

Preserve original scoped source and exact evidence; captured, extracted, reviewed, transported, applied and independently posted are distinct.

# Scalability

No semantic limit is imposed on eligible operation identity binding work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `EffectUnknown`, `EditionStale`, `DuplicateConflict`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `original_operation_id`, `scope_ref`, `state_kind`, `owner_effect_ref`, `writer_epoch`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Roundtrip hypothetical administrative operation O1 pending; verify exact ID and pending status.

Apply [W04](../../WIRE-ACCEPTANCE-173.md#w04) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
