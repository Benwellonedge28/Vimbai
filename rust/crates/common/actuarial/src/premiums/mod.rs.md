<!-- Src Premiums interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `contingency_loading.rs`, `expense_loading.rs`, `gross_premium.rs`, `level_premium.rs`, `net_premium.rs`, `premium_basis.rs`, `premium_equivalence.rs`, `premium_sensitivity.rs`, `premium_solver.rs`, `premium_validation.rs`, `profit_loading.rs`, `recurring_premium.rs`, `risk_premium.rs`, `single_premium.rs`. The pinned owner design declares `src/premiums/mod.rs` at line 717.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Compose these declared sibling contracts without introducing operational or financial effects: `contingency_loading`, `expense_loading`, `gross_premium`, `level_premium`, `net_premium`, `premium_basis`, `premium_equivalence`, `premium_sensitivity`, `premium_solver`, `premium_validation`, `profit_loading`, `recurring_premium`, `risk_premium`, `single_premium`. Resolve individual prerequisite evidence before qualified interpretation. Preserve pure typed aggregate inputs, scope, method and precision. Calculated results do not determine individual eligibility, make claims decisions, establish actual settlement or create financial postings. Verify the declared composition of these previously qualified child contracts: `contingency_loading.rs`, `expense_loading.rs`, `gross_premium.rs`, `level_premium.rs`, `net_premium.rs`, `premium_basis.rs`, `premium_equivalence.rs`, `premium_sensitivity.rs`, `premium_solver.rs`, `premium_validation.rs`, `profit_loading.rs`, `recurring_premium.rs`, `risk_premium.rs`, `single_premium.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
Qualified financial exposures and loading inputs
   ↓
Src Premiums interface composition
   ↓
Pure premium arithmetic
~~~

# Scalability

No semantic limit is imposed on valid premiums records. Use bounded policy-driven pages or continuation with explicit coverage; no fabricated complete result.

# Determinism

Pin method and input version, scope and temporal basis. Order by approved schedule edition, qualified payment timing and numeric component identity. Ingestion timing and consumer implementation cannot reinterpret a historical record.

# Resource safety

Use safe Rust. Use Common Money and Financial Math owners, bound eligible stream state and report incomplete coverage.

# Errors

Use typed InvalidBasis / UnitMismatch / CoverageMissing / PolicyUnsupported outcomes. Preserve original inputs and report error or qualified approximate results separately.

# Serialization

Version boundary fields `premium_ref`, `basis`, `amount_currency`, `period`, `qualification`. Store exact quantities with units/currency, explicit precision and scoped IDs; missing, null, unauthorized, invalid and qualified zero are not synonyms.

# Testing

**Proposed; NotRun.** Coverage and contingent timing (NotRun). A hypothetical qualified USD100 benefit at exactly 0.20 approved aggregate probability with unit discount factor gives USD20 expected value, not a claim approval, liability or cash receipt. Separately, for a USD120 eligible loss with a USD20 deductible and USD60 post-deductible covered limit under supplied synthetic terms, eligible mathematical coverage is USD60, before any real-world qualification. Explicit zero limit is zero, never unlimited. For this module, compare closure over `contingency_loading.rs`, `expense_loading.rs`, `gross_premium.rs`, `level_premium.rs`, `net_premium.rs`, `premium_basis.rs`, `premium_equivalence.rs`, `premium_sensitivity.rs`, `premium_solver.rs`, `premium_validation.rs`, `profit_loading.rs`, `recurring_premium.rs`, `risk_premium.rs`, `single_premium.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.
