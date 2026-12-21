# Ownership

This file owns the encoder contract for Wire `formats/protobuf`. The planned target `src/formats/protobuf/encoder.rs` appears in the [pinned master](../../../WIRE-DESIGN.md) at source line 1323.

Exact planned placement: [pinned master](../../../WIRE-DESIGN.md) at source line 1323; design contract only, not source implementation or execution assertion.

# Does not own

This file does not own network routing, application authorization, execution, recognition, data source authority, cash movement or ledger posting.

# Invariants

Validate a bounded stream and version before semantic conversion. Preserve unknown variants according to contract; reject trailing or incomplete data without silently publishing a partial record. For encoder, qualify declared version, type and configured input budget before materialization. Follow the approved codec, preserve unsupported states, and never accept partial capture as complete.

Reconciliation rule: Local protobuf encoding carries exact fixture record identity and known field types independently of the output size.

# Integration

```text
scoped input bytes and approved codec policy
   ↓
encoder
   ↓
bounded decoding and compatible handoff
```

Preserve original scoped source and exact evidence; captured, extracted, reviewed, transported, applied and independently posted are distinct.

# Scalability

No semantic limit is imposed on eligible encoder work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `InvalidFrame`, `UnsupportedCodec`, `StreamIncomplete`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `codec_edition`, `content_type`, `byte_range`, `checkpoint`, `payload_ref`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Encode fictional item Q1 with quantity integer zero and optional label absent; decode and verify Q1, zero and absence.

Apply [W03](../../../WIRE-ACCEPTANCE-173.md#w03) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
