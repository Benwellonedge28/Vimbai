# Ownership

This file owns reliability engineering / functional analysis public boundary in the Maintenance `reliability_engineering/functional_analysis` namespace. It is the implementation contract for planned `src/reliability_engineering/functional_analysis/mod.rs` at repository pin `2187ba166dcc30a77bdfd54f24547caff9a3f0cb`, not a runtime capability.

Exact repository placement verified against [pinned master](../../../MAINTENANCE-DESIGN.md) line 2070 for `rust/crates/domains/maintenance/src/reliability_engineering/functional_analysis/mod.rs`. Planned design only, not implementation evidence.

# Does not own

This file does not own generic models, physical instructions or approvals to operate. It does not change the baseline adapter, consumer or stored records.

# Invariants

Expose only agreed DTOs/read or submit ports from this namespace; keep backend selection and authority checks behind the boundary. Preserve sibling distinctions across `functional_failure.rs`, `performance_requirement.rs`, `required_function.rs`. A module import must not dispatch work or read stores. Scope every result to authorized tenant, Book and equipment where applicable; preserve the distinction between observed, proposed and qualified owner evidence.

Reconciliation rule: Expose administrative office function identity, reviewed requirement reference, and reported failure as separate direct records; no physical assessment or service action.

Exact direct planned child contracts: `functional_failure.rs.md`, `performance_requirement.rs.md`, `required_function.rs.md`.

# Integration

```text
reviewed civilian asset evidence and responsible analyst
   ↓
reliability engineering / functional analysis public boundary
   ↓
maintenance engineering record reader
```

# Scalability

No semantic limit is imposed on valid records. Use seek pagination or a bounded per-call batch budget; continuation stays on the same authorized snapshot and does not convert partial results to complete ones.

# Determinism

Pin editions and the as-of cutoff explicitly; canonicalize by analysis revision and stable related-object IDs rather than arrival order. Conflicting versions require explicit selection or rejection.

# Resource safety

Use safe Rust, checked arithmetic and caller-driven budgets; do not hold a store lock across external calls. Redact or omit unrelated evidence before crossing scopes. Cancellation after dispatch leaves an unresolved outcome until reconciled.

# Errors

Fail startup/registration on incompatible declared capability; optional absent provider is explicit Unsupported. A retry must not instantiate another owner or replay business effects.

# Serialization

Use a versioned representation carrying configuration, analysis type and revision, scoped evidence IDs and review state. Retain source identifiers and units without lossy coercion. Unknown schema majors fail closed; preserve prior published shapes via versioned adapters.

# Testing

File-specific proposed acceptance (NotRun): A composed reader sees function F1 and requirement R2 with a report referencing earlier R1. Expect F1 and R2 metadata available but current failure qualification unresolved.

Case trace: [m122-h](../../../MAINTENANCE-ANALYTICS-AND-INTEGRATION-ACCEPTANCE-122.md#m122-h).

See [M122-H](../../../MAINTENANCE-ANALYTICS-AND-INTEGRATION-ACCEPTANCE-122.md#m122-h) (NotRun). Exercise public imports without a backend, then run the sibling acceptance cases using an explicit fake owner port.
