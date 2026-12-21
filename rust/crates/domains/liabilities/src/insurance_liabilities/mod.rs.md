<!-- Src Insurance Liabilities composition boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns the src insurance liabilities module surface and declared child composition, including `contractual_service_margin.rs`, `fulfillment_cash_flows.rs`, `incurred_claims.rs`, `insurance_contract_reference.rs`, `loss_component.rs`, `measurement_result_reference.rs`, `remaining_coverage.rs`, `remeasurement.rs`, `risk_adjustment_reference.rs`. The pinned owner design declares `src/insurance_liabilities/mod.rs` at line 527.

# Does not own

This file does not own reinterpreting child records, system-wide authority, or external effects on import.

# Invariants

Expose the declared sibling contracts (`contractual_service_margin`, `fulfillment_cash_flows`, `incurred_claims`, `insurance_contract_reference`, `loss_component`, `measurement_result_reference`, `remaining_coverage`, `remeasurement`, `risk_adjustment_reference`, `settlement`) under one family boundary. Loading this module changes no business state; effects belong to the individual command contracts. Scope every reference to its record owner and the applicable organization, Book and tenant. Historical editions and legacy responses remain reproducible; contemporary qualified results require applicable evidence. Keep the previously verified interfaces `contractual_service_margin.rs`, `fulfillment_cash_flows.rs`, `incurred_claims.rs`, `insurance_contract_reference.rs`, `loss_component.rs`, `measurement_result_reference.rs`, `remaining_coverage.rs`, `remeasurement.rs`, `risk_adjustment_reference.rs` in their declared ownership scopes. Composition does not itself apply a business effect.

# Integration

~~~text
Insurance owner and approved actuarial results
   ↓
Src Insurance Liabilities composition boundary
   ↓
Liability insured-obligation references
~~~

# Scalability

No semantic limit is imposed on valid insurance liabilities records. Apply caller/owner resource policy with explicit continuation, unavailable capacity or incomplete coverage; do not report a truncated result as definitive.

# Determinism

Pin source revisions and effective time, and order by owner result vintage, component and original obligation ID. Ignore incidental wall-clock arrival order. Do not reinterpret past decisions after a correction.

# Resource safety

Use safe Rust. Read independent owner receipts at fixed revisions; report limits and missing coverage rather than starting duplicate valuations.

# Errors

Use typed outcomes for MeasurementUnavailable / WrongOwner / IncompatibleBasis / StaleValuation. Do not map unknown, unauthorized or missing evidence to a successful no-op. Preserve durable evidence of an attempted transition.

# Serialization

Version the boundary fields `contract_ref`, `portfolio_ref`, `basis`, `as_of`, `valuation_ref`. Preserve stable scoped IDs, explicit unit and exact amounts where present; keep absent, null, redacted, unknown and zero distinct where the declared source schema supports them.

# Testing

**Proposed; NotRun.** Lease change and independent evidence (NotRun). An accepted lease has USD1,000 recognized carrying amount, and an independently approved partial termination measures USD300 attributable to termination. Keep original edition and show proposed USD700 retained under the fixture basis. Asset update, liability measurement and committed financial effects are independent outcomes: one receipt cannot approve all. Missing valuation input blocks qualified new measurement, not retrieval of prior one. Exercise the composition with the verified neighboring interfaces `contractual_service_margin.rs`, `fulfillment_cash_flows.rs`, `incurred_claims.rs`, `insurance_contract_reference.rs`, `loss_component.rs`, `measurement_result_reference.rs`, `remaining_coverage.rs`, `remeasurement.rs`, `risk_adjustment_reference.rs`. Omit one required child from the synthetic manifest to verify explicit incomplete composition; the remaining children must preserve their own contracts and no external effect occurs.
