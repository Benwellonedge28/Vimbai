## As built, 2026-12-29

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

Adoptions of an edition for a place.

<!-- Src Adoption interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `adoption_authority.rs`, `adoption_exception.rs`, `adoption_history.rs`, `adoption_method.rs`, `adoption_record.rs`, `adoption_scope.rs`, `adoption_status.rs`, `adoption_transition.rs`, `endorsement.rs`, `incorporation_reference.rs`, `modified_adoption.rs`, `national_adaptation.rs`, `partial_adoption.rs`, `regional_adaptation.rs`. The pinned owner design declares `src/adoption/mod.rs` at line 582.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Publication, adoption, precedence and applicability are separate. Pin effective and knowledge times; do not infer statutory obligation or rewrite a prior close. Expose only the applicable mapped interfaces: `adoption_authority.rs`, `adoption_exception.rs`, `adoption_history.rs`, `adoption_method.rs`, `adoption_record.rs`, `adoption_scope.rs`, `adoption_status.rs`, `adoption_transition.rs`, `endorsement.rs`, `incorporation_reference.rs`, `modified_adoption.rs`, `national_adaptation.rs`, `partial_adoption.rs`, `regional_adaptation.rs`. Importing a module does not adopt a rule or change canonical records. Verify the declared composition of these previously qualified child contracts: `adoption_authority.rs`, `adoption_exception.rs`, `adoption_history.rs`, `adoption_method.rs`, `adoption_record.rs`, `adoption_scope.rs`, `adoption_status.rs`, `adoption_transition.rs`, `endorsement.rs`, `incorporation_reference.rs`, `modified_adoption.rs`, `national_adaptation.rs`, `partial_adoption.rs`, `regional_adaptation.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
approved adoption decision and source publication edition
   ↓
Src Adoption interface composition
   ↓
applicability lookup and policy review
~~~

# Scalability

No semantic limit is imposed on eligible adoption module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `ApplicabilityUnresolved`, `EditionConflict`, `AdoptionMissing`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `edition_id`, `publication_ref`, `valid_from`, `recorded_at`, `precedence_ref`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. An amendment is published in June, adopted in July and applies in August. A July historical report retains the earlier edition, and a reader cannot infer applicability before August. For this module, compare closure over `adoption_authority.rs`, `adoption_exception.rs`, `adoption_history.rs`, `adoption_method.rs`, `adoption_record.rs`, `adoption_scope.rs`, `adoption_status.rs`, `adoption_transition.rs`, `endorsement.rs`, `incorporation_reference.rs`, `modified_adoption.rs`, `national_adaptation.rs`, `partial_adoption.rs`, `regional_adaptation.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.
