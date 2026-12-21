# Ownership

This file owns safety constraints in the Maintenance `maintenance_optimisation` namespace. It is the implementation contract for planned `src/maintenance_optimisation/safety_constraints.rs` at repository pin `2187ba166dcc30a77bdfd54f24547caff9a3f0cb`, not a runtime capability.

Exact owning design pin: [rust/crates/domains/maintenance/MAINTENANCE-DESIGN.md:2131](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/domains/maintenance/MAINTENANCE-DESIGN.md#L2131).

# Does not own

This file does not own operational commands, mandatory constraint policy or generic optimizers. It does not change the baseline adapter, consumer or stored records.

# Invariants

Accept only explicit owner-approved constraints as opaque records; reject stale/missing mandatory evidence and never derive procedures. Scope every result to authorized tenant, Book and equipment where applicable; preserve the distinction between observed, proposed and qualified owner evidence.

**File-specific invariant:** An ordinary office furniture proposal stores only an external administrative constraint-document identity and version; does not interpret safety constraints, propose relaxation, rank physical options or approve work.

# Integration

```text
approved constraint owners and advisory calculation results
   ↓
safety constraints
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

See [M122-G](../../MAINTENANCE-ANALYTICS-AND-INTEGRATION-ACCEPTANCE-122.md#m122-g) (NotRun). Use the case as the shared fixture; add a dedicated success and rejection assertion for this module’s invariant. Snapshot the output before/after rejected input; no mutation or authoritative success may be emitted on rejection.

**File-specific proposed acceptance (NotRun):** Proposal P has external requirement R@1 reviewed and R@2 missing. Reader reports current constraint-review unresolved, no approved schedule change.

Original acceptance trace: `rust/crates/domains/maintenance/MAINTENANCE-ANALYTICS-AND-INTEGRATION-ACCEPTANCE-122.md#m122-g`. This is design qualification only; execution and owner acceptance remain NotRun.
