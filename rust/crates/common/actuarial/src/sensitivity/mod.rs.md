# Ownership

This file owns the sensitivity module surface contract in Actuarial `sensitivity`. Planned Rust target: `src/sensitivity/mod.rs`. See pinned [Actuarial design](../../ACTUARIAL-DESIGN.md) at pinned source line 990. This is not an implemented target at the pin.

# Does not own

This file does not own Common Money, Calendar, Financial Math or Statistics primitives, Accounting recognition, Ledger posting, underwriting, claim approval or payments. It does not model biological mechanisms or give medical advice. Inputs must be authorized aggregate evidence for actuarial finance.

# Invariants

Compose these declared sibling contracts without introducing operational or financial effects: `combined_sensitivity`, `discount_rate_sensitivity`, `expense_sensitivity`, `inflation_sensitivity`, `lapse_sensitivity`, `longevity_sensitivity`, `mortality_sensitivity`, `salary_growth_sensitivity`, `sensitivity_request`, `sensitivity_result`. Resolve individual prerequisite evidence before qualified interpretation. Preserve pure typed aggregate inputs, scope, method and precision. Calculated results do not determine individual eligibility, make claims decisions, establish actual settlement or create financial postings.

The facade requires compatible authorized baseline, shock and metric scope before dispatching to the declared child. An isolated child result is a modeled financial comparison, not a new observation, approved benefit or ledger instruction.

# Integration

```text
Pinned baseline and qualified assumption deltas
   ↓
sensitivity module surface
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

File-specific proposed acceptance (NotRun): Use a synthetic approved expense shock to move forecast USD100 to USD110, with both editions preserved. Route a USD110 forecast from a different portfolio into the same facade, verify a scope mismatch, and assert neither the baseline USD100 nor any observed records change.

Shared acceptance context: See [D144-F](../../ACTUARIAL-ACCEPTANCE-144.md#d144-f) (NotRun). Use same reported value with different scope and confirm independent approval remains required. Include one explicit violation of the file-level invariant and compare scoped outcomes.
