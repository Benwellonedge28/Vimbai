<!-- Financial / budget observation; planned design only, no implementation claimed. -->

# Ownership

This file owns the budget observation contract for Alerts `financial/obligations`. The planned target `src/financial/obligations/budget_observation.rs` appears in the [pinned master](../../../ALERTS-DESIGN.md) at source line 1440.

# Does not own

This file does not own event transport, notification delivery, workflow action dispatch, accounting, or financial remediation. No protected effect is executed here.

# Invariants

Evaluate typed predicates over frozen scoped evidence. Missing input, verified zero and rule false are distinct; alert severity does not prove loss, admission or fraud. For budget observation, use scoped operational bounds and sanitized observations; preserve durable work and report incomplete processing explicitly. This companion only serves scoped historical observations and review status. It cannot send an alert or perform an action.

# Integration

~~~text
qualified domain observations and approved rule editions
   ↓
Financial / budget observation
   ↓
alert occurrence admission
~~~

# Scalability

No semantic limit is imposed on eligible budget observation work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `ObservationUnknown`, `RuleUnqualified`, `ScopeMismatch`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `observation_id`, `rule_edition`, `resource_scope`, `trigger_kind`, `severity`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** At src/financial/obligations/budget_observation.rs, use an isolated fixture for this contract: For budget observation, use scoped operational bounds and sanitized observations; preserve durable work and report incomplete processing explicitly. Keep the source cut fixed while crossing this file’s configured time, scope, or work boundary; do not change already qualified history.
