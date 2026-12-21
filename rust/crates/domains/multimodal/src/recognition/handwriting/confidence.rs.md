# Ownership

This file owns the confidence contract for Multimodal `recognition/handwriting`. The planned target `src/recognition/handwriting/confidence.rs` appears in the [pinned master](../../../MULTIMODAL-DESIGN.md) at source line 996.


Exact planned placement: [pinned master](../../../MULTIMODAL-DESIGN.md) at source line 996; design contract only, not a source implementation or execution assertion.

# Does not own

This file does not own issued documents, Book roles, legal or accounting interpretation, cash movement, arbitrary provider actions or ledger posting.

# Invariants

Observed text, normalized candidate and accepted value are independent. Poor or conflicting evidence remains unresolved; never replace unknown currency/amount with zero. Carry observed/unknown confidence state, provider edition and source span; a numeric score never substitutes for explicit approval or independent evidence.

Reconciliation rule: Confidence is a property of one candidate and cannot attest to document correctness or posting.

# Integration

```text
versioned media derivative and approved recognition outcome
   ↓
confidence
   ↓
human correction and structured proposal
```

Preserve original scoped source and exact evidence; captured, extracted, reviewed, transported, applied and independently posted are distinct.

# Scalability

No semantic limit is imposed on eligible confidence work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `AmbiguousField`, `ConfidenceUnavailable`, `IncompleteEvidence`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `span_ref`, `observed_value`, `normalized_value`, `confidence_kind`, `extractor_revision`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific acceptance (NotRun): Give two fictional text candidates with equal confidence and different values; expose uncertainty, not a committed choice.

Apply [M03](../../../MULTIMODAL-ACCEPTANCE-173.md#m03) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
