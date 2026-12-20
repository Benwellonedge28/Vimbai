<!-- Src Annuities interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `annuity_factor.rs`, `annuity_validation.rs`, `contingent_annuity_due.rs`, `contingent_annuity_immediate.rs`, `deferred_life_annuity.rs`, `disability_annuity.rs`, `guaranteed_period_annuity.rs`, `increasing_annuity.rs`, `indexed_annuity.rs`, `joint_life_annuity.rs`, `life_annuity.rs`, `survivor_annuity.rs`, `temporary_life_annuity.rs`, `whole_life_annuity.rs`. The pinned owner design declares `src/annuities/mod.rs` at line 600.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Compose these declared sibling contracts without introducing operational or financial effects: `annuity_factor`, `annuity_validation`, `contingent_annuity_due`, `contingent_annuity_immediate`, `deferred_life_annuity`, `disability_annuity`, `guaranteed_period_annuity`, `increasing_annuity`, `indexed_annuity`, `joint_life_annuity`, `life_annuity`, `survivor_annuity`, `temporary_life_annuity`, `whole_life_annuity`. Resolve individual prerequisite evidence before qualified interpretation. Preserve pure typed aggregate inputs, scope, method and precision. Calculated results do not determine individual eligibility, make claims decisions, establish actual settlement or create financial postings. Verify the declared composition of these previously qualified child contracts: `annuity_factor.rs`, `annuity_validation.rs`, `contingent_annuity_due.rs`, `contingent_annuity_immediate.rs`, `deferred_life_annuity.rs`, `disability_annuity.rs`, `guaranteed_period_annuity.rs`, `increasing_annuity.rs`, `indexed_annuity.rs`, `joint_life_annuity.rs`, `life_annuity.rs`, `survivor_annuity.rs`, `temporary_life_annuity.rs`, `whole_life_annuity.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
Approved benefit cashflows and contingency inputs
   ↓
Src Annuities interface composition
   ↓
Actuarial annuity mathematics
~~~

# Scalability

No semantic limit is imposed on valid annuities records. Use bounded policy-driven pages or continuation with explicit coverage; no fabricated complete result.

# Determinism

Pin method and input version, scope and temporal basis. Order by approved schedule edition, qualified payment timing and numeric component identity. Ingestion timing and consumer implementation cannot reinterpret a historical record.

# Resource safety

Use safe Rust. Use Common Money and Financial Math owners, bound eligible stream state and report incomplete coverage.

# Errors

Use typed InvalidBasis / UnitMismatch / CoverageMissing / PolicyUnsupported outcomes. Preserve original inputs and report error or qualified approximate results separately.

# Serialization

Version boundary fields `cashflow_ref`, `period`, `timing`, `factor`, `basis`. Store exact quantities with units/currency, explicit precision and scoped IDs; missing, null, unauthorized, invalid and qualified zero are not synonyms.

# Testing

**Proposed; NotRun.** Coverage and contingent timing (NotRun). A hypothetical qualified USD100 benefit at exactly 0.20 approved aggregate probability with unit discount factor gives USD20 expected value, not a claim approval, liability or cash receipt. Separately, for a USD120 eligible loss with a USD20 deductible and USD60 post-deductible covered limit under supplied synthetic terms, eligible mathematical coverage is USD60, before any real-world qualification. Explicit zero limit is zero, never unlimited. For this module, compare closure over `annuity_factor.rs`, `annuity_validation.rs`, `contingent_annuity_due.rs`, `contingent_annuity_immediate.rs`, `deferred_life_annuity.rs`, `disability_annuity.rs`, `guaranteed_period_annuity.rs`, `increasing_annuity.rs`, `indexed_annuity.rs`, `joint_life_annuity.rs`, `life_annuity.rs`, `survivor_annuity.rs`, `temporary_life_annuity.rs`, `whole_life_annuity.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.
