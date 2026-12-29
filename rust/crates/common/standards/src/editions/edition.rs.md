## As built, 2026-12-29

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

`StandardEdition`: identity, the day it was issued when the source gives one, the first day of the periods it applies to, and its source. An edition cannot apply before it was issued.

<!-- Edition in standards; planned design only, no implementation claimed. -->

# Ownership

This file owns the edition rule and qualification boundary within editions. The pinned owner design declares `src/editions/edition.rs` at line 432.

# Does not own

This file does not own regulation, approval or verification of legal compliance, copyrighted source text, Accounting recognition or posting.

# Invariants

Publication, adoption, precedence and applicability are separate. Pin effective and knowledge times; do not infer statutory obligation or rewrite a prior close. For edition, distinguish effective dates, publication time and knowledge cutoff. Preserve old records and link successor editions; never silently recompute a historic output. A publication dated March 1 and effective June 1 retains both dates. A lookup performed April 1 must not rewrite effective date to publication date.

# Integration

~~~text
approved adoption decision and source publication edition
   ↓
Edition in standards
   ↓
applicability lookup and policy review
~~~

# Scalability

No semantic limit is imposed on eligible edition work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `ApplicabilityUnresolved`, `EditionConflict`, `AdoptionMissing`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `edition_id`, `publication_ref`, `valid_from`, `recorded_at`, `precedence_ref`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** A publication dated March 1 and effective June 1 retains both dates. A lookup performed April 1 must not rewrite effective date to publication date.
