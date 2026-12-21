<!-- Invoice Extraction Binding evidence boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns the invoice extraction binding contract for Receivables `extraction`. The pinned owner design declares `src/extraction/invoice_extraction_binding.rs` at line 2328.

# Does not own

This file does not own billing/issue authority, bank observations, provider settlement, Accounting recognition, Ledger posting, grants or external collection. It never moves money.

# Invariants

Extraction or import returns candidate data. Preserve exact source and issued original; do not infer precision, counterparty match or financial state from text. Block migration on qualified identity or lifecycle disagreement, not only totals. Carry invoice extraction binding with the exact named extraction record, original scope and owner status. Do not infer commitment, authority or verified cash from a label.

# Integration

~~~text
original source documents, historical records and mapping
   ↓
Invoice Extraction Binding evidence boundary
   ↓
reviewed intake or cutover
~~~

# Scalability

No semantic limit is imposed on eligible invoice extraction binding work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `MappingAmbiguous`, `PrecisionUnknown`, `DocumentUnreviewed`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `SourceRef`, `LegacyId`, `Scope`, `OwnerRef`, `ExactAmount`, `Currency`, `MappingEdition`, `SourceStatus`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** **NotRun.** An OCR candidate amount is uncertain, so no receivable movement is accepted. Two snapshots with same totals but swapped debtors block cutover. At the invoice extraction binding boundary, make the original observation incomplete while retaining the prior qualified record. Verify the declared invariant explicitly: Carry invoice extraction binding with the exact named extraction record, original scope and owner status. Compare the independent source result, not an inferred write.
