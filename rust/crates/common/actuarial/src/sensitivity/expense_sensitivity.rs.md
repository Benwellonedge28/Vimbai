# Ownership

This file owns the expense sensitivity contract in Actuarial `sensitivity`. Planned Rust target: `src/sensitivity/expense_sensitivity.rs`. See pinned [Actuarial design](../../ACTUARIAL-DESIGN.md) at pinned source line 997. This is not an implemented target at the pin.

# Does not own

This file does not own Common Money, Calendar, Financial Math or Statistics primitives, Accounting recognition, Ledger posting, underwriting, claim approval or payments. It does not model biological mechanisms or give medical advice. Inputs must be authorized aggregate evidence for actuarial finance.

# Invariants

Vary only the scoped approved expense factor. Preserve pure typed aggregate inputs, scope, method and precision. Calculated results do not determine individual eligibility, make claims decisions, establish actual settlement or create financial postings.

Change only the stated expense component on the baseline's scope; fixed and variable expenses remain independently attributable. Leave the baseline version untouched.

# Integration

```text
Pinned baseline and qualified assumption deltas
   ↓
expense sensitivity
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

File-specific proposed acceptance (NotRun): Baseline total expense is USD100, with USD30 fixed and USD70 variable for P1. Apply a plus-USD10 fixed-expense shift producing USD110, retaining USD70 variable and original baseline USD100. Offer a factor scoped to P2 and expect unresolved comparison.

Shared acceptance context: See [D144-F](../../ACTUARIAL-ACCEPTANCE-144.md#d144-f) (NotRun). Use same reported value with different scope and confirm independent approval remains required. Include one explicit violation of the file-level invariant and compare scoped outcomes.
