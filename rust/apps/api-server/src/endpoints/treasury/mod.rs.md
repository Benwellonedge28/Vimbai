# Ownership

This file owns the endpoints / treasury module surface contract for Api Server `endpoints/treasury`. The planned target `src/endpoints/treasury/mod.rs` appears in the [pinned master](../../../API-SERVER-DESIGN.md) at source line 1641.

# Does not own

This file does not own Book rights, business rules, ledger posting, Accounting recognition, payment execution, credentials or arbitrary remote operations. It binds approved typed API inputs and outcomes only.

# Invariants

Each endpoint delegates domain policy and authoritative state to the identified owner. Shape success, a proposal, receipt label or transport acknowledgement cannot establish the outcome. Expose only mapped local interfaces: `cash_management.rs`, `cash_optimization.rs`, `cash_position.rs`, `debt_management.rs`, `foreign_exchange.rs`, `liquidity.rs`, `petty_cash.rs`, `reconciliation.rs`, `routes.rs`, `sovereign_treasury.rs`, `treasury_analytics.rs`, `treasury_compliance.rs`, `treasury_policy.rs`, `treasury_reporting.rs`, `treasury_risk.rs`. Imports perform no work and confer no authority.

Treasury facade preserves measured position, forecasts, reconciliations and risk observations as independent result kinds.

# Integration

```text
registered versioned API request and domain-owned evidence
   ↓
endpoints / treasury module surface
   ↓
authorized owning service and typed client response
```

Preserve original scoped source and exact evidence; received, staged, admitted, applied and independently posted are distinct.

# Scalability

No semantic limit is imposed on eligible endpoints / treasury module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `UnsupportedOperation`, `OwnerUnavailable`, `EffectUnqualified`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `route_id`, `contract_edition`, `book_id`, `original_operation_id`, `owner_effect_ref`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Verified observation 100 and forecast 120 remain two scoped records, not a 220 cash position.

Apply [A08](../../../API-SERVER-ACCEPTANCE-175.md#a08) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
