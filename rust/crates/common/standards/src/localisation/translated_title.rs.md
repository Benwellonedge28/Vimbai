## As built, 2026-12-29

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

There is no Rust file for this page. Not built yet: the first user names a standard and edition on a report, and needs none of this; requirements, conformance and amendments wait for a standard whose requirements may be held, which waits on permission from its publisher.

<!-- Translated title in standards; planned design only, no implementation claimed. -->

# Ownership

This file owns the translated title rule and qualification boundary within localisation. The pinned owner design declares `src/localisation/translated_title.rs` at line 797.

# Does not own

This file does not own regulation, approval or verification of legal compliance, copyrighted source text, Accounting recognition or posting.

# Invariants

Publication, adoption, precedence and applicability are separate. Pin effective and knowledge times; do not infer statutory obligation or rewrite a prior close. For translated title, bound the localisation record to its stable identifier, edition and explicit scope. Unknown and missing source data cannot become authoritative defaults. Display a translated title with source edition and language while keeping canonical standard ID unchanged; missing translated title cannot change identity.

# Integration

~~~text
approved adoption decision and source publication edition
   ↓
Translated title in standards
   ↓
applicability lookup and policy review
~~~

# Scalability

No semantic limit is imposed on eligible translated title work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `ApplicabilityUnresolved`, `EditionConflict`, `AdoptionMissing`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `edition_id`, `publication_ref`, `valid_from`, `recorded_at`, `precedence_ref`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** Display a translated title with source edition and language while keeping canonical standard ID unchanged; missing translated title cannot change identity.
