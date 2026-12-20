<!-- Risk accounting review request contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the accounting review request contract for Risk `financial_effects`. The planned target `src/financial_effects/accounting_review_request.rs` appears in the pinned master at source line 995.

# Does not own

This file does not own vulnerability testing, automated interventions, security operations, transactions, Accounting recognition or legal findings; no actions or permissions are applied by this read model; no external dispatch, physical control, or financial effect.

# Invariants

Distinguish observed exposures, projections and simulated outcomes. Unsupported assumptions or missing coverage cannot yield sourced zero; outputs do not execute transactions or postings. For accounting review request, bind the financial effects record to its stable scope, source edition and effective interval. A linked record cannot establish a downstream fact without independent evidence.

# Integration

~~~text
qualified input snapshot and reviewed assumptions
   ↓
Risk accounting review request contract
   ↓
risk estimates and financial owner review
~~~

# Scalability

No semantic limit is imposed on eligible accounting review request work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `MissingExposure`, `MethodUnsupported`, `CurrencyMismatch`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `scenario_id`, `source_cutoff`, `exposure_ref`, `currency`, `method_ref`, `result_kind`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** USD100 measured exposure and EUR100 exposure have no approved FX basis. Keep both scoped amounts instead of collapsing into 200 or silently assuming a rate. Verify the accounting review request result tracks its own scoped evidence; an unavailable owner result stays unresolved.
