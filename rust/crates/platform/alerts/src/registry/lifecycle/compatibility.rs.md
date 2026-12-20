<!-- Registry / compatibility; planned design only, no implementation claimed. -->

# Ownership

This file owns the compatibility contract for Alerts `registry/lifecycle`. The planned target `src/registry/lifecycle/compatibility.rs` appears in the [pinned master](../../../ALERTS-DESIGN.md) at source line 427.

# Does not own

This file does not own event transport, notification delivery, workflow action dispatch, accounting, or financial remediation. No protected effect is executed here.

# Invariants

Evaluate typed predicates over frozen scoped evidence. Missing input, verified zero and rule false are distinct; alert severity does not prove loss, admission or fraud. For compatibility, record the registry / lifecycle fact with effective scope and source edition. A request or transport result cannot advance independent business state. Emit only scoped read models or retained evidence. Evidence is not authority to contact anyone, trigger a workflow or perform a business action.

# Integration

~~~text
qualified domain observations and approved rule editions
   ↓
Registry / compatibility
   ↓
alert occurrence admission
~~~

# Scalability

No semantic limit is imposed on eligible compatibility work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `ObservationUnknown`, `RuleUnqualified`, `ScopeMismatch`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `observation_id`, `rule_edition`, `resource_scope`, `trigger_kind`, `severity`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** At src/registry/lifecycle/compatibility.rs, use an isolated fixture for this contract: For compatibility, record the registry / lifecycle fact with effective scope and source edition. Remove one independently qualifying reference; report unavailable, incomplete, or unknown rather than promoting readiness.
