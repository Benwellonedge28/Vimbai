<!-- Scenario Reference evidence boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns scenario reference in the Maintenance `maintenance_optimisation` namespace. It is the implementation contract for planned `src/maintenance_optimisation/scenario_reference.rs` at repository pin `2187ba166dcc30a77bdfd54f24547caff9a3f0cb`, not a runtime capability. The pinned owner design declares `src/maintenance_optimisation/scenario_reference.rs` at line 2140.

# Does not own

This file does not own operational commands, mandatory constraint policy or generic optimizers. It does not change the baseline adapter, consumer or stored records.

# Invariants

Pin constraint and feasibility revisions independently of objective scoring. Scope every result to authorized tenant, Book and equipment where applicable; preserve the distinction between observed, proposed and qualified owner evidence.

# Integration

~~~text
approved constraint owners and advisory calculation results
   ↓
Scenario Reference evidence boundary
   ↓
maintenance planner and human approver
~~~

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

**Proposed; NotRun.** **Infeasible cheap option.** Compare two ordinary maintenance schedule proposals: lower-cost A with missing mandatory owner restriction evidence and B with all mandatory constraints qualified. Exclude A from recommendations and retain reason; show B as advisory only. Remove B qualification and return no qualified candidate, not the best nominal score. At the scenario reference boundary, make the original observation incomplete while retaining the prior qualified record. Verify: Scope every result to authorized tenant, Book and equipment where applicable; preserve the distinction between observed, proposed and qualified owner evidence. Compare source result, not an inferred write.
