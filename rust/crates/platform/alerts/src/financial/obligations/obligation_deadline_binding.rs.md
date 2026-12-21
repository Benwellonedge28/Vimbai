<!-- Financial / obligation deadline binding; planned design only, no implementation claimed. -->

# Ownership

This file owns the obligation deadline binding contract for Alerts `financial/obligations`. The planned target `src/financial/obligations/obligation_deadline_binding.rs` appears in the [pinned master](../../../ALERTS-DESIGN.md) at source line 1441.

# Does not own

This file does not own event transport, notification delivery, workflow action dispatch, accounting, or financial remediation. No protected effect is executed here.

# Invariants

Evaluate typed predicates over frozen scoped evidence. Missing input, verified zero and rule false are distinct; alert severity does not prove loss, admission or fraud. For obligation deadline binding, record the financial / obligations fact with effective scope and source edition. A request or transport result cannot advance independent business state. This companion only serves scoped historical observations and review status. It cannot send an alert or perform an action.

# Integration

~~~text
qualified domain observations and approved rule editions
   ↓
Financial / obligation deadline binding
   ↓
alert occurrence admission
~~~

# Scalability

No semantic limit is imposed on eligible obligation deadline binding work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `ObservationUnknown`, `RuleUnqualified`, `ScopeMismatch`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `observation_id`, `rule_edition`, `resource_scope`, `trigger_kind`, `severity`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** At src/financial/obligations/obligation_deadline_binding.rs, use an isolated fixture for this contract: For obligation deadline binding, record the financial / obligations fact with effective scope and source edition. Keep count and display label equal, swap the single owner ID or edition governed here, and require an explicit incompatibility without coalescing old records.
