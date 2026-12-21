<!-- Src Departmental Economics composition boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns the src departmental economics module surface and declared child composition, including `break_even_reference.rs`, `capacity_cost_reference.rs`, `contribution_reference.rs`, `departmental_cost_structure.rs`, `economic_context.rs`, `fixed_cost_reference.rs`, `investment_return_reference.rs`, `marginal_cost_reference.rs`, `operating_leverage_reference.rs`, `opportunity_cost_reference.rs`, `scenario_reference.rs`, `variable_cost_reference.rs`. The pinned owner design declares `src/departmental_economics/mod.rs` at line 2157.

# Does not own

This file does not own reinterpreting child records, system-wide authority, or external effects on import.

# Invariants

Compose and expose the designated family contracts without reinterpreting owner outcomes. Immediate siblings in scope: `break_even_reference`, `capacity_cost_reference`, `contribution_reference`, `departmental_cost_structure`, `economic_context`, `fixed_cost_reference`, `investment_return_reference`, `marginal_cost_reference`, `operating_leverage_reference`, `opportunity_cost_reference`, `scenario_reference`, `variable_cost_reference`, `verification`. Require callers to use the individual contract for state transitions; module initialization produces no domain effect. Scope every state or reference to the authoritative organization and, where applicable, Book and tenant. Disallow mutations unless the exact expected revision, applicable authority and prerequisite evidence match. Keep the previously verified interfaces `break_even_reference.rs`, `capacity_cost_reference.rs`, `contribution_reference.rs`, `departmental_cost_structure.rs`, `economic_context.rs`, `fixed_cost_reference.rs`, `investment_return_reference.rs`, `marginal_cost_reference.rs`, `operating_leverage_reference.rs`, `opportunity_cost_reference.rs`, `scenario_reference.rs`, `variable_cost_reference.rs` in their declared ownership scopes. Composition does not itself apply a business effect.

# Integration

~~~text
Accounting and Calculations
   ↓
Src Departmental Economics composition boundary
   ↓
Departmental decision support
~~~

# Scalability

No semantic limit is imposed on valid departmental economics records. Read by scoped index and pinned snapshot; apply execution budgets and return explicit continuation or unavailable coverage rather than partial silent success.

# Determinism

Pin the declared input editions, effective instant and cutoff. Order by comparison period, scenario or benchmark vintage, stable input ID. Compare canonical values, not display labels or wall-clock arrival. Keep effective history when later corrections arrive.

# Resource safety

Use safe Rust. Scope buffers to bounded pages and avoid write locks across owner calls. Use checked exact arithmetic where quantities apply, and release uncommitted resources on cancellation; reconcile dispatched effects before retrying.

# Errors

Separate InvalidInput, ScopeDenied, StaleRevision, Conflict, EvidenceMissing and OutcomeUnknown. Report definitive rejection separately from unresolved downstream state; never coerce ambiguity to completion or zero. Rejected transitions leave prior committed state unchanged.

# Serialization

Versioned boundary fields: `scenario_id`, `period`, `currency`, `assumptions_revision`, `result_reference`. Keep stable scoped identifiers, explicit units and exact values without binary float conversion. For external dates retain governing zone/calendar where applicable. Unrecognized required evidence or enum revisions must not activate state.

# Testing

**Proposed; NotRun.** Scenario and benchmark reproducibility (NotRun). For planned scenarios with 6 accepted service units and USD15.00 eligible exact costs, qualified unit cost is USD2.50; zero units yields an undefined unit cost. A comparison with different output coverage remains incomparable unless an approved normalization is applied. Replaying frozen inputs reproduces results regardless of arrival order. Scenario approval alone cannot enact closure or outsourcing. Exercise the composition with the verified neighboring interfaces `break_even_reference.rs`, `capacity_cost_reference.rs`, `contribution_reference.rs`, `departmental_cost_structure.rs`, `economic_context.rs`, `fixed_cost_reference.rs`, `investment_return_reference.rs`, `marginal_cost_reference.rs`, `operating_leverage_reference.rs`, `opportunity_cost_reference.rs`, `scenario_reference.rs`, `variable_cost_reference.rs`. Omit one required child from the synthetic manifest to verify explicit incomplete composition; the remaining children must preserve their own contracts and no external effect occurs.
