<!-- Document Verification Binding evidence boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns the document verification binding contract for Receivables `documents`. The pinned owner design declares `src/documents/document_verification_binding.rs` at line 2149.

# Does not own

This file does not own billing/issue authority, bank observations, provider settlement, Accounting recognition, Ledger posting, grants or external collection. It never moves money.

# Invariants

Extraction or import returns candidate data. Preserve exact source and issued original; do not infer precision, counterparty match or financial state from text. Block migration on qualified identity or lifecycle disagreement, not only totals. Document verification binding carries original owner, scoped subject and source revision; independently distinguish incomplete coverage and qualified evidence.

# Integration

~~~text
original source documents, historical records and mapping
   ↓
Document Verification Binding evidence boundary
   ↓
reviewed intake or cutover
~~~

# Scalability

No semantic limit is imposed on eligible document verification binding work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `MappingAmbiguous`, `PrecisionUnknown`, `DocumentUnreviewed`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `SourceRef`, `LegacyId`, `Scope`, `OwnerRef`, `ExactAmount`, `Currency`, `MappingEdition`, `SourceStatus`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** **NotRun.** An OCR candidate amount is uncertain, so no receivable movement is accepted. Two snapshots with same totals but swapped debtors block cutover. At the document verification binding boundary, make the original observation incomplete while retaining the prior qualified record. Verify the declared invariant explicitly: Document verification binding carries original owner, scoped subject and source revision; independently distinguish incomplete coverage and qualified evidence. Compare the independent source result, not an inferred write.
