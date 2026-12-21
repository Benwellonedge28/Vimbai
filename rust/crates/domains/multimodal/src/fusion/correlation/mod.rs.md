# Ownership

This file owns the fusion / correlation module surface contract for Multimodal `fusion/correlation`. The planned target `src/fusion/correlation/mod.rs` appears in the [pinned master](../../../MULTIMODAL-DESIGN.md) at source line 1370.

Exact planned placement: [pinned master](../../../MULTIMODAL-DESIGN.md) at source line 1370; design contract only, not source implementation or execution assertion.

# Does not own

This file does not own issued documents, Book roles, legal or accounting interpretation, cash movement, arbitrary provider actions or ledger posting.

# Invariants

Observed text, normalized candidate and accepted value are independent. Poor or conflicting evidence remains unresolved; never replace unknown currency/amount with zero. Expose only the mapped local interfaces: `documents.rs`, `entities.rs`, `events.rs`. Importing starts neither processing nor financial effects.

Reconciliation rule: The document correlation facade preserves source document and event references independently from candidate entity associations. Direct child contracts: `documents.rs`, `entities.rs`, `events.rs`.

# Integration

```text
versioned media derivative and approved recognition outcome
   ↓
fusion / correlation module surface
   ↓
human correction and structured proposal
```

Preserve original scoped source and exact evidence; captured, extracted, reviewed, transported, applied and independently posted are distinct.

# Scalability

No semantic limit is imposed on eligible fusion / correlation module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `AmbiguousField`, `ConfidenceUnavailable`, `IncompleteEvidence`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `span_ref`, `observed_value`, `normalized_value`, `confidence_kind`, `extractor_revision`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Read hypothetical document D1 and event E1 linked to candidate supplier A; expose three distinct references and association unresolved before review.

Apply [M03](../../../MULTIMODAL-ACCEPTANCE-173.md#m03) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
