## As built, 2026-12-29

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

There is no Rust file for this page. Not built as files: an edition's issue and first day are on `StandardEdition`; drafts, withdrawals and reaffirmations wait for a first user.

<!-- Src Lifecycle interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `approval.rs`, `consultation.rs`, `deprecation.rs`, `draft.rs`, `early_adoption.rs`, `effective_date.rs`, `lifecycle_history.rs`, `proposal.rs`, `publication.rs`, `reaffirmation.rs`, `replacement.rs`, `transition.rs`, `withdrawal.rs`. The pinned owner design declares `src/lifecycle/mod.rs` at line 547.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Publication, adoption, precedence and applicability are separate. Pin effective and knowledge times; do not infer statutory obligation or rewrite a prior close. Expose only the applicable mapped interfaces: `amendment.rs`, `approval.rs`, `consultation.rs`, `deprecation.rs`, `draft.rs`, `early_adoption.rs`, `effective_date.rs`, `lifecycle_history.rs`, `proposal.rs`, `publication.rs`, `reaffirmation.rs`, `replacement.rs`, `transition.rs`, `withdrawal.rs`. Importing a module does not adopt a rule or change canonical records. Verify the declared composition of these previously qualified child contracts: `approval.rs`, `consultation.rs`, `deprecation.rs`, `draft.rs`, `early_adoption.rs`, `effective_date.rs`, `lifecycle_history.rs`, `proposal.rs`, `publication.rs`, `reaffirmation.rs`, `replacement.rs`, `transition.rs`, `withdrawal.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
approved adoption decision and source publication edition
   ↓
Src Lifecycle interface composition
   ↓
applicability lookup and policy review
~~~

# Scalability

No semantic limit is imposed on eligible lifecycle module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `ApplicabilityUnresolved`, `EditionConflict`, `AdoptionMissing`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `edition_id`, `publication_ref`, `valid_from`, `recorded_at`, `precedence_ref`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. An amendment is published in June, adopted in July and applies in August. A July historical report retains the earlier edition, and a reader cannot infer applicability before August. For this module, compare closure over `approval.rs`, `consultation.rs`, `deprecation.rs`, `draft.rs`, `early_adoption.rs`, `effective_date.rs`, `lifecycle_history.rs`, `proposal.rs`, `publication.rs`, `reaffirmation.rs`, `replacement.rs`, `transition.rs`, `withdrawal.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.
