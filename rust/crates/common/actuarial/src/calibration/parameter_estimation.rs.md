# Ownership

This file owns the parameter estimation contract in Actuarial `calibration`. Planned Rust target: `src/calibration/parameter_estimation.rs`. See pinned [Actuarial design](../../ACTUARIAL-DESIGN.md) at source line 936. This is not an implemented target at the pin.

# Does not own

This file does not own Common Money, Calendar, Financial Math or Statistics primitives, Accounting recognition, Ledger posting, underwriting, claim approval or payments. It does not model biological mechanisms or give medical advice. Inputs must be authorized aggregate evidence for actuarial finance.

# Invariants

Use owner-qualified aggregate financial parameters and provenance. Preserve pure typed aggregate inputs, scope, method and precision. Calculated results do not determine individual eligibility, make claims decisions, establish actual settlement or create financial postings.

# Integration

```text
Approved aggregate finance records and supplied model outputs
   ↓
parameter estimation
   ↓
Actuarial fit evidence
```

Require explicitly supplied input versions and conventions. Do not read ambient time, market rates or jurisdiction while computing.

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

See [D144-F](../../ACTUARIAL-ACCEPTANCE-144.md#d144-f) (NotRun). Use same reported value with different scope and confirm independent approval remains required. Include one explicit violation of the file-level invariant and compare scoped outcomes.

## Module-specific acceptance gate

The [pinned owning layout](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/common/actuarial/ACTUARIAL-DESIGN.md#L936) declares this planned module, not an active implementation. Extend [D144-F](../../ACTUARIAL-ACCEPTANCE-144.md#d144-f) using isolated synthetic fixtures only.

Fit one approved aggregate expense adjustment to a USD100 baseline with frozen loss assumptions. Data from wrong cohort cannot be used, and a proposed USD115 value never becomes an observed expense.

**NotRun.** Freeze inputs and capture the exact observable outcome, including unchanged related owner state.
