<!-- Financial_Math tax adjustment arithmetic contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the tax adjustment arithmetic contract in Financial Math `capital_cost_math`. Planned Rust target: `src/capital_cost_math/tax_adjustment_arithmetic.rs`. See pinned Financial Math design at source line 752. This is not an implemented target at the pin.

# Does not own

This file does not own Common Money or Calendar primitives, Statistics or Market Data, Accounting recognition, Ledger posting, Taxation policy, trade execution or currency movement. Financial Math computes pure numerical outputs only; no policy approval, external dispatch, physical control, or financial effect.

# Invariants

Apply supplied authorized tax factor; no interpretation or tax advice. Preserve pure typed inputs, scope, method and precision. Calculation results are not business authorization, settled outcomes, recognized values or posting evidence.

# Integration

~~~text
Approved financing assumptions and exact arithmetic
   ↓
Financial_Math tax adjustment arithmetic contract
   ↓
Capital cost numerical results
~~~

# Scalability

No semantic limit is imposed on valid capital cost math records. Use bounded policy-driven pages or continuation with explicit coverage; no fabricated complete result.

# Determinism

Pin method and input version, scope and temporal basis. Order by approved scenario vintage, basis, time and scoped leg. Ingestion timing and consumer implementation cannot reinterpret a historical record.

# Resource safety

Use safe Rust. Reject unsupported forecasts/market data rather than fetch or assume live inputs; no trade recommendation.

# Errors

Use typed IncompatibleBasis / MissingObservation / Undefined / ResultApproximate outcomes. Preserve original inputs and report error or qualified approximate results separately.

# Serialization

Version boundary fields `scope`, `component_rates`, `weights`, `amount_currency`, `basis`. Store exact quantities with units/currency, explicit precision and scoped IDs; missing, null, unauthorized, invalid and qualified zero are not synonyms.

# Testing

**Proposed; NotRun.** **Compatible valuation scenarios and forecasts (NotRun).** A synthetic FX quote of ZWG25 per USD1 at a declared cutoff converts USD4 to ZWG100 subject to stated exactness. Missing quote blocks conversion, not 1:1. An estimated probability-weighted scenario with one missing member does not normalize remaining weights without explicit owner policy, and is not a realized outcome even if displayed amount equals actuals. Verify the tax adjustment arithmetic result tracks its own scoped evidence; an unavailable owner result stays unresolved.
