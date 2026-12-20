<!-- Src Asset Liability Math interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `asset_cash_flow_reference.rs`, `cash_flow_matching.rs`, `duration_gap_reference.rs`, `funding_gap_projection.rs`, `liability_cash_flow.rs`, `liquidity_projection.rs`. The pinned owner design declares `src/asset_liability_math/mod.rs` at line 1014.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Compose these declared sibling contracts without introducing operational or financial effects: `asset_cash_flow_reference`, `cash_flow_matching`, `duration_gap_reference`, `funding_gap_projection`, `liability_cash_flow`, `liquidity_projection`, `mismatch_sensitivity`. Resolve individual prerequisite evidence before qualified interpretation. Preserve pure typed aggregate inputs, scope, method and precision. Calculated results do not determine individual eligibility, make claims decisions, establish actual settlement or create financial postings. Verify the declared composition of these previously qualified child contracts: `asset_cash_flow_reference.rs`, `cash_flow_matching.rs`, `duration_gap_reference.rs`, `funding_gap_projection.rs`, `liability_cash_flow.rs`, `liquidity_projection.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
Qualified asset and liability numerical inputs
   ↓
Src Asset Liability Math interface composition
   ↓
Funding and liquidity projections
~~~

# Scalability

No semantic limit is imposed on valid asset liability math records. Use bounded policy-driven pages or continuation with explicit coverage; no fabricated complete result.

# Determinism

Pin method and input version, scope and temporal basis. Order by approved schedule edition, qualified payment timing and numeric component identity. Ingestion timing and consumer implementation cannot reinterpret a historical record.

# Resource safety

Use safe Rust. Use Common Money and Financial Math owners, bound eligible stream state and report incomplete coverage.

# Errors

Use typed InvalidBasis / UnitMismatch / CoverageMissing / PolicyUnsupported outcomes. Preserve original inputs and report error or qualified approximate results separately.

# Serialization

Version boundary fields `scenario_ref`, `asset_ref`, `liability_ref`, `period`, `currency`. Store exact quantities with units/currency, explicit precision and scoped IDs; missing, null, unauthorized, invalid and qualified zero are not synonyms.

# Testing

**Proposed; NotRun.** Coverage and contingent timing (NotRun). A hypothetical qualified USD100 benefit at exactly 0.20 approved aggregate probability with unit discount factor gives USD20 expected value, not a claim approval, liability or cash receipt. Separately, for a USD120 eligible loss with a USD20 deductible and USD60 post-deductible covered limit under supplied synthetic terms, eligible mathematical coverage is USD60, before any real-world qualification. Explicit zero limit is zero, never unlimited. For this module, compare closure over `asset_cash_flow_reference.rs`, `cash_flow_matching.rs`, `duration_gap_reference.rs`, `funding_gap_projection.rs`, `liability_cash_flow.rs`, `liquidity_projection.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.
