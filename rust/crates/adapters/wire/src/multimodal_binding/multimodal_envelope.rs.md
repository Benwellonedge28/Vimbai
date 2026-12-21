# Ownership

This file owns the multimodal envelope contract for Wire `multimodal_binding`. The planned target `src/multimodal_binding/multimodal_envelope.rs` appears in the [pinned master](../../WIRE-DESIGN.md) at source line 2012.

Exact planned placement: [pinned master](../../WIRE-DESIGN.md) at source line 2012; design contract only, not source implementation or execution assertion.

# Does not own

This file does not own network routing, application authorization, execution, recognition, data source authority, cash movement or ledger posting.

# Invariants

Candidate data never becomes an approved document or posted entry by serialization. Use approved library binding and explicit projection; no exposure of unauthorized contents or metadata. For multimodal envelope, bind the multimodal binding record to approved scope, version and original evidence. A typed attachment or request is data, never an authorization or command.

Reconciliation rule: A multimodal result envelope records original source reference and candidate result state separately from envelope identity.

# Integration

```text
qualified extraction references, presentation rules and destination policy
   ↓
multimodal envelope
   ↓
authorized Review and reporting readers
```

Preserve original scoped source and exact evidence; captured, extracted, reviewed, transported, applied and independently posted are distinct.

# Scalability

No semantic limit is imposed on eligible multimodal envelope work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `AccessDenied`, `SourceStale`, `UnqualifiedExtraction`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `source_revision`, `extraction_revision`, `projection_ref`, `access_revision`, `evidence_kind`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Roundtrip synthetic document candidate D1 pending in envelope E1; preserve both IDs and pending review.

Apply [W05](../../WIRE-ACCEPTANCE-173.md#w05) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
