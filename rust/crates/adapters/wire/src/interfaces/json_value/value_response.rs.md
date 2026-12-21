# Ownership

This file owns the value response contract for Wire `interfaces/json_value`. The planned target `src/interfaces/json_value/value_response.rs` appears in the [pinned master](../../../WIRE-DESIGN.md) at source line 2487.

Exact repository placement verified against pinned master line 2487; planned design only, not implementation evidence.

# Does not own

This file does not own network routing, application authorization, execution, recognition, data source authority, cash movement or ledger posting.

# Invariants

Validate a bounded stream and version before semantic conversion. Preserve unknown variants according to contract; reject trailing or incomplete data without silently publishing a partial record. For value response, distinguish proposed, scoped, qualified and applied states. Require independently owned evidence for effects, not a transport or predictor label.

Reconciliation rule: Preserve response representation and owner outcome provenance independently.

# Integration

```text
scoped input bytes and approved codec policy
   ↓
value response
   ↓
bounded decoding and compatible handoff
```

Preserve original scoped source and exact evidence; captured, extracted, reviewed, transported, applied and independently posted are distinct.

# Scalability

No semantic limit is imposed on eligible value response work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `InvalidFrame`, `UnsupportedCodec`, `StreamIncomplete`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `codec_edition`, `content_type`, `byte_range`, `checkpoint`, `payload_ref`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Two response objects have same fields but independent owner result references; retain each identity.

Apply [W03](../../../WIRE-ACCEPTANCE-173.md#w03) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
