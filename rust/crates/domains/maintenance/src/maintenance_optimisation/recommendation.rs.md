# Ownership

This file owns recommendation in the Maintenance `maintenance_optimisation` namespace. It is the implementation contract for planned `src/maintenance_optimisation/recommendation.rs` at repository pin `2187ba166dcc30a77bdfd54f24547caff9a3f0cb`, not a runtime capability.

Exact planned location: [pinned master](../../MAINTENANCE-DESIGN.md) line 2142; design only, not implementation or execution evidence.

# Does not own

This file does not own operational commands, mandatory constraint policy or generic optimizers. It does not change the baseline adapter, consumer or stored records.

# Invariants

Publish feasible candidate with binding constraints, evidence and scenario; do not authorize execution. Scope every result to authorized tenant, Book and equipment where applicable; preserve the distinction between observed, proposed and qualified owner evidence.

Reconciliation rule: Recommendation evidence is an inert proposal with original context and observed review status rather than executed work.

# Integration

```text
approved constraint owners and advisory calculation results
   ↓
recommendation
   ↓
maintenance planner and human approver
```

# Scalability

No semantic limit is imposed on valid records. Use seek pagination or a bounded per-call batch budget; continuation stays on the same authorized snapshot and does not convert partial results to complete ones.

# Determinism

Pin editions and the as-of cutoff explicitly; canonicalize by scenario ID, feasibility and declared scoring tie order rather than arrival order. Conflicting versions require explicit selection or rejection.

# Resource safety

Use safe Rust, checked arithmetic and caller-driven budgets; do not hold a store lock across external calls. Redact or omit unrelated evidence before crossing scopes. Cancellation after dispatch leaves an unresolved outcome until reconciled.

# Errors

Report malformed input, inaccessible evidence, incompatible version or units, stale evidence and incomplete coverage distinctly. Omit unqualified result values without fabricating zero, normal condition or success.

# Serialization

Use a versioned representation carrying scenario ID, objective and constraint revisions, evaluation basis and feasibility state. Retain source identifiers and units without lossy coercion. Unknown schema majors fail closed; preserve prior published shapes via versioned adapters.

# Testing

File-specific proposed acceptance (NotRun): Recommendation R1 recorded without review observation remains proposed, not accepted or complete.

See [M122-G](../../MAINTENANCE-ANALYTICS-AND-INTEGRATION-ACCEPTANCE-122.md#m122-g) (NotRun). Use the case as the shared fixture; add a dedicated success and rejection assertion for this module’s invariant. Snapshot the output before/after rejected input; no mutation or authoritative success may be emitted on rejection.
