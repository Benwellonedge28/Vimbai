# Ownership

This file owns the representation module surface contract for Multimodal `representation`. The planned target `src/representation/mod.rs` appears in the [pinned master](../../MULTIMODAL-DESIGN.md) at corrected exact source line 1283.

# Does not own

This file does not own issued documents, Book roles, legal or accounting interpretation, cash movement, arbitrary provider actions or ledger posting.

# Invariants

Observed text, normalized candidate and accepted value are independent. Poor or conflicting evidence remains unresolved; never replace unknown currency/amount with zero. Expose only exact direct local interfaces: `alternatives.rs`, `attribute.rs`, `entity.rs`, `event_candidate.rs`, `evidence_reference.rs`, `measurement.rs`, `observation.rs`, `relationship.rs`, `revisions.rs`, `serialization.rs`. Separate sibling semantics contracts: `src/semantics/constraints/mod.rs`, `src/semantics/grammar/mod.rs`, `src/semantics/ontology/mod.rs`, `src/semantics/transformations/mod.rs`. Importing starts neither processing nor financial effects.

Reconciliation rule: Representation descriptors preserve their own observed identity and exact revision, while ontology, grammar, constraints and transformations belong to separately named semantics contracts. A normalized candidate never overwrites the original observation.

# Integration

```text
versioned media derivative and approved recognition outcome
   ↓
representation module surface
   ↓
human correction and structured proposal
```

Preserve original scoped source and exact evidence; captured, extracted, reviewed, transported, applied and independently posted are distinct.

# Scalability

No semantic limit is imposed on eligible representation module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `AmbiguousField`, `ConfidenceUnavailable`, `IncompleteEvidence`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `span_ref`, `observed_value`, `normalized_value`, `confidence_kind`, `extractor_revision`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): An inert receipt observation O1 and normalized candidate O2 refer to the same original source but different revisions. Preserve both and label the candidate unaccepted; no recognition, acceptance, or business effect is inferred.

Apply [M03](../../MULTIMODAL-ACCEPTANCE-173.md#m03) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
