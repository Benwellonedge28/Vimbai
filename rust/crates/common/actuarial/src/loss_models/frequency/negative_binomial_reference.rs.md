<!-- Actuarial negative binomial reference contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the negative binomial reference contract in Actuarial `loss_models/frequency`. Planned Rust target: `src/loss_models/frequency/negative_binomial_reference.rs`. See pinned Actuarial design at source line 668. This is not an implemented target at the pin.

# Does not own

This file does not own Common Money, Calendar, Financial Math or Statistics primitives, Accounting recognition, Ledger posting, underwriting, claim approval or payments. It does not model biological mechanisms or give medical advice. Inputs must be authorized aggregate evidence for actuarial finance; no policy approval, external dispatch, physical control, or financial effect.

# Invariants

Preserve exact chosen parameterization and exposure units. Preserve pure typed aggregate inputs, scope, method and precision. Calculated results do not determine individual eligibility, make claims decisions, establish actual settlement or create financial postings.

# Integration

~~~text
Qualified aggregate financial claim counts
   ↓
Actuarial negative binomial reference contract
   ↓
Approved frequency model references
~~~

# Scalability

No semantic limit is imposed on valid loss models/frequency records. Use bounded policy-driven pages or continuation with explicit coverage; no fabricated complete result.

# Determinism

Pin method and input version, scope and temporal basis. Order by qualified dataset, period, development stage and stable aggregate cell. Ingestion timing and consumer implementation cannot reinterpret a historical record.

# Resource safety

Use safe Rust. Protect approved aggregates and use bounded numeric resources, no independently inferred operational cause.

# Errors

Use typed MissingExposure / IncompatibleTriangle / Undefined / UnsupportedModel outcomes. Preserve original inputs and report error or qualified approximate results separately.

# Serialization

Version boundary fields `model_ref`, `cohort_ref`, `exposure`, `period`, `coverage`. Store exact quantities with units/currency, explicit precision and scoped IDs; missing, null, unauthorized, invalid and qualified zero are not synonyms.

# Testing

**Proposed; NotRun.** **Claims triangle and exact conservation (NotRun).** With old cohort eligible cumulative reported values USD100 then USD125, a qualified link ratio is 1.25 for that cohort. A newer origin lacks an observed development cell; do not use zero or claim it has matured. Split a compatible synthetic USD100 modelled loss into USD30 ceded and USD70 retained under approved assumptions. This says nothing about whether USD30 was accepted or received. Verify the negative binomial reference result tracks its own scoped evidence; an unavailable owner result stays unresolved.
