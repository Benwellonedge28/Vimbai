<!-- Src Financial Guarantees interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `credit_loss_reference.rs`, `expiry.rs`, `guarantee_call.rs`, `guarantee_reference.rs`, `guaranteed_obligation.rs`, `recognition_inputs.rs`, `release.rs`, `subsequent_measurement.rs`. The pinned owner design declares `src/financial_guarantees/mod.rs` at line 561.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Expose the declared sibling contracts (`credit_loss_reference`, `expiry`, `guarantee_call`, `guarantee_reference`, `guaranteed_obligation`, `recognition_inputs`, `release`, `subsequent_measurement`) under one family boundary. Loading this module changes no business state; effects belong to the individual command contracts. Scope every reference to its record owner and the applicable organization, Book and tenant. Historical editions and legacy responses remain reproducible; contemporary qualified results require applicable evidence. Verify the declared composition of these previously qualified child contracts: `credit_loss_reference.rs`, `expiry.rs`, `guarantee_call.rs`, `guarantee_reference.rs`, `guaranteed_obligation.rs`, `recognition_inputs.rs`, `release.rs`, `subsequent_measurement.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
Contract, Credit Risk and Accounting evidence
   ↓
Src Financial Guarantees interface composition
   ↓
Liability guarantee register
~~~

# Scalability

No semantic limit is imposed on valid financial guarantees records. Apply caller/owner resource policy with explicit continuation, unavailable capacity or incomplete coverage; do not report a truncated result as definitive.

# Determinism

Pin source revisions and effective time, and order by owner result vintage, component and original obligation ID. Ignore incidental wall-clock arrival order. Do not reinterpret past decisions after a correction.

# Resource safety

Use safe Rust. Read independent owner receipts at fixed revisions; report limits and missing coverage rather than starting duplicate valuations.

# Errors

Use typed outcomes for MeasurementUnavailable / WrongOwner / IncompatibleBasis / StaleValuation. Do not map unknown, unauthorized or missing evidence to a successful no-op. Preserve durable evidence of an attempted transition.

# Serialization

Version the boundary fields `guarantee_ref`, `beneficiary_ref`, `exposure_ref`, `scope`, `valuation_ref`. Preserve stable scoped IDs, explicit unit and exact amounts where present; keep absent, null, redacted, unknown and zero distinct where the declared source schema supports them.

# Testing

**Proposed; NotRun.** Lease change and independent evidence (NotRun). An accepted lease has USD1,000 recognized carrying amount, and an independently approved partial termination measures USD300 attributable to termination. Keep original edition and show proposed USD700 retained under the fixture basis. Asset update, liability measurement and committed financial effects are independent outcomes: one receipt cannot approve all. Missing valuation input blocks qualified new measurement, not retrieval of prior one. For this module, compare closure over `credit_loss_reference.rs`, `expiry.rs`, `guarantee_call.rs`, `guarantee_reference.rs`, `guaranteed_obligation.rs`, `recognition_inputs.rs`, `release.rs`, `subsequent_measurement.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.
