# Ownership

This file owns the lapse sensitivity contract in Actuarial `sensitivity`. Planned Rust target: `src/sensitivity/lapse_sensitivity.rs`. See pinned [Actuarial design](../../ACTUARIAL-DESIGN.md) at pinned source line 998. This is not an implemented target at the pin.

# Does not own

This file does not own Common Money, Calendar, Financial Math or Statistics primitives, Accounting recognition, Ledger posting, underwriting, claim approval or payments. It does not model biological mechanisms or give medical advice. Inputs must be authorized aggregate evidence for actuarial finance.

# Invariants

Use scope-qualified aggregate financial lapse assumptions. Preserve pure typed aggregate inputs, scope, method and precision. Calculated results do not determine individual eligibility, make claims decisions, establish actual settlement or create financial postings.

Consume only approved aggregate contract exit assumptions for the exact book and forecast window. Do not turn scenario exits into actual cancellations or backfill missing probabilities from another cohort.

# Integration

```text
Pinned baseline and qualified assumption deltas
   ↓
lapse sensitivity
   ↓
Financial sensitivity results
```

Require explicitly supplied input versions and conventions. Do not read ambient time, market rates or jurisdiction while computing.

# Scalability

No semantic limit is imposed on valid sensitivity records. Use bounded policy-driven pages or continuation with explicit coverage; no fabricated complete result.

# Determinism

Pin method and input version, scope and temporal basis. Order by approved model edition, baseline snapshot and declared perturbation identity. Ingestion timing and consumer implementation cannot reinterpret a historical record.

# Resource safety

Use safe Rust. Only aggregate financial scenarios with bounded approved inputs; no disease mechanism, physical or personalized simulation.

# Errors

Use typed UnreviewedModel / ModelDomainInvalid / IncomparableScenario / UnsupportedUse outcomes. Preserve original inputs and report error or qualified approximate results separately.

# Serialization

Version boundary fields `scenario_ref`, `assumption_ref`, `delta`, `period`, `result`. Store exact quantities with units/currency, explicit precision and scoped IDs; missing, null, unauthorized, invalid and qualified zero are not synonyms.

# Testing

File-specific proposed acceptance (NotRun): For 100 aggregate contracts, compare an approved baseline exit probability 1/10 with scenario 1/5 for the same window. Return 10 versus 20 modeled exits and no actual cancellations. Supply the same 1/5 for a different cohort and reject the scenario comparison.

Shared acceptance context: See [D144-F](../../ACTUARIAL-ACCEPTANCE-144.md#d144-f) (NotRun). Use same reported value with different scope and confirm independent approval remains required. Include one explicit violation of the file-level invariant and compare scoped outcomes.
