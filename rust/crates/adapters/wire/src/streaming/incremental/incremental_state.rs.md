# Ownership

This file owns the incremental state contract for Wire `streaming/incremental`. The planned target `src/streaming/incremental/incremental_state.rs` appears in the [pinned master](../../../WIRE-DESIGN.md) at source line 1681.

Exact planned placement: [pinned master](../../../WIRE-DESIGN.md) at source line 1681; design contract only, not source implementation or execution assertion.

# Does not own

This file does not own network routing, application authorization, execution, recognition, data source authority, cash movement or ledger posting.

# Invariants

Validate a bounded stream and version before semantic conversion. Preserve unknown variants according to contract; reject trailing or incomplete data without silently publishing a partial record. For incremental state, bind the streaming / incremental record to approved scope, version and original evidence. A typed attachment or request is data, never an authorization or command.

Reconciliation rule: A local incremental representation state retains current source position and completed record references independently.

# Integration

```text
scoped input bytes and approved codec policy
   ↓
incremental state
   ↓
bounded decoding and compatible handoff
```

Preserve original scoped source and exact evidence; captured, extracted, reviewed, transported, applied and independently posted are distinct.

# Scalability

No semantic limit is imposed on eligible incremental state work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `InvalidFrame`, `UnsupportedCodec`, `StreamIncomplete`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `codec_edition`, `content_type`, `byte_range`, `checkpoint`, `payload_ref`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Read fixture state after record A and part of B; show A complete, B incomplete and preserved source progress descriptor.

Apply [W03](../../../WIRE-ACCEPTANCE-173.md#w03) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
