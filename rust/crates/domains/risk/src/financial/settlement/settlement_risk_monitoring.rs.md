<!-- Risk settlement risk monitoring contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the settlement risk monitoring contract for Risk `financial/settlement`. The planned target `src/financial/settlement/settlement_risk_monitoring.rs` appears in the pinned master at source line 484.

# Does not own

This file does not own vulnerability testing, automated interventions, security operations, transactions, Accounting recognition or legal findings; no underwriting, credit decision, external dispatch, physical control, or financial effect.

# Invariants

Distinguish observed exposures, projections and simulated outcomes. Unsupported assumptions or missing coverage cannot yield sourced zero; outputs do not execute transactions or postings. For settlement risk monitoring, preserve exact amount/currency and distinguish decision, independent observed settlement and qualified posting. Match owner receipt to original operation before changing verified outcome.

# Integration

~~~text
qualified input snapshot and reviewed assumptions
   ↓
Risk settlement risk monitoring contract
   ↓
risk estimates and financial owner review
~~~

# Scalability

No semantic limit is imposed on eligible settlement risk monitoring work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `MissingExposure`, `MethodUnsupported`, `CurrencyMismatch`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `scenario_id`, `source_cutoff`, `exposure_ref`, `currency`, `method_ref`, `result_kind`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** USD100 measured exposure and EUR100 exposure have no approved FX basis. Keep both scoped amounts instead of collapsing into 200 or silently assuming a rate. Verify the settlement risk monitoring result tracks its own scoped evidence; an unavailable owner result stays unresolved.
