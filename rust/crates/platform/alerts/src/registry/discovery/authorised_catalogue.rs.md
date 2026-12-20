<!-- Registry / authorised catalogue; planned design only, no implementation claimed. -->

# Ownership

This file owns the authorised catalogue contract for Alerts `registry/discovery`. The planned target `src/registry/discovery/authorised_catalogue.rs` appears in the [pinned master](../../../ALERTS-DESIGN.md) at source line 420.

# Does not own

This file does not own event transport, notification delivery, workflow action dispatch, accounting, or financial remediation. No protected effect is executed here.

# Invariants

Evaluate typed predicates over frozen scoped evidence. Missing input, verified zero and rule false are distinct; alert severity does not prove loss, admission or fraud. For authorised catalogue, use registered scope and independently approved destination with current authority. A user-supplied string cannot widen audience or activate execution. Emit only scoped read models or retained evidence. Evidence is not authority to contact anyone, trigger a workflow or perform a business action.

# Integration

~~~text
qualified domain observations and approved rule editions
   ↓
Registry / authorised catalogue
   ↓
alert occurrence admission
~~~

# Scalability

No semantic limit is imposed on eligible authorised catalogue work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `ObservationUnknown`, `RuleUnqualified`, `ScopeMismatch`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `observation_id`, `rule_edition`, `resource_scope`, `trigger_kind`, `severity`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** At src/registry/discovery/authorised_catalogue.rs, use an isolated fixture for this contract: For authorised catalogue, use registered scope and independently approved destination with current authority. Feed a contrasting observation with identical presentation but conflicting provenance; verify the original scope and no protected effect.
