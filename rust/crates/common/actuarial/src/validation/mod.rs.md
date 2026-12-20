<!-- Src Validation interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `age.rs`, `assumption_set.rs`, `cash_flow.rs`, `exposure.rs`, `life_table.rs`, `model_domain.rs`, `population.rs`, `precision.rs`, `probability.rs`, `projection.rs`, `resource_budget.rs`, `transition_matrix.rs`, `validation_report.rs`. The pinned owner design declares `src/validation/mod.rs` at line 1144.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Compose these declared sibling contracts without introducing operational or financial effects: `age`, `assumption_set`, `cash_flow`, `exposure`, `life_table`, `model_domain`, `population`, `precision`, `probability`, `projection`, `resource_budget`, `transition_matrix`, `validation_report`. Resolve individual prerequisite evidence before qualified interpretation. Preserve pure typed aggregate inputs, scope, method and precision. Calculated results do not determine individual eligibility, make claims decisions, establish actual settlement or create financial postings. Verify the declared composition of these previously qualified child contracts: `age.rs`, `assumption_set.rs`, `cash_flow.rs`, `exposure.rs`, `life_table.rs`, `model_domain.rs`, `population.rs`, `precision.rs`, `probability.rs`, `projection.rs`, `resource_budget.rs`, `transition_matrix.rs`, `validation_report.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
Approved fixture and independent numeric evidence
   ↓
Src Validation interface composition
   ↓
Actuarial readiness validation
~~~

# Scalability

No semantic limit is imposed on valid validation records. Use bounded policy-driven pages or continuation with explicit coverage; no fabricated complete result.

# Determinism

Pin method and input version, scope and temporal basis. Order by authorized snapshot edition, stable scope and recorded version. Ingestion timing and consumer implementation cannot reinterpret a historical record.

# Resource safety

Use safe Rust. Stage compatibility and data updates apart from live snapshots and minimize private metadata.

# Errors

Use typed MappingMismatch / PrivacyDenied / ActivationBlocked / NotRun outcomes. Preserve original inputs and report error or qualified approximate results separately.

# Serialization

Version boundary fields `fixture_ref`, `table_ref`, `expected`, `observed`, `disposition`. Store exact quantities with units/currency, explicit precision and scoped IDs; missing, null, unauthorized, invalid and qualified zero are not synonyms.

# Testing

**Proposed; NotRun.** Historical registry and compatibility (NotRun). Stage a table with equal row counts and sums but one mismatched age band/exposure basis; fail semantic activation. Preserve original applicable dataset, assumptions and version for historic runs even after an approved revision. Suppress unauthorized fields on export; results remain qualified only for explicit allowed aggregate use. Baseline application tests are not certification of Actuarial runtime. For this module, compare closure over `age.rs`, `assumption_set.rs`, `cash_flow.rs`, `exposure.rs`, `life_table.rs`, `model_domain.rs`, `population.rs`, `precision.rs`, `probability.rs`, `projection.rs`, `resource_budget.rs`, `transition_matrix.rs`, `validation_report.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.
