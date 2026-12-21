# Ownership

This file owns the combined sensitivity contract in Actuarial `sensitivity`. Planned Rust target: `src/sensitivity/combined_sensitivity.rs`. See pinned [Actuarial design](../../ACTUARIAL-DESIGN.md) at source line 999. This is not an implemented target at the pin.

# Does not own

This file does not own Common Money, Calendar, Financial Math or Statistics primitives, Accounting recognition, Ledger posting, underwriting, claim approval or payments. It does not model biological mechanisms or give medical advice. Inputs must be authorized aggregate evidence for actuarial finance.

# Invariants

Keep interaction and residual explicit, don't assume summation. Preserve pure typed aggregate inputs, scope, method and precision. Calculated results do not determine individual eligibility, make claims decisions, establish actual settlement or create financial postings.

# Integration

```text
Pinned baseline and qualified assumption deltas
   ↓
combined sensitivity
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

See [D144-F](../../ACTUARIAL-ACCEPTANCE-144.md#d144-f) (NotRun). Use same reported value with different scope and confirm independent approval remains required. Include one explicit violation of the file-level invariant and compare scoped outcomes.

## Module-specific acceptance gate

The [pinned owning layout](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/common/actuarial/ACTUARIAL-DESIGN.md#L999) declares this planned module, not an active implementation. Extend [D144-F](../../ACTUARIAL-ACCEPTANCE-144.md#d144-f) using isolated synthetic fixtures only.

Approved synthetic USD15 stress to USD100 yields modeled USD115. Reusing the same driver twice requires separate explicit composition, not a duplicated assumed effect.

**NotRun.** Freeze inputs and capture the exact observable outcome, including unchanged related owner state.
