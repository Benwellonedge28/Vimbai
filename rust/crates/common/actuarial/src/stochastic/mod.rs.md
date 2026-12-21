# Ownership

This file owns the stochastic module surface contract in Actuarial `stochastic`. Planned Rust target: `src/stochastic/mod.rs`. See pinned [Actuarial design](../../ACTUARIAL-DESIGN.md) at pinned source line 963. This is not an implemented target at the pin.

# Does not own

This file does not own Common Money, Calendar, Financial Math or Statistics primitives, Accounting recognition, Ledger posting, underwriting, claim approval or payments. It does not model biological mechanisms or give medical advice. Inputs must be authorized aggregate evidence for actuarial finance.

# Invariants

Compose these declared sibling contracts without introducing operational or financial effects: `claim_path_projection`, `life_path_projection`, `monte_carlo_projection`, `population_path_projection`, `random_stream_reference`, `seed_reference`, `simulation_context`, `simulation_convergence`, `simulation_request`, `simulation_result`, `simulation_validation`, `variance_reduction_reference`. Resolve individual prerequisite evidence before qualified interpretation. Preserve pure typed aggregate inputs, scope, method and precision. Calculated results do not determine individual eligibility, make claims decisions, establish actual settlement or create financial postings.

Bind financial simulation requests, execution context and sampled results by exact scope and plan references; one partial execution cannot qualify a completed result, regardless of its numeric estimate.

# Integration

```text
Qualified aggregate actuarial scenarios
   ↓
stochastic module surface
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

File-specific proposed acceptance (NotRun): A full synthetic calculation and an interrupted one both report provisional USD20. Through the facade only the complete run may carry qualified completion; both records retain unique provenance and no payment or ledger effects.

Shared acceptance context: See [D144-F](../../ACTUARIAL-ACCEPTANCE-144.md#d144-f) (NotRun). Use same reported value with different scope and confirm independent approval remains required. Include one explicit violation of the file-level invariant and compare scoped outcomes.
