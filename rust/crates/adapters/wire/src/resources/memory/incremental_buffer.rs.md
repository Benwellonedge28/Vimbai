# Ownership

This file owns the incremental buffer contract for Wire `resources/memory`. The planned target `src/resources/memory/incremental_buffer.rs` appears in the [pinned master](../../../WIRE-DESIGN.md) at source line 2703.

Exact planned placement: [pinned master](../../../WIRE-DESIGN.md) at source line 2703; design contract only, not source implementation or execution assertion.

# Does not own

This file does not own network routing, application authorization, execution, recognition, data source authority, cash movement or ledger posting.

# Invariants

Validate a bounded stream and version before semantic conversion. Preserve unknown variants according to contract; reject trailing or incomplete data without silently publishing a partial record. For incremental buffer, bind the resources / memory record to approved scope, version and original evidence. A typed attachment or request is data, never an authorization or command.

Reconciliation rule: An isolated local buffer result records only the observed complete record prefix and identifies remaining work when its declared budget is exhausted.

# Integration

```text
scoped input bytes and approved codec policy
   ↓
incremental buffer
   ↓
bounded decoding and compatible handoff
```

Preserve original scoped source and exact evidence; captured, extracted, reviewed, transported, applied and independently posted are distinct.

# Scalability

No semantic limit is imposed on eligible incremental buffer work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `InvalidFrame`, `UnsupportedCodec`, `StreamIncomplete`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `codec_edition`, `content_type`, `byte_range`, `checkpoint`, `payload_ref`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): A fictional byte fixture contains three records with configured budget covering two; report two and incomplete remainder rather than complete success.

Apply [W03](../../../WIRE-ACCEPTANCE-173.md#w03) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
