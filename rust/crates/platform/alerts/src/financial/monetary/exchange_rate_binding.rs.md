# Ownership

This file owns the exchange rate binding contract for Alerts `financial/monetary`. The planned target `src/financial/monetary/exchange_rate_binding.rs` appears in the [pinned master](../../../ALERTS-DESIGN.md) at pinned source line 1432.

# Does not own

This file does not own event transport, notification delivery, workflow action dispatch, accounting, or financial remediation.

# Invariants

Evaluate typed predicates over frozen scoped evidence. Missing input, verified zero and rule false are distinct; alert severity does not prove loss, admission or fraud. For exchange rate binding, record the financial / monetary fact with effective scope and source edition. A request or transport result cannot advance independent business state.

Keep exact source currencies and dated approved quote separate from any estimated conversion.

# Integration

```text
qualified domain observations and approved rule editions
   ↓
exchange rate binding
   ↓
alert occurrence admission
```

Preserve original scoped source and exact evidence; staged, admitted, transport acknowledged, receiver processed, and independently applied are distinct.

# Scalability

No semantic limit is imposed on eligible exchange rate binding work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `ObservationUnknown`, `RuleUnqualified`, `ScopeMismatch`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `observation_id`, `rule_edition`, `resource_scope`, `trigger_kind`, `severity`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): USD and EUR balances share value 100 but quote absent. Preserve native currencies with no comparable converted alert amount.

Original acceptance context: Apply [A01](../../../ALERTS-ACCEPTANCE-169.md#a01) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
