<!-- Src Public Sector interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `bilateral_debt.rs`, `concessional_financing.rs`, `domestic_debt.rs`, `external_debt.rs`, `fiscal_risk_inputs.rs`, `multilateral_debt.rs`, `municipal_obligations.rs`, `public_guarantees.rs`, `social_benefit_obligations.rs`, `sovereign_obligations.rs`. The pinned owner design declares `src/public_sector/mod.rs` at line 589.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Expose the declared sibling contracts (`bilateral_debt`, `concessional_financing`, `domestic_debt`, `external_debt`, `fiscal_risk_inputs`, `multilateral_debt`, `municipal_obligations`, `public_guarantees`, `social_benefit_obligations`, `sovereign_obligations`) under one family boundary. Loading this module changes no business state; effects belong to the individual command contracts. Scope every reference to its record owner and the applicable organization, Book and tenant. Historical editions and legacy responses remain reproducible; contemporary qualified results require applicable evidence. Verify the declared composition of these previously qualified child contracts: `bilateral_debt.rs`, `concessional_financing.rs`, `domestic_debt.rs`, `external_debt.rs`, `fiscal_risk_inputs.rs`, `multilateral_debt.rs`, `municipal_obligations.rs`, `public_guarantees.rs`, `social_benefit_obligations.rs`, `sovereign_obligations.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
Public Finance and qualified debt authorities
   ↓
Src Public Sector interface composition
   ↓
Liability public obligation references
~~~

# Scalability

No semantic limit is imposed on valid public sector records. Apply caller/owner resource policy with explicit continuation, unavailable capacity or incomplete coverage; do not report a truncated result as definitive.

# Determinism

Pin source revisions and effective time, and order by owner result vintage, component and original obligation ID. Ignore incidental wall-clock arrival order. Do not reinterpret past decisions after a correction.

# Resource safety

Use safe Rust. Read independent owner receipts at fixed revisions; report limits and missing coverage rather than starting duplicate valuations.

# Errors

Use typed outcomes for MeasurementUnavailable / WrongOwner / IncompatibleBasis / StaleValuation. Do not map unknown, unauthorized or missing evidence to a successful no-op. Preserve durable evidence of an attempted transition.

# Serialization

Version the boundary fields `issuer_ref`, `facility_ref`, `scope`, `currency`, `term_rev`. Preserve stable scoped IDs, explicit unit and exact amounts where present; keep absent, null, redacted, unknown and zero distinct where the declared source schema supports them.

# Testing

**Proposed; NotRun.** Lease change and independent evidence (NotRun). An accepted lease has USD1,000 recognized carrying amount, and an independently approved partial termination measures USD300 attributable to termination. Keep original edition and show proposed USD700 retained under the fixture basis. Asset update, liability measurement and committed financial effects are independent outcomes: one receipt cannot approve all. Missing valuation input blocks qualified new measurement, not retrieval of prior one. For this module, compare closure over `bilateral_debt.rs`, `concessional_financing.rs`, `domestic_debt.rs`, `external_debt.rs`, `fiscal_risk_inputs.rs`, `multilateral_debt.rs`, `municipal_obligations.rs`, `public_guarantees.rs`, `social_benefit_obligations.rs`, `sovereign_obligations.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.
