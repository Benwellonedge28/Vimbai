# Ownership

This file owns the semantics / ontology module surface contract for Multimodal `semantics/ontology`. The planned target `src/semantics/ontology/mod.rs` appears in the [pinned master](../../../MULTIMODAL-DESIGN.md) at source line 1298.

# Does not own

This file does not own issued documents, Book roles, legal or accounting interpretation, cash movement, arbitrary provider actions or ledger posting.

# Invariants

Observed text, normalized candidate and accepted value are independent. Poor or conflicting evidence remains unresolved; never replace unknown currency/amount with zero. Expose only the mapped local interfaces: `concepts.rs`, `relationships.rs`, `vocabulary.rs`. Importing starts neither processing nor financial effects.

Reconciliation rule: A candidate normalized record references vocabulary edition V2; V1 concept and relationship descriptors remain labeled V1 and cannot be silently interpreted as V2. This facade composes only the local concept, relationship and vocabulary descriptors. Direct local design contracts: `concepts.rs`, `relationships.rs`, `vocabulary.rs`.

# Integration

```text
versioned media derivative and approved recognition outcome
   ↓
semantics / ontology module surface
   ↓
human correction and structured proposal
```

Preserve original scoped source and exact evidence; captured, extracted, reviewed, transported, applied and independently posted are distinct.

# Scalability

No semantic limit is imposed on eligible semantics / ontology module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `AmbiguousField`, `ConfidenceUnavailable`, `IncompleteEvidence`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `span_ref`, `observed_value`, `normalized_value`, `confidence_kind`, `extractor_revision`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Fixture: present invoice vocabulary V1 and V2 with same display label and distinct IDs. Assert exact three child design dependencies, source and normalized IDs retain their editions, and no recognition, owner mutation or posting is started.

Apply [M03](../../../MULTIMODAL-ACCEPTANCE-173.md#m03) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
