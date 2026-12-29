## As built, 2026-12-29

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

There is no Rust file for this page. Not built as files: editions carry their days, and `edition_for` reads them for a past day.

<!-- Standards historical requirement contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the historical requirement contract for Standards `historical`. The planned target `src/historical/historical_requirement.rs` appears in the pinned master at source line 786.

# Does not own

This file does not own regulation, approval or verification of legal compliance, copyrighted source text, Accounting recognition or posting; no policy approval, external dispatch, physical control, or financial effect.

# Invariants

Publication, adoption, precedence and applicability are separate. Pin effective and knowledge times; do not infer statutory obligation or rewrite a prior close. For historical requirement, distinguish effective dates, publication time and knowledge cutoff. Preserve old records and link successor editions; never silently recompute a historic output.

# Integration

~~~text
approved adoption decision and source publication edition
   ↓
Standards historical requirement contract
   ↓
applicability lookup and policy review
~~~

# Scalability

No semantic limit is imposed on eligible historical requirement work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `ApplicabilityUnresolved`, `EditionConflict`, `AdoptionMissing`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `edition_id`, `publication_ref`, `valid_from`, `recorded_at`, `precedence_ref`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** An amendment is published in June, adopted in July and applies in August. A July historical report retains the earlier edition, and a reader cannot infer applicability before August. Verify the historical requirement result tracks its own scoped evidence; an unavailable owner result stays unresolved.
