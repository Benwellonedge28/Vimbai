# Ownership

This file owns the recognition / ocr / providers module surface contract for Multimodal `recognition/ocr/providers`. The planned target `src/recognition/ocr/providers/mod.rs` appears in the [pinned master](../../../../MULTIMODAL-DESIGN.md) at source line 950.

Exact repository placement verified against [pinned master](../../../../MULTIMODAL-DESIGN.md) line 950 for `rust/crates/domains/multimodal/src/recognition/ocr/providers/mod.rs`. Planned design only, not implementation evidence.

# Does not own

This file does not own issued documents, Book roles, legal or accounting interpretation, cash movement, arbitrary provider actions or ledger posting.

# Invariants

Observed text, normalized candidate and accepted value are independent. Poor or conflicting evidence remains unresolved; never replace unknown currency/amount with zero. Expose only the mapped local interfaces: `classical.rs`, `external_adapter.rs`, `local_model.rs`, `native.rs`, `template.rs`. Importing starts neither processing nor financial effects.

Reconciliation rule: Expose exactly the direct owner interfaces native.rs, classical.rs, template.rs, local_model.rs, external_adapter.rs; catalogue closure neither grants access nor proves runtime qualification, completion or execution.

Exact direct planned child contracts: `classical.rs.md`, `external_adapter.rs.md`, `local_model.rs.md`, `native.rs.md`, `template.rs.md`.

# Integration

```text
versioned media derivative and approved recognition outcome
   ↓
recognition / ocr / providers module surface
   ↓
human correction and structured proposal
```

Preserve original scoped source and exact evidence; captured, extracted, reviewed, transported, applied and independently posted are distinct.

# Scalability

No semantic limit is imposed on eligible recognition / ocr / providers module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `AmbiguousField`, `ConfidenceUnavailable`, `IncompleteEvidence`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `span_ref`, `observed_value`, `normalized_value`, `confidence_kind`, `extractor_revision`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Compare an inert interface manifest for src/recognition/ocr/providers against its 5 declared direct children; omitting external_adapter.rs leaves interface closure incomplete. Restoring that descriptor establishes metadata closure only, no actual operation.

Case trace: [m03](../../../../MULTIMODAL-ACCEPTANCE-173.md#m03).

Apply [M03](../../../../MULTIMODAL-ACCEPTANCE-173.md#m03) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
