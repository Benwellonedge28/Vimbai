<!-- Src Insurance Math Life interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `decreasing_assurance.rs`, `deferred_assurance.rs`, `endowment_assurance.rs`, `increasing_assurance.rs`, `joint_life_assurance.rs`, `life_benefit_projection.rs`, `pure_endowment.rs`, `term_assurance.rs`, `whole_life_assurance.rs`. The pinned owner design declares `src/insurance_math/life/mod.rs` at line 625.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Compose these declared sibling contracts without introducing operational or financial effects: `decreasing_assurance`, `deferred_assurance`, `endowment_assurance`, `increasing_assurance`, `joint_life_assurance`, `life_benefit_projection`, `pure_endowment`, `term_assurance`, `whole_life_assurance`. Resolve individual prerequisite evidence before qualified interpretation. Preserve pure typed aggregate inputs, scope, method and precision. Calculated results do not determine individual eligibility, make claims decisions, establish actual settlement or create financial postings. Verify the declared composition of these previously qualified child contracts: `decreasing_assurance.rs`, `deferred_assurance.rs`, `endowment_assurance.rs`, `increasing_assurance.rs`, `joint_life_assurance.rs`, `life_benefit_projection.rs`, `pure_endowment.rs`, `term_assurance.rs`, `whole_life_assurance.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
Approved aggregate probability and benefit inputs
   ↓
Src Insurance Math Life interface composition
   ↓
Life benefit arithmetic
~~~

# Scalability

No semantic limit is imposed on valid insurance math/life records. Use bounded policy-driven pages or continuation with explicit coverage; no fabricated complete result.

# Determinism

Pin method and input version, scope and temporal basis. Order by approved schedule edition, qualified payment timing and numeric component identity. Ingestion timing and consumer implementation cannot reinterpret a historical record.

# Resource safety

Use safe Rust. Use Common Money and Financial Math owners, bound eligible stream state and report incomplete coverage.

# Errors

Use typed InvalidBasis / UnitMismatch / CoverageMissing / PolicyUnsupported outcomes. Preserve original inputs and report error or qualified approximate results separately.

# Serialization

Version boundary fields `benefit_ref`, `amount_schedule`, `cohort_ref`, `timing`, `coverage`. Store exact quantities with units/currency, explicit precision and scoped IDs; missing, null, unauthorized, invalid and qualified zero are not synonyms.

# Testing

**Proposed; NotRun.** Coverage and contingent timing (NotRun). A hypothetical qualified USD100 benefit at exactly 0.20 approved aggregate probability with unit discount factor gives USD20 expected value, not a claim approval, liability or cash receipt. Separately, for a USD120 eligible loss with a USD20 deductible and USD60 post-deductible covered limit under supplied synthetic terms, eligible mathematical coverage is USD60, before any real-world qualification. Explicit zero limit is zero, never unlimited. For this module, compare closure over `decreasing_assurance.rs`, `deferred_assurance.rs`, `endowment_assurance.rs`, `increasing_assurance.rs`, `joint_life_assurance.rs`, `life_benefit_projection.rs`, `pure_endowment.rs`, `term_assurance.rs`, `whole_life_assurance.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.
