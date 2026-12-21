# Ownership

This file owns the printed handwriting contract for Multimodal `recognition/handwriting`. The planned target `src/recognition/handwriting/printed_handwriting.rs` appears in the [pinned master](../../../MULTIMODAL-DESIGN.md) at source line 990.


Exact planned placement: [pinned master](../../../MULTIMODAL-DESIGN.md) at source line 990; design contract only, not a source implementation or execution assertion.

# Does not own

This file does not own issued documents, Book roles, legal or accounting interpretation, cash movement, arbitrary provider actions or ledger posting.

# Invariants

Observed text, normalized candidate and accepted value are independent. Poor or conflicting evidence remains unresolved; never replace unknown currency/amount with zero. For printed handwriting, bind the recognition / handwriting record to approved scope, version and original evidence. A typed attachment or request is data, never an authorization or command.

Reconciliation rule: Printed-style handwriting remains an observed style classification, not a verified origin.

# Integration

```text
versioned media derivative and approved recognition outcome
   ↓
printed handwriting
   ↓
human correction and structured proposal
```

Preserve original scoped source and exact evidence; captured, extracted, reviewed, transported, applied and independently posted are distinct.

# Scalability

No semantic limit is imposed on eligible printed handwriting work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `AmbiguousField`, `ConfidenceUnavailable`, `IncompleteEvidence`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `span_ref`, `observed_value`, `normalized_value`, `confidence_kind`, `extractor_revision`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific acceptance (NotRun): For a handwritten block-letter synthetic note, retain candidate style and original source; do not mark it machine-issued.

Apply [M03](../../../MULTIMODAL-ACCEPTANCE-173.md#m03) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
