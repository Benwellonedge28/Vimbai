# Ownership

This file owns the legacy payloads contract for Multimodal `compatibility`. The planned target `src/compatibility/legacy_payloads.rs` appears in the [pinned master](../../MULTIMODAL-DESIGN.md) at source line 2432.

Exact planned placement: [pinned master](../../MULTIMODAL-DESIGN.md) at source line 2432; design contract only, not source implementation or execution assertion.

# Does not own

This file does not own issued documents, Book roles, legal or accounting interpretation, cash movement, arbitrary provider actions or ledger posting.

# Invariants

Use original operation to reconcile unknown write outcomes. Archive restore preserves typed candidate and accepted states but does not restore permissions or posting. For legacy payloads, bind the compatibility record to approved scope, version and original evidence. A typed attachment or request is data, never an authorization or command.

Reconciliation rule: Legacy document payloads retain the original declared document type and version as metadata, and an unmapped label stays unresolved.

# Integration

```text
durable capture checkpoint and scoped historical evidence
   ↓
legacy payloads
   ↓
recoverable capture and verification review
```

Preserve original scoped source and exact evidence; captured, extracted, reviewed, transported, applied and independently posted are distinct.

# Scalability

No semantic limit is imposed on eligible legacy payloads work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `CrosswalkMismatch`, `CommitUnknown`, `StaleWriter`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `original_operation_id`, `source_record_id`, `target_ref`, `checkpoint`, `writer_epoch`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Read synthetic legacy document payload type X without a mapped edition; preserve X and compatibility unresolved rather than assigning a default type.

Apply [M06](../../MULTIMODAL-ACCEPTANCE-173.md#m06) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
