<!-- Financial_Math capital budgeting validation contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the capital budgeting validation contract in Financial Math `capital_budgeting_math`. Planned Rust target: `src/capital_budgeting_math/capital_budgeting_validation.rs`. See pinned Financial Math design at source line 639. This is not an implemented target at the pin.

# Does not own

This file does not own Common Money or Calendar primitives, Statistics or Market Data, Accounting recognition, Ledger posting, Taxation policy, trade execution or currency movement. Financial Math computes pure numerical outputs only; no policy approval, external dispatch, physical control, or financial effect.

# Invariants

Check comparable periods/currencies and explicit scenario without deciding viability. Preserve pure typed inputs, scope, method and precision. Calculation results are not business authorization, settled outcomes, recognized values or posting evidence.

# Integration

~~~text
Caller-provided financial scenarios
   ↓
Financial_Math capital budgeting validation contract
   ↓
Appraisal mathematical results
~~~

# Scalability

No semantic limit is imposed on valid capital budgeting math records. Use bounded policy-driven pages or continuation with explicit coverage; no fabricated complete result.

# Determinism

Pin method and input version, scope and temporal basis. Order by approved scenario vintage, basis, time and scoped leg. Ingestion timing and consumer implementation cannot reinterpret a historical record.

# Resource safety

Use safe Rust. Reject unsupported forecasts/market data rather than fetch or assume live inputs; no trade recommendation.

# Errors

Use typed IncompatibleBasis / MissingObservation / Undefined / ResultApproximate outcomes. Preserve original inputs and report error or qualified approximate results separately.

# Serialization

Version boundary fields `scenario_ref`, `cashflows`, `rate_basis`, `valuation_date`, `result`. Store exact quantities with units/currency, explicit precision and scoped IDs; missing, null, unauthorized, invalid and qualified zero are not synonyms.

# Testing

**Proposed; NotRun.** **Compatible valuation scenarios and forecasts (NotRun).** A synthetic FX quote of ZWG25 per USD1 at a declared cutoff converts USD4 to ZWG100 subject to stated exactness. Missing quote blocks conversion, not 1:1. An estimated probability-weighted scenario with one missing member does not normalize remaining weights without explicit owner policy, and is not a realized outcome even if displayed amount equals actuals. Verify the capital budgeting validation result tracks its own scoped evidence; an unavailable owner result stays unresolved.
