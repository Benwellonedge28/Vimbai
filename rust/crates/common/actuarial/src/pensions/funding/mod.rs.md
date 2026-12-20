<!-- Src Pensions Funding interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `contribution_projection.rs`, `funded_ratio.rs`, `funding_gap.rs`, `funding_projection.rs`, `funding_sensitivity.rs`, `funding_validation.rs`, `normal_cost.rs`. The pinned owner design declares `src/pensions/funding/mod.rs` at line 849.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Compose these declared sibling contracts without introducing operational or financial effects: `contribution_projection`, `funded_ratio`, `funding_gap`, `funding_projection`, `funding_sensitivity`, `funding_validation`, `normal_cost`. Resolve individual prerequisite evidence before qualified interpretation. Preserve pure typed aggregate inputs, scope, method and precision. Calculated results do not determine individual eligibility, make claims decisions, establish actual settlement or create financial postings. Verify the declared composition of these previously qualified child contracts: `contribution_projection.rs`, `funded_ratio.rs`, `funding_gap.rs`, `funding_projection.rs`, `funding_sensitivity.rs`, `funding_validation.rs`, `normal_cost.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
Approved plan and custody/valuation inputs
   ↓
Src Pensions Funding interface composition
   ↓
Pension funding estimates
~~~

# Scalability

No semantic limit is imposed on valid pensions/funding records. Use bounded policy-driven pages or continuation with explicit coverage; no fabricated complete result.

# Determinism

Pin method and input version, scope and temporal basis. Order by plan edition, actuarial valuation date and stable contribution or benefit basis. Ingestion timing and consumer implementation cannot reinterpret a historical record.

# Resource safety

Use safe Rust. Use versioned approved aggregate plans and no custody, HR or recognition effects.

# Errors

Use typed BasisMismatch / MissingActual / UnsupportedMethod / CoverageIncomplete outcomes. Preserve original inputs and report error or qualified approximate results separately.

# Serialization

Version boundary fields `plan_ref`, `basis`, `as_of`, `amount_currency`, `qualification`. Store exact quantities with units/currency, explicit precision and scoped IDs; missing, null, unauthorized, invalid and qualified zero are not synonyms.

# Testing

**Proposed; NotRun.** Pension legacy and projection (NotRun). Preserve the existing Group Accounting calculator's legacy interpretation of reported zero actual return by substituting expected return at that boundary only. In the new qualified input, actual USD0 remains observed zero, with missing separately unqualified. A synthetic projected plan asset USD80 and obligation USD100 may give funding ratio 0.8 only when basis and date agree; ratio is not a compliance finding or posted deficit. For this module, compare closure over `contribution_projection.rs`, `funded_ratio.rs`, `funding_gap.rs`, `funding_projection.rs`, `funding_sensitivity.rs`, `funding_validation.rs`, `normal_cost.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.
