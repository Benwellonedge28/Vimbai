<!-- Registry / source registration; planned design only, no implementation claimed. -->

# Ownership

This file owns the source registration contract for Alerts `registry/registration`. The planned target `src/registry/registration/source_registration.rs` appears in the [pinned master](../../../ALERTS-DESIGN.md) at source line 409.

# Does not own

This file does not own event transport, notification delivery, workflow action dispatch, accounting, or financial remediation. No protected effect is executed here.

# Invariants

Evaluate typed predicates over frozen scoped evidence. Missing input, verified zero and rule false are distinct; alert severity does not prove loss, admission or fraud. For source registration, record the registry / registration fact with effective scope and source edition. A request or transport result cannot advance independent business state. Emit only scoped read models or retained evidence. Evidence is not authority to contact anyone, trigger a workflow or perform a business action.

# Integration

~~~text
qualified domain observations and approved rule editions
   ↓
Registry / source registration
   ↓
alert occurrence admission
~~~

# Scalability

No semantic limit is imposed on eligible source registration work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `ObservationUnknown`, `RuleUnqualified`, `ScopeMismatch`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `observation_id`, `rule_edition`, `resource_scope`, `trigger_kind`, `severity`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** At src/registry/registration/source_registration.rs, use an isolated fixture for this contract: For source registration, record the registry / registration fact with effective scope and source edition. Keep count and display label equal, swap the single owner ID or edition governed here, and require an explicit incompatibility without coalescing old records.
