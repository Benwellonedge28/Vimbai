# Ownership

This file owns the frame length contract for Wire `streaming/framing`. The planned target `src/streaming/framing/frame_length.rs` appears in the [pinned master](../../../WIRE-DESIGN.md) at source line 1671.

Exact planned placement: [pinned master](../../../WIRE-DESIGN.md) at source line 1671; design contract only, not source implementation or execution assertion.

# Does not own

This file does not own network routing, application authorization, execution, recognition, data source authority, cash movement or ledger posting.

# Invariants

Validate a bounded stream and version before semantic conversion. Preserve unknown variants according to contract; reject trailing or incomplete data without silently publishing a partial record. For frame length, qualify declared version, type and configured input budget before materialization. Follow the approved codec, preserve unsupported states, and never accept partial capture as complete.

Reconciliation rule: Frame length metadata distinguishes the declared encoded size from the observed local fixture bytes and result completeness.

# Integration

```text
scoped input bytes and approved codec policy
   ↓
frame length
   ↓
bounded decoding and compatible handoff
```

Preserve original scoped source and exact evidence; captured, extracted, reviewed, transported, applied and independently posted are distinct.

# Scalability

No semantic limit is imposed on eligible frame length work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `InvalidFrame`, `UnsupportedCodec`, `StreamIncomplete`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `codec_edition`, `content_type`, `byte_range`, `checkpoint`, `payload_ref`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Read a synthetic fixture frame with declared extent greater than available bytes; return incomplete until sufficient bytes are present.

Apply [W03](../../../WIRE-ACCEPTANCE-173.md#w03) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
