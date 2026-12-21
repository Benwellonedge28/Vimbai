# Ownership

This file owns regulatory constraints in the Maintenance `maintenance_optimisation` namespace. It is the implementation contract for planned `src/maintenance_optimisation/regulatory_constraints.rs` at repository pin `2187ba166dcc30a77bdfd54f24547caff9a3f0cb`, not a runtime capability.

Exact repository placement verified against [pinned master](../../MAINTENANCE-DESIGN.md) line 2132 for `rust/crates/domains/maintenance/src/maintenance_optimisation/regulatory_constraints.rs`. Planned design only, not implementation evidence.

# Does not own

This file does not own operational commands, mandatory constraint policy or generic optimizers. It does not change the baseline adapter, consumer or stored records.

# Invariants

Reference externally qualified restriction and effective applicability; missing mandatory requirement blocks recommendation. Scope every result to authorized tenant, Book and equipment where applicable; preserve the distinction between observed, proposed and qualified owner evidence.

Reconciliation rule: An ordinary building-maintenance proposal retains each externally supplied applicability record independently, with expired metadata shown separately from absent metadata.

# Integration

```text
approved constraint owners and advisory calculation results
   ↓
regulatory constraints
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

File-specific proposed acceptance (NotRun): Proposal P references restriction document R with expired edition and missing supplementary review S; expect two distinct unresolved reasons and no qualified proposal.

Case trace: [m122-g](../../MAINTENANCE-ANALYTICS-AND-INTEGRATION-ACCEPTANCE-122.md#m122-g).

See [M122-G](../../MAINTENANCE-ANALYTICS-AND-INTEGRATION-ACCEPTANCE-122.md#m122-g) (NotRun). Use the case as the shared fixture; add a dedicated success and rejection assertion for this module’s invariant. Snapshot the output before/after rejected input; no mutation or authoritative success may be emitted on rejection.
