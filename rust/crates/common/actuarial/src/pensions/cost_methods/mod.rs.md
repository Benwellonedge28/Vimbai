<!-- Src Pensions Cost Methods interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `aggregate_cost.rs`, `attained_age_normal.rs`, `entry_age_normal.rs`, `individual_level_premium.rs`, `projected_unit_credit.rs`, `traditional_unit_credit.rs`. The pinned owner design declares `src/pensions/cost_methods/mod.rs` at line 840.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Compose these declared sibling contracts without introducing operational or financial effects: `aggregate_cost`, `attained_age_normal`, `entry_age_normal`, `individual_level_premium`, `projected_unit_credit`, `traditional_unit_credit`. Resolve individual prerequisite evidence before qualified interpretation. Preserve pure typed aggregate inputs, scope, method and precision. Calculated results do not determine individual eligibility, make claims decisions, establish actual settlement or create financial postings. Verify the declared composition of these previously qualified child contracts: `aggregate_cost.rs`, `attained_age_normal.rs`, `entry_age_normal.rs`, `individual_level_premium.rs`, `projected_unit_credit.rs`, `traditional_unit_credit.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
Approved method rules and aggregate inputs
   ↓
Src Pensions Cost Methods interface composition
   ↓
Pension allocation mathematics
~~~

# Scalability

No semantic limit is imposed on valid pensions/cost methods records. Use bounded policy-driven pages or continuation with explicit coverage; no fabricated complete result.

# Determinism

Pin method and input version, scope and temporal basis. Order by plan edition, actuarial valuation date and stable contribution or benefit basis. Ingestion timing and consumer implementation cannot reinterpret a historical record.

# Resource safety

Use safe Rust. Use versioned approved aggregate plans and no custody, HR or recognition effects.

# Errors

Use typed BasisMismatch / MissingActual / UnsupportedMethod / CoverageIncomplete outcomes. Preserve original inputs and report error or qualified approximate results separately.

# Serialization

Version boundary fields `method_ref`, `basis`, `period`, `cohort_ref`, `amount_currency`. Store exact quantities with units/currency, explicit precision and scoped IDs; missing, null, unauthorized, invalid and qualified zero are not synonyms.

# Testing

**Proposed; NotRun.** Pension legacy and projection (NotRun). Preserve the existing Group Accounting calculator's legacy interpretation of reported zero actual return by substituting expected return at that boundary only. In the new qualified input, actual USD0 remains observed zero, with missing separately unqualified. A synthetic projected plan asset USD80 and obligation USD100 may give funding ratio 0.8 only when basis and date agree; ratio is not a compliance finding or posted deficit. For this module, compare closure over `aggregate_cost.rs`, `attained_age_normal.rs`, `entry_age_normal.rs`, `individual_level_premium.rs`, `projected_unit_credit.rs`, `traditional_unit_credit.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.
