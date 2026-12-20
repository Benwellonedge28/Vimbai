<!-- Actuarial variance reduction reference contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the variance reduction reference contract in Actuarial `stochastic`. Planned Rust target: `src/stochastic/variance_reduction_reference.rs`. See pinned Actuarial design at source line 961. This is not an implemented target at the pin.

# Does not own

This file does not own Common Money, Calendar, Financial Math or Statistics primitives, Accounting recognition, Ledger posting, underwriting, claim approval or payments. It does not model biological mechanisms or give medical advice. Inputs must be authorized aggregate evidence for actuarial finance; no policy approval, external dispatch, physical control, or financial effect.

# Invariants

Use registered numerical approach for insured cashflow and preserve estimator caveats. Preserve pure typed aggregate inputs, scope, method and precision. Calculated results do not determine individual eligibility, make claims decisions, establish actual settlement or create financial postings.

# Integration

~~~text
Qualified aggregate actuarial scenarios
   ↓
Actuarial variance reduction reference contract
   ↓
Reproducible financial simulations
~~~

# Scalability

No semantic limit is imposed on valid stochastic records. Use bounded policy-driven pages or continuation with explicit coverage; no fabricated complete result.

# Determinism

Pin method and input version, scope and temporal basis. Order by approved model edition, baseline snapshot and declared perturbation identity. Ingestion timing and consumer implementation cannot reinterpret a historical record.

# Resource safety

Use safe Rust. Only aggregate financial scenarios with bounded approved inputs; no disease mechanism, physical or personalized simulation.

# Errors

Use typed UnreviewedModel / ModelDomainInvalid / IncomparableScenario / UnsupportedUse outcomes. Preserve original inputs and report error or qualified approximate results separately.

# Serialization

Version boundary fields `scenario_ref`, `model_ref`, `seed_ref`, `backend_rev`, `status`. Store exact quantities with units/currency, explicit precision and scoped IDs; missing, null, unauthorized, invalid and qualified zero are not synonyms.

# Testing

**Proposed; NotRun.** **Financial scenario and model governance (NotRun).** With an approved USD100 baseline and externally supplied synthetic insurance stress of USD15, expose USD115 as modelled scenario, not observed experience or policy approval. Changing cohort scope or missing approval must prevent reliance even if amounts agree. For population, medical and catastrophe topics only qualified aggregate administrative/financial values are used, without mechanism, clinical advice or individual decision. Verify the variance reduction reference result tracks its own scoped evidence; an unavailable owner result stays unresolved.
