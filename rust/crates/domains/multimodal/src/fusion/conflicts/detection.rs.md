# Ownership

This file owns the detection contract for Multimodal `fusion/conflicts`. The planned target `src/fusion/conflicts/detection.rs` appears in the [pinned master](../../../MULTIMODAL-DESIGN.md) at source line 1384.


Exact planned placement: [pinned master](../../../MULTIMODAL-DESIGN.md) at source line 1384; design contract only, not a source implementation or execution assertion.

# Does not own

This file does not own issued documents, Book roles, legal or accounting interpretation, cash movement, arbitrary provider actions or ledger posting.

# Invariants

Observed text, normalized candidate and accepted value are independent. Poor or conflicting evidence remains unresolved; never replace unknown currency/amount with zero. For detection, bind the fusion / conflicts record to approved scope, version and original evidence. A typed attachment or request is data, never an authorization or command.

Reconciliation rule: A conflict identifies both differing candidates and their revisions rather than discarding the earlier one.

# Integration

```text
versioned media derivative and approved recognition outcome
   ↓
detection
   ↓
human correction and structured proposal
```

Preserve original scoped source and exact evidence; captured, extracted, reviewed, transported, applied and independently posted are distinct.

# Scalability

No semantic limit is imposed on eligible detection work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `AmbiguousField`, `ConfidenceUnavailable`, `IncompleteEvidence`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `span_ref`, `observed_value`, `normalized_value`, `confidence_kind`, `extractor_revision`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific acceptance (NotRun): Supply totals 12.00 and 12.50 from two fictional receipt derivatives; mark discrepancy and keep both values open.

Apply [M03](../../../MULTIMODAL-ACCEPTANCE-173.md#m03) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
