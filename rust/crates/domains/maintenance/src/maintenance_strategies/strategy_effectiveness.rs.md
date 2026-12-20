<!-- Maintenance strategy effectiveness contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the proposed `maintenance_strategies::strategy_effectiveness` maintenance boundary, with implementation planned at `src/maintenance_strategies/strategy_effectiveness.rs`.

# Does not own

This file does not own equipment control, physical work procedures, stock custody, personnel authority, costing arithmetic, settlement, or ledger posting. Use qualified owner evidence for independently governed effects; no live dispatch, equipment or vehicle control, hazardous procedures or financial effect.

# Invariants

Compare qualified failure/downtime trends with compatible exposure evidence, not just raw counts. Planning never creates a work authorization or completed task.

# Integration

~~~text
competent rules and qualified planning sources
   ↓
Maintenance strategy effectiveness contract
   ↓
Maintenance proposed plan and governed task intake
~~~

# Scalability

No semantic limit is imposed on eligible maintenance objects or evidence. Admit bounded operations, stream/paginate stable results and preserve resumable progress; never equate partial processing with full coverage.

# Determinism

Pin calendar, governing rules, observed source and scope editions. Tie-break using stable IDs or committed sequence rather than arrival or wall-clock timing. Preserve original intent identity on retry.

# Resource safety

Use safe Rust. Bound temporary resources, release admission on cancellation, and retain needed original evidence identifiers. Do not hold a transaction across independent owner calls or expose protected contents in diagnostics.

# Errors

Distinguish PlanUnqualified / RequirementMissing. Treat absent, rejected and unknown outcomes distinctly; recover indeterminate writes by original identity.

# Serialization

Use versioned typed form with `plan_or_task_id, edition, scope, prerequisites, competent_source_ref`. Preserve exact numeric unit and presence, immutable revision and verification state; reject unsupported controlling values before mutation.

# Testing

**Proposed; NotRun.** A formerly approved task is superseded while an older approved plan still references it. Retain and audit the older edition; require explicit applicability and approval before rolling the new task into active work. Verify the strategy effectiveness result tracks its own scoped evidence; an unavailable owner result stays unresolved.
