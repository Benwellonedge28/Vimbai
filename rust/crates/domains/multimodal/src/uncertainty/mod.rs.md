# Ownership

This file owns the uncertainty module surface contract for Multimodal `uncertainty`. The planned target `src/uncertainty/mod.rs` appears in the [pinned master](../../MULTIMODAL-DESIGN.md) at corrected exact source line 1462.

# Does not own

This file does not own issued documents, Book roles, legal or accounting interpretation, cash movement, arbitrary provider actions or ledger posting.

# Invariants

Observed text, normalized candidate and accepted value are independent. Poor or conflicting evidence remains unresolved; never replace unknown currency/amount with zero. Expose only exact direct local interfaces: `alternatives.rs`, `assumptions.rs`, `calibration.rs`, `confidence.rs`, `contradictions.rs`, `missing_information.rs`, `propagation.rs`, `thresholds.rs`. Separate sibling verification contracts: `src/verification/arithmetic.rs`, `src/verification/completeness.rs`, `src/verification/consistency.rs`, `src/verification/cross_document.rs`, `src/verification/currency.rs`, `src/verification/dates.rs`, `src/verification/duplicates.rs`, `src/verification/independent_evidence.rs`, `src/verification/review_requirements.rs`. Importing starts neither processing nor financial effects.

Reconciliation rule: Uncertainty descriptors record missing, ambiguous and confidence states separately from independent verification outcomes; the verification sibling contracts supply qualified result evidence without recasting uncertainty as zero.

# Integration

```text
versioned media derivative and approved recognition outcome
   ↓
uncertainty module surface
   ↓
human correction and structured proposal
```

Preserve original scoped source and exact evidence; captured, extracted, reviewed, transported, applied and independently posted are distinct.

# Scalability

No semantic limit is imposed on eligible uncertainty module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `AmbiguousField`, `ConfidenceUnavailable`, `IncompleteEvidence`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `span_ref`, `observed_value`, `normalized_value`, `confidence_kind`, `extractor_revision`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): A synthetic amount candidate has an unavailable confidence value and a separate qualified equality observation. Keep uncertainty unavailable and preserve independent verification status; do not impute an amount or claim acceptance.

Apply [M03](../../MULTIMODAL-ACCEPTANCE-173.md#m03) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
