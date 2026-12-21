# Ownership

This file owns the simulation convergence contract in Actuarial `stochastic`. Planned Rust target: `src/stochastic/simulation_convergence.rs`. See pinned [Actuarial design](../../ACTUARIAL-DESIGN.md) at pinned source line 974. This is not an implemented target at the pin.

# Does not own

This file does not own Common Money, Calendar, Financial Math or Statistics primitives, Accounting recognition, Ledger posting, underwriting, claim approval or payments. It does not model biological mechanisms or give medical advice. Inputs must be authorized aggregate evidence for actuarial finance.

# Invariants

Track error/coverage and qualified numeric tolerances, not assured model accuracy. Preserve pure typed aggregate inputs, scope, method and precision. Calculated results do not determine individual eligibility, make claims decisions, establish actual settlement or create financial postings.

Distinguish a complete financially scoped approximation inside the approved tolerance from an interrupted run that merely reports the same candidate error. Tolerance conformance is not evidence of model validity.

# Integration

```text
Qualified aggregate actuarial scenarios
   ↓
simulation convergence
   ↓
Reproducible financial simulations
```

Require explicitly supplied input versions and conventions. Do not read ambient time, market rates or jurisdiction while computing.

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

File-specific proposed acceptance (NotRun): One qualified synthetic run completes all stated partitions with estimated error USD0.50 and allowed error USD1; return numerical criterion met. An interrupted run reports the same USD0.50 but no final partition; return no qualifying convergence.

Shared acceptance context: See [D144-F](../../ACTUARIAL-ACCEPTANCE-144.md#d144-f) (NotRun). Use same reported value with different scope and confirm independent approval remains required. Include one explicit violation of the file-level invariant and compare scoped outcomes.
