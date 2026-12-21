# Ownership

This file owns the scenarios module surface contract in Actuarial `scenarios`. Planned Rust target: `src/scenarios/mod.rs`. See pinned [Actuarial design](../../ACTUARIAL-DESIGN.md) at pinned source line 946. This is not an implemented target at the pin.

# Does not own

This file does not own Common Money, Calendar, Financial Math or Statistics primitives, Accounting recognition, Ledger posting, underwriting, claim approval or payments. It does not model biological mechanisms or give medical advice. Inputs must be authorized aggregate evidence for actuarial finance.

# Invariants

Compose these declared sibling contracts without introducing operational or financial effects: `adverse_scenario`, `baseline_scenario`, `catastrophe_scenario`, `climate_exposure_scenario`, `combined_scenario`, `discount_rate_shock`, `favourable_scenario`, `inflation_shock`, `longevity_shock`, `morbidity_shock`, `mortality_shock`, `pandemic_scenario`, `scenario_comparison`, `scenario_definition`. Resolve individual prerequisite evidence before qualified interpretation. Preserve pure typed aggregate inputs, scope, method and precision. Calculated results do not determine individual eligibility, make claims decisions, establish actual settlement or create financial postings.

Compose modelled financial scenarios only, preserving the exact version and approved change scope from the registry. The facade cannot introduce external event simulation or overwrite observed portfolio data.

# Integration

```text
Approved hypothetical aggregate economic assumptions
   ↓
scenarios module surface
   ↓
Financial scenario comparisons
```

Require explicitly supplied input versions and conventions. Do not read ambient time, market rates or jurisdiction while computing.

# Scalability

No semantic limit is imposed on valid scenarios records. Use bounded policy-driven pages or continuation with explicit coverage; no fabricated complete result.

# Determinism

Pin method and input version, scope and temporal basis. Order by approved model edition, baseline snapshot and declared perturbation identity. Ingestion timing and consumer implementation cannot reinterpret a historical record.

# Resource safety

Use safe Rust. Only aggregate financial scenarios with bounded approved inputs; no disease mechanism, physical or personalized simulation.

# Errors

Use typed UnreviewedModel / ModelDomainInvalid / IncomparableScenario / UnsupportedUse outcomes. Preserve original inputs and report error or qualified approximate results separately.

# Serialization

Version boundary fields `scenario_ref`, `baseline_ref`, `changes`, `period`, `coverage`. Store exact quantities with units/currency, explicit precision and scoped IDs; missing, null, unauthorized, invalid and qualified zero are not synonyms.

# Testing

File-specific proposed acceptance (NotRun): Load an authorized USD100 modeled baseline and a supplied authorized financial shock +USD15 to get a modeled comparison to USD115. Replay the same numeric change with the wrong portfolio reference and refuse the comparison while leaving the baseline intact.

Shared acceptance context: See [D144-F](../../ACTUARIAL-ACCEPTANCE-144.md#d144-f) (NotRun). Use same reported value with different scope and confirm independent approval remains required. Include one explicit violation of the file-level invariant and compare scoped outcomes.
