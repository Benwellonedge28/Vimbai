# Ownership

This file owns the endpoints / budgeting module surface contract for Api Server `endpoints/budgeting`. The planned target `src/endpoints/budgeting/mod.rs` appears in the [pinned master](../../../API-SERVER-DESIGN.md) at pinned source line 1803.

# Does not own

This file does not own Book rights, business rules, ledger posting, Accounting recognition, payment execution, credentials or arbitrary remote operations. It binds approved typed API inputs and outcomes only.

# Invariants

Each endpoint delegates domain policy and authoritative state to the identified owner. Shape success, a proposal, receipt label or transport acknowledgement cannot establish the outcome. Expose only mapped local interfaces: `activity_based_budget.rs`, `appropriation_control.rs`, `budget_register.rs`, `capital_budget.rs`, `cash_budget.rs`, `flexible_budget.rs`, `master_budget.rs`, `operating_budget.rs`, `reports.rs`, `rolling_forecast.rs`, `routes.rs`, `scenario_analysis.rs`, `sensitivity_analysis.rs`, `variance_analysis.rs`, `zero_based_budget.rs`. Imports perform no work and confer no authority.

Keep appropriations, commitments and scenario forecasts distinct from realized spending and Accounting evidence.

# Integration

```text
registered versioned API request and domain-owned evidence
   ↓
endpoints / budgeting module surface
   ↓
authorized owning service and typed client response
```

Preserve original scoped source and exact evidence; received, staged, admitted, applied and independently posted are distinct.

# Scalability

No semantic limit is imposed on eligible endpoints / budgeting module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `UnsupportedOperation`, `OwnerUnavailable`, `EffectUnqualified`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `route_id`, `contract_edition`, `book_id`, `original_operation_id`, `owner_effect_ref`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Owner confirms allocation USD100 and USD25 reservation while no confirmed spending exists. Expose approved and reserved values without inferring actual spend.

Shared acceptance context: Apply [A08](../../../API-SERVER-ACCEPTANCE-175.md#a08) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
