<!-- Export Scope scoped contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the export scope contract for Receivables `export`. The pinned owner design declares `src/export/export_scope.rs` at line 2912.

# Does not own

This file does not own billing/issue authority, bank observations, provider settlement, Accounting recognition, Ledger posting, grants or external collection. It never moves money.

# Invariants

Extraction or import returns candidate data. Preserve exact source and issued original; do not infer precision, counterparty match or financial state from text. Block migration on qualified identity or lifecycle disagreement, not only totals. Pin export scope with exact qualified scope, timestamp basis and source edition; a fresh record is never a replacement for independently retained history.

# Integration

~~~text
original source documents, historical records and mapping
   ↓
Export Scope scoped contract
   ↓
reviewed intake or cutover
~~~

# Scalability

No semantic limit is imposed on eligible export scope work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `MappingAmbiguous`, `PrecisionUnknown`, `DocumentUnreviewed`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `SourceRef`, `LegacyId`, `Scope`, `OwnerRef`, `ExactAmount`, `Currency`, `MappingEdition`, `SourceStatus`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. An OCR candidate amount is uncertain, so no receivable movement is accepted. Two snapshots with same totals but swapped debtors block cutover. File-specific observation to verify: Pin export scope with exact qualified scope, timestamp basis and source edition; a fresh record is never a replacement for independently retained history. Watch the retained prior cut and prove no newly qualified owner outcome from missing evidence.
