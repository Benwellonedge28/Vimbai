<!-- Model Fitting completeness evidence; planned design only, no implementation claimed. -->

# Ownership

This file owns the model fitting contract in Actuarial `calibration`. The pinned owner design declares `src/calibration/model_fitting.rs` at line 937.

# Does not own

This file does not own Common Money, Calendar, Financial Math or Statistics primitives, Accounting recognition, Ledger posting, underwriting, claim approval or payments. It does not model biological mechanisms or give medical advice. Inputs must be authorized aggregate evidence for actuarial finance.

# Invariants

Delegate approved aggregate financial/statistical computation, reject unsupported application. Preserve pure typed aggregate inputs, scope, method and precision. Calculated results do not determine individual eligibility, make claims decisions, establish actual settlement or create financial postings.

# Integration

~~~text
Approved aggregate finance records and supplied model outputs
   ↓
Model Fitting completeness evidence
   ↓
Actuarial fit evidence
~~~

# Scalability

No semantic limit is imposed on valid calibration records. Use bounded policy-driven pages or continuation with explicit coverage; no fabricated complete result.

# Determinism

Pin method and input version, scope and temporal basis. Order by approved model edition, baseline snapshot and declared perturbation identity. Ingestion timing and consumer implementation cannot reinterpret a historical record.

# Resource safety

Use safe Rust. Only aggregate financial scenarios with bounded approved inputs; no disease mechanism, physical or personalized simulation.

# Errors

Use typed UnreviewedModel / ModelDomainInvalid / IncomparableScenario / UnsupportedUse outcomes. Preserve original inputs and report error or qualified approximate results separately.

# Serialization

Version boundary fields `model_ref`, `data_ref`, `fit_ref`, `scope`, `qualification`. Store exact quantities with units/currency, explicit precision and scoped IDs; missing, null, unauthorized, invalid and qualified zero are not synonyms.

# Testing

**Proposed; NotRun.** Financial scenario and model governance (NotRun). With an approved USD100 baseline and externally supplied synthetic insurance stress of USD15, expose USD115 as modelled scenario, not observed experience or policy approval. Changing cohort scope or missing approval must prevent reliance even if amounts agree. For population, medical and catastrophe topics only qualified aggregate administrative/financial values are used, without mechanism, clinical advice or individual decision. For this typed boundary: Compare a complete local synthetic observation with a second observation missing its required owner basis. Keep the original observed values for `model_ref`, `data_ref`, `fit_ref` distinct from the unqualified observation; do not flatten the difference to one success/default. Use a local synthetic fixture; observe no source writes.
