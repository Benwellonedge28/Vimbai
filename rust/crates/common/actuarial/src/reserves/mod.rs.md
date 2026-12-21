<!-- Src Reserves interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `best_estimate_cash_flows.rs`, `gross_premium_reserve.rs`, `net_premium_reserve.rs`, `prospective_reserve.rs`, `reserve_basis.rs`, `reserve_context.rs`, `reserve_estimate.rs`, `reserve_reconciliation.rs`, `reserve_sensitivity.rs`, `reserve_uncertainty.rs`, `reserve_validation.rs`, `retrospective_reserve.rs`. The pinned owner design declares `src/reserves/mod.rs` at line 734.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Compose these declared sibling contracts without introducing operational or financial effects: `best_estimate_cash_flows`, `gross_premium_reserve`, `net_premium_reserve`, `prospective_reserve`, `reserve_basis`, `reserve_context`, `reserve_estimate`, `reserve_reconciliation`, `reserve_sensitivity`, `reserve_uncertainty`, `reserve_validation`, `retrospective_reserve`. Resolve individual prerequisite evidence before qualified interpretation. Preserve pure typed aggregate inputs, scope, method and precision. Calculated results do not determine individual eligibility, make claims decisions, establish actual settlement or create financial postings. Verify the declared composition of these previously qualified child contracts: `best_estimate_cash_flows.rs`, `gross_premium_reserve.rs`, `net_premium_reserve.rs`, `prospective_reserve.rs`, `reserve_basis.rs`, `reserve_context.rs`, `reserve_estimate.rs`, `reserve_reconciliation.rs`, `reserve_sensitivity.rs`, `reserve_uncertainty.rs`, `reserve_validation.rs`, `retrospective_reserve.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
Approved cashflow and claim scenarios
   ↓
Src Reserves interface composition
   ↓
Reserve estimate arithmetic
~~~

# Scalability

No semantic limit is imposed on valid reserves records. Use bounded policy-driven pages or continuation with explicit coverage; no fabricated complete result.

# Determinism

Pin method and input version, scope and temporal basis. Order by qualified dataset, period, development stage and stable aggregate cell. Ingestion timing and consumer implementation cannot reinterpret a historical record.

# Resource safety

Use safe Rust. Protect approved aggregates and use bounded numeric resources, no independently inferred operational cause.

# Errors

Use typed MissingExposure / IncompatibleTriangle / Undefined / UnsupportedModel outcomes. Preserve original inputs and report error or qualified approximate results separately.

# Serialization

Version boundary fields `reserve_ref`, `basis`, `as_of`, `amount_currency`, `confidence`. Store exact quantities with units/currency, explicit precision and scoped IDs; missing, null, unauthorized, invalid and qualified zero are not synonyms.

# Testing

**Proposed; NotRun.** Claims triangle and exact conservation (NotRun). With old cohort eligible cumulative reported values USD100 then USD125, a qualified link ratio is 1.25 for that cohort. A newer origin lacks an observed development cell; do not use zero or claim it has matured. Split a compatible synthetic USD100 modelled loss into USD30 ceded and USD70 retained under approved assumptions. This says nothing about whether USD30 was accepted or received. For this module, compare closure over `best_estimate_cash_flows.rs`, `gross_premium_reserve.rs`, `net_premium_reserve.rs`, `prospective_reserve.rs`, `reserve_basis.rs`, `reserve_context.rs`, `reserve_estimate.rs`, `reserve_reconciliation.rs`, `reserve_sensitivity.rs`, `reserve_uncertainty.rs`, `reserve_validation.rs`, `retrospective_reserve.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.
