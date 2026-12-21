<!-- Src Claims Development interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `accident_period.rs`, `claims_inflation.rs`, `claims_triangle.rs`, `claims_validation.rs`, `cumulative_triangle.rs`, `development_factor.rs`, `development_period.rs`, `ibner.rs`, `ibnr.rs`, `incremental_triangle.rs`, `outstanding_loss.rs`, `paid_loss.rs`, `reported_loss.rs`, `reporting_period.rs`, `tail_factor.rs`, `triangle_cell.rs`, `ultimate_loss.rs`. The pinned owner design declares `src/claims_development/mod.rs` at line 749.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Compose these declared sibling contracts without introducing operational or financial effects: `accident_period`, `claims_inflation`, `claims_triangle`, `claims_validation`, `cumulative_triangle`, `development_factor`, `development_period`, `ibner`, `ibnr`, `incremental_triangle`, `outstanding_loss`, `paid_loss`, `reported_loss`, `reporting_period`, `tail_factor`, `triangle_cell`, `ultimate_loss`. Resolve individual prerequisite evidence before qualified interpretation. Preserve pure typed aggregate inputs, scope, method and precision. Calculated results do not determine individual eligibility, make claims decisions, establish actual settlement or create financial postings. Verify the declared composition of these previously qualified child contracts: `accident_period.rs`, `claims_inflation.rs`, `claims_triangle.rs`, `claims_validation.rs`, `cumulative_triangle.rs`, `development_factor.rs`, `development_period.rs`, `ibner.rs`, `ibnr.rs`, `incremental_triangle.rs`, `outstanding_loss.rs`, `paid_loss.rs`, `reported_loss.rs`, `reporting_period.rs`, `tail_factor.rs`, `triangle_cell.rs`, `ultimate_loss.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
Qualified aggregate claim histories
   ↓
Src Claims Development interface composition
   ↓
Reserving triangle arithmetic
~~~

# Scalability

No semantic limit is imposed on valid claims development records. Use bounded policy-driven pages or continuation with explicit coverage; no fabricated complete result.

# Determinism

Pin method and input version, scope and temporal basis. Order by qualified dataset, period, development stage and stable aggregate cell. Ingestion timing and consumer implementation cannot reinterpret a historical record.

# Resource safety

Use safe Rust. Protect approved aggregates and use bounded numeric resources, no independently inferred operational cause.

# Errors

Use typed MissingExposure / IncompatibleTriangle / Undefined / UnsupportedModel outcomes. Preserve original inputs and report error or qualified approximate results separately.

# Serialization

Version boundary fields `triangle_ref`, `origin`, `development`, `kind`, `amount_currency`, `coverage`. Store exact quantities with units/currency, explicit precision and scoped IDs; missing, null, unauthorized, invalid and qualified zero are not synonyms.

# Testing

**Proposed; NotRun.** Claims triangle and exact conservation (NotRun). With old cohort eligible cumulative reported values USD100 then USD125, a qualified link ratio is 1.25 for that cohort. A newer origin lacks an observed development cell; do not use zero or claim it has matured. Split a compatible synthetic USD100 modelled loss into USD30 ceded and USD70 retained under approved assumptions. This says nothing about whether USD30 was accepted or received. For this module, compare closure over `accident_period.rs`, `claims_inflation.rs`, `claims_triangle.rs`, `claims_validation.rs`, `cumulative_triangle.rs`, `development_factor.rs`, `development_period.rs`, `ibner.rs`, `ibnr.rs`, `incremental_triangle.rs`, `outstanding_loss.rs`, `paid_loss.rs`, `reported_loss.rs`, `reporting_period.rs`, `tail_factor.rs`, `triangle_cell.rs`, `ultimate_loss.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.
