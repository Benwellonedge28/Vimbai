## As built, 2026-12-29

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

There is no Rust file for this page. Not built as files: an edition's issue and first day are on `StandardEdition`; drafts, withdrawals and reaffirmations wait for a first user.

<!-- Standards early adoption contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the early adoption contract for Standards `lifecycle`. The planned target `src/lifecycle/early_adoption.rs` appears in the pinned master at source line 554.

# Does not own

This file does not own regulation, approval or verification of legal compliance, copyrighted source text, Accounting recognition or posting; no policy approval, external dispatch, physical control, or financial effect.

# Invariants

Publication, adoption, precedence and applicability are separate. Pin effective and knowledge times; do not infer statutory obligation or rewrite a prior close. For early adoption, bind approved publisher or competent owner, scope, effective interval and evidence. Publication alone creates no legal, commercial or reporting permission.

# Integration

~~~text
approved adoption decision and source publication edition
   ↓
Standards early adoption contract
   ↓
applicability lookup and policy review
~~~

# Scalability

No semantic limit is imposed on eligible early adoption work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `ApplicabilityUnresolved`, `EditionConflict`, `AdoptionMissing`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `edition_id`, `publication_ref`, `valid_from`, `recorded_at`, `precedence_ref`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** An amendment is published in June, adopted in July and applies in August. A July historical report retains the earlier edition, and a reader cannot infer applicability before August. Verify the early adoption result tracks its own scoped evidence; an unavailable owner result stays unresolved.
