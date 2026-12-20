<!-- Authoritative Signal evidence boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns the authoritative signal contract for Alerts `conditions/external`. The pinned owner design declares `src/conditions/external/authoritative_signal.rs` at line 660.

# Does not own

This file does not own event transport, notification delivery, workflow action dispatch, accounting, or financial remediation.

# Invariants

Evaluate typed predicates over frozen scoped evidence. Missing input, verified zero and rule false are distinct; alert severity does not prove loss, admission or fraud. For authoritative signal, record the conditions / external fact with effective scope and source edition. A request or transport result cannot advance independent business state.

# Integration

~~~text
qualified domain observations and approved rule editions
   ↓
Authoritative Signal evidence boundary
   ↓
alert occurrence admission
~~~

# Scalability

No semantic limit is imposed on eligible authoritative signal work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `ObservationUnknown`, `RuleUnqualified`, `ScopeMismatch`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `observation_id`, `rule_edition`, `resource_scope`, `trigger_kind`, `severity`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. Cash utilization source unavailable: status is unknown, not zero or safe. A verified applicable threshold later creates one scoped alert, not an automatic financial action. Proposed file-specific synthetic fixture: Feed a typed source observation from edition 3 and a cached label from edition 2; only matching owner evidence qualifies, not display text alone.
