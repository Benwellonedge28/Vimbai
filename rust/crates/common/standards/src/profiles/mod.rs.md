## As built, 2026-12-29

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

There is no Rust file for this page. Not built yet: the first user names a standard and edition on a report, and needs none of this; requirements, conformance and amendments wait for a standard whose requirements may be held, which waits on permission from its publisher.

<!-- Src Profiles module boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns composition of the named profiles module interfaces, including `baseline.rs`, `excluded_standards.rs`, `included_standards.rs`, `mandatory_requirements.rs`, `optional_requirements.rs`, `permitted_alternatives.rs`, `profile.rs`, `profile_composition.rs`, `profile_inheritance.rs`, `profile_resolution.rs`, `profile_revision.rs`, `profile_scope.rs`, `profile_validation.rs`. The pinned owner design declares `src/profiles/mod.rs` at line 599.

# Does not own

This file does not own another crate’s authority, runtime effects from module import, or implementation of its child modules.

# Invariants

Publication, adoption, precedence and applicability are separate. Pin effective and knowledge times; do not infer statutory obligation or rewrite a prior close. Expose only the applicable mapped interfaces: `baseline.rs`, `excluded_standards.rs`, `included_standards.rs`, `mandatory_requirements.rs`, `optional_requirements.rs`, `permitted_alternatives.rs`, `profile.rs`, `profile_composition.rs`, `profile_inheritance.rs`, `profile_resolution.rs`, `profile_revision.rs`, `profile_scope.rs`, `profile_validation.rs`. Importing a module does not adopt a rule or change canonical records. Expose each previously verified child interface only in its declared role: `baseline.rs`, `excluded_standards.rs`, `included_standards.rs`, `mandatory_requirements.rs`, `optional_requirements.rs`, `permitted_alternatives.rs`, `profile.rs`, `profile_composition.rs`, `profile_inheritance.rs`, `profile_resolution.rs`, `profile_revision.rs`, `profile_scope.rs`, `profile_validation.rs`. Importing the group dispatches no work.

# Integration

~~~text
approved adoption decision and source publication edition
   ↓
Src Profiles module boundary
   ↓
applicability lookup and policy review
~~~

# Scalability

No semantic limit is imposed on eligible profiles module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `ApplicabilityUnresolved`, `EditionConflict`, `AdoptionMissing`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `edition_id`, `publication_ref`, `valid_from`, `recorded_at`, `precedence_ref`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. An amendment is published in June, adopted in July and applies in August. A July historical report retains the earlier edition, and a reader cannot infer applicability before August. In a synthetic composition fixture, import each previously qualified child (`baseline.rs`, `excluded_standards.rs`, `included_standards.rs`, `mandatory_requirements.rs`, `optional_requirements.rs`, `permitted_alternatives.rs`, `profile.rs`, `profile_composition.rs`, `profile_inheritance.rs`, `profile_resolution.rs`, `profile_revision.rs`, `profile_scope.rs`, `profile_validation.rs`) from the owner module and compare its typed scope with the declared evidence. A child missing or from an incompatible scope must not silently reappear via a sibling export. Observe no service calls or owner writes when importing this module.
