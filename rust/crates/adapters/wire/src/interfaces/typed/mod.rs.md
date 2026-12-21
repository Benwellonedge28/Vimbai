# Ownership

This file owns the interfaces / typed module surface contract for Wire `interfaces/typed`. The planned target `src/interfaces/typed/mod.rs` appears in the [pinned master](../../../WIRE-DESIGN.md) at source line 2503.

Exact repository placement verified against pinned master line 2503; planned design only, not implementation evidence.

# Does not own

This file does not own network routing, application authorization, execution, recognition, data source authority, cash movement or ledger posting.

# Invariants

Validate a bounded stream and version before semantic conversion. Preserve unknown variants according to contract; reject trailing or incomplete data without silently publishing a partial record. Expose only the mapped local interfaces: `typed_conversion.rs`, `typed_request.rs`, `typed_response.rs`. Importing starts neither processing nor financial effects.

Reconciliation rule: Expose typed request, response and conversion interfaces preserving codec edition and independent source outcome.

# Integration

```text
scoped input bytes and approved codec policy
   ↓
interfaces / typed module surface
   ↓
bounded decoding and compatible handoff
```

Preserve original scoped source and exact evidence; captured, extracted, reviewed, transported, applied and independently posted are distinct.

# Scalability

No semantic limit is imposed on eligible interfaces / typed module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `InvalidFrame`, `UnsupportedCodec`, `StreamIncomplete`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `codec_edition`, `content_type`, `byte_range`, `checkpoint`, `payload_ref`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): A valid typed response lacks a verified result receipt; record shape valid and owner outcome unknown.

Apply [W03](../../../WIRE-ACCEPTANCE-173.md#w03) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
