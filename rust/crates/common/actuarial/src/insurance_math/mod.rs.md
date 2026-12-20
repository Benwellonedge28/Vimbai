<!-- Src Insurance Math interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `benefit_trigger.rs`, `coverage_reference.rs`, `expected_benefit.rs`, `insurance_exposure.rs`, `insured_event.rs`. The pinned owner design declares `src/insurance_math/mod.rs` at line 617.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Compose these declared sibling contracts without introducing operational or financial effects: `benefit_trigger`, `coverage_reference`, `expected_benefit`, `insurance_exposure`, `insured_event`. Resolve individual prerequisite evidence before qualified interpretation. Preserve pure typed aggregate inputs, scope, method and precision. Calculated results do not determine individual eligibility, make claims decisions, establish actual settlement or create financial postings. Verify the declared composition of these previously qualified child contracts: `benefit_trigger.rs`, `coverage_reference.rs`, `expected_benefit.rs`, `insurance_exposure.rs`, `insured_event.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
Qualified Insurance owner facts
   ↓
Src Insurance Math interface composition
   ↓
Pure contract-related arithmetic
~~~

# Scalability

No semantic limit is imposed on valid insurance math records. Use bounded policy-driven pages or continuation with explicit coverage; no fabricated complete result.

# Determinism

Pin method and input version, scope and temporal basis. Order by approved schedule edition, qualified payment timing and numeric component identity. Ingestion timing and consumer implementation cannot reinterpret a historical record.

# Resource safety

Use safe Rust. Use Common Money and Financial Math owners, bound eligible stream state and report incomplete coverage.

# Errors

Use typed InvalidBasis / UnitMismatch / CoverageMissing / PolicyUnsupported outcomes. Preserve original inputs and report error or qualified approximate results separately.

# Serialization

Version boundary fields `contract_ref`, `coverage_ref`, `period`, `measure`, `status`. Store exact quantities with units/currency, explicit precision and scoped IDs; missing, null, unauthorized, invalid and qualified zero are not synonyms.

# Testing

**Proposed; NotRun.** Coverage and contingent timing (NotRun). A hypothetical qualified USD100 benefit at exactly 0.20 approved aggregate probability with unit discount factor gives USD20 expected value, not a claim approval, liability or cash receipt. Separately, for a USD120 eligible loss with a USD20 deductible and USD60 post-deductible covered limit under supplied synthetic terms, eligible mathematical coverage is USD60, before any real-world qualification. Explicit zero limit is zero, never unlimited. For this module, compare closure over `benefit_trigger.rs`, `coverage_reference.rs`, `expected_benefit.rs`, `insurance_exposure.rs`, `insured_event.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.
