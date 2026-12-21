# Ownership

This file owns the recognition / ocr / tables module surface contract for Multimodal `recognition/ocr/tables`. The planned target `src/recognition/ocr/tables/mod.rs` appears in the [pinned master](../../../../MULTIMODAL-DESIGN.md) at source line 920.

Exact repository placement verified against pinned master line 920; planned design only, not implementation evidence.

# Does not own

This file does not own issued documents, Book roles, legal or accounting interpretation, cash movement, arbitrary provider actions or ledger posting.

# Invariants

Observed text, normalized candidate and accepted value are independent. Poor or conflicting evidence remains unresolved; never replace unknown currency/amount with zero. Expose only the mapped local interfaces: `alignment.rs`, `borders.rs`, `cells.rs`, `columns.rs`, `detection.rs`, `merged_cells.rs`, `reconstruction.rs`, `rows.rs`. Importing starts neither processing nor financial effects.

Reconciliation rule: Expose the eight documented table layout descriptor families without interpreting cell content or promoting partial layout evidence as complete.

# Integration

```text
versioned media derivative and approved recognition outcome
   ↓
recognition / ocr / tables module surface
   ↓
human correction and structured proposal
```

Preserve original scoped source and exact evidence; captured, extracted, reviewed, transported, applied and independently posted are distinct.

# Scalability

No semantic limit is imposed on eligible recognition / ocr / tables module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `AmbiguousField`, `ConfidenceUnavailable`, `IncompleteEvidence`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `span_ref`, `observed_value`, `normalized_value`, `confidence_kind`, `extractor_revision`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): A sample table descriptor has row and cell references but missing column evidence; return incomplete layout coverage without deriving any totals.

Apply [M03](../../../../MULTIMODAL-ACCEPTANCE-173.md#m03) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
