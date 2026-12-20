<!-- Src Cash Flows interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `actuarial_cash_flow.rs`, `benefit_cash_flow.rs`, `cash_flow_projection.rs`, `cash_flow_reconciliation.rs`, `claim_cash_flow.rs`, `contingent_cash_flow_series.rs`, `contribution_cash_flow.rs`, `expected_cash_flow.rs`, `expense_cash_flow.rs`, `premium_cash_flow.rs`, `recovery_cash_flow.rs`. The pinned owner design declares `src/cash_flows/mod.rs` at line 905.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Compose these declared sibling contracts without introducing operational or financial effects: `actuarial_cash_flow`, `benefit_cash_flow`, `cash_flow_projection`, `cash_flow_reconciliation`, `claim_cash_flow`, `contingent_cash_flow_series`, `contribution_cash_flow`, `expected_cash_flow`, `expense_cash_flow`, `premium_cash_flow`, `recovery_cash_flow`. Resolve individual prerequisite evidence before qualified interpretation. Preserve pure typed aggregate inputs, scope, method and precision. Calculated results do not determine individual eligibility, make claims decisions, establish actual settlement or create financial postings. Verify the declared composition of these previously qualified child contracts: `actuarial_cash_flow.rs`, `benefit_cash_flow.rs`, `cash_flow_projection.rs`, `cash_flow_reconciliation.rs`, `claim_cash_flow.rs`, `contingent_cash_flow_series.rs`, `contribution_cash_flow.rs`, `expected_cash_flow.rs`, `expense_cash_flow.rs`, `premium_cash_flow.rs`, `recovery_cash_flow.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
Approved aggregate schedules, rates and assumptions
   ↓
Src Cash Flows interface composition
   ↓
Pure actuarial cashflow values
~~~

# Scalability

No semantic limit is imposed on valid cash flows records. Use bounded policy-driven pages or continuation with explicit coverage; no fabricated complete result.

# Determinism

Pin method and input version, scope and temporal basis. Order by approved schedule edition, qualified payment timing and numeric component identity. Ingestion timing and consumer implementation cannot reinterpret a historical record.

# Resource safety

Use safe Rust. Use Common Money and Financial Math owners, bound eligible stream state and report incomplete coverage.

# Errors

Use typed InvalidBasis / UnitMismatch / CoverageMissing / PolicyUnsupported outcomes. Preserve original inputs and report error or qualified approximate results separately.

# Serialization

Version boundary fields `leg_ref`, `period`, `kind`, `amount_currency`, `coverage`. Store exact quantities with units/currency, explicit precision and scoped IDs; missing, null, unauthorized, invalid and qualified zero are not synonyms.

# Testing

**Proposed; NotRun.** Coverage and contingent timing (NotRun). A hypothetical qualified USD100 benefit at exactly 0.20 approved aggregate probability with unit discount factor gives USD20 expected value, not a claim approval, liability or cash receipt. Separately, for a USD120 eligible loss with a USD20 deductible and USD60 post-deductible covered limit under supplied synthetic terms, eligible mathematical coverage is USD60, before any real-world qualification. Explicit zero limit is zero, never unlimited. For this module, compare closure over `actuarial_cash_flow.rs`, `benefit_cash_flow.rs`, `cash_flow_projection.rs`, `cash_flow_reconciliation.rs`, `claim_cash_flow.rs`, `contingent_cash_flow_series.rs`, `contribution_cash_flow.rs`, `expected_cash_flow.rs`, `expense_cash_flow.rs`, `premium_cash_flow.rs`, `recovery_cash_flow.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.
