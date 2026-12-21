# Ownership

This file owns the spine detection contract for Multimodal `reconstruction/physical_books`. The planned target `src/reconstruction/physical_books/spine_detection.rs` appears in the [pinned master](../../../MULTIMODAL-DESIGN.md) at source line 1142.


Exact planned placement: [pinned master](../../../MULTIMODAL-DESIGN.md) at source line 1142; design contract only, not a source implementation or execution assertion.

# Does not own

This file does not own issued documents, Book roles, legal or accounting interpretation, cash movement, arbitrary provider actions or ledger posting.

# Invariants

Correction appends and identifies source evidence; a prior approval cannot apply to a material edit. A review or organized status does not independently prove posting. For spine detection, bind the reconstruction / physical books record to approved scope, version and original evidence. A typed attachment or request is data, never an authorization or command.

Reconciliation rule: A possible spine separates candidate page regions but cannot itself establish the number of accepted pages.

# Integration

```text
authorized revision edit or read acceptance
   ↓
spine detection
   ↓
document owner and Accounting draft intake
```

Preserve original scoped source and exact evidence; captured, extracted, reviewed, transported, applied and independently posted are distinct.

# Scalability

No semantic limit is imposed on eligible spine detection work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `ReviewStale`, `RevisionMismatch`, `PostingUnknown`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `capture_revision`, `correction_ref`, `review_ref`, `accepted_value`, `durable_receipt_ref`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific acceptance (NotRun): A synthetic open notebook includes a central fold; return two candidate regions and require review before counting accepted pages.

Apply [M04](../../../MULTIMODAL-ACCEPTANCE-173.md#m04) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
