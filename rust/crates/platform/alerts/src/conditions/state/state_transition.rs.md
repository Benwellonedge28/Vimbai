<!-- Conditions / state transition; planned design only, no implementation claimed. -->

# Ownership

This file owns the state transition contract for Alerts `conditions/state`. The planned target `src/conditions/state/state_transition.rs` appears in the [pinned master](../../../ALERTS-DESIGN.md) at source line 624.

# Does not own

This file does not own event transport, notification delivery, workflow action dispatch, accounting, or financial remediation. No protected effect is executed here.

# Invariants

Evaluate typed predicates over frozen scoped evidence. Missing input, verified zero and rule false are distinct; alert severity does not prove loss, admission or fraud. For state transition, record the conditions / state fact with effective scope and source edition. A request or transport result cannot advance independent business state. This companion only serves scoped historical observations and review status. It cannot send an alert or perform an action.

# Integration

~~~text
qualified domain observations and approved rule editions
   ↓
Conditions / state transition
   ↓
alert occurrence admission
~~~

# Scalability

No semantic limit is imposed on eligible state transition work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `ObservationUnknown`, `RuleUnqualified`, `ScopeMismatch`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `observation_id`, `rule_edition`, `resource_scope`, `trigger_kind`, `severity`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** At src/conditions/state/state_transition.rs, use an isolated fixture for this contract: For state transition, record the conditions / state fact with effective scope and source edition. Feed a contrasting observation with identical presentation but conflicting provenance; verify the original scope and no protected effect.
