# Ownership

This file owns maintainability public boundary in the Maintenance `maintainability` namespace. It is the implementation contract for planned `src/maintainability/mod.rs` at repository pin `2187ba166dcc30a77bdfd54f24547caff9a3f0cb`, not a runtime capability.

Exact planned location: [pinned master](../../MAINTENANCE-DESIGN.md) line 963; design only, not implementation or execution evidence.

# Does not own

This file does not own physical procedures, diagnosis or release permission. It does not change the baseline adapter, consumer or stored records.

# Invariants

Expose only agreed DTOs/read or submit ports from this namespace; keep backend selection and authority checks behind the boundary. Preserve sibling distinctions across `access_constraints.rs`, `diagnostic_duration.rs`, `maintainability_assessment.rs`, `maintainability_target.rs`, `modular_replacement.rs`, `repair_duration.rs`, `repairability.rs`, `resource_constraints.rs`, `restoration_duration.rs`, `verification.rs`. A module import must not dispatch work or read stores. Scope every result to authorized tenant, Book and equipment where applicable; preserve the distinction between observed, proposed and qualified owner evidence.

Reconciliation rule: Maintainability facade composes owner-supplied evaluation records with explicit scope and observation revision, not equipment procedures. Exact direct child contracts: `access_constraints.rs`, `diagnostic_duration.rs`, `maintainability_assessment.rs`, `maintainability_target.rs`, `modular_replacement.rs`, `repair_duration.rs`, `repairability.rs`, `resource_constraints.rs`, `restoration_duration.rs`, `verification.rs`.

# Integration

```text
approved work timeline and declared resource constraints
   ↓
maintainability public boundary
   ↓
maintainability analysis reader
```

# Scalability

No semantic limit is imposed on valid records. Use seek pagination or a bounded per-call batch budget; continuation stays on the same authorized snapshot and does not convert partial results to complete ones.

# Determinism

Pin editions and the as-of cutoff explicitly; canonicalize by episode ID, segment basis and normalized bounds rather than arrival order. Conflicting versions require explicit selection or rejection.

# Resource safety

Use safe Rust, checked arithmetic and caller-driven budgets; do not hold a store lock across external calls. Redact or omit unrelated evidence before crossing scopes. Cancellation after dispatch leaves an unresolved outcome until reconciled.

# Errors

Fail startup/registration on incompatible declared capability; optional absent provider is explicit Unsupported. A retry must not instantiate another owner or replay business effects.

# Serialization

Use a versioned representation carrying equipment/configuration ID, episode ID, duration basis, valid-at and qualification status. Retain source identifiers and units without lossy coercion. Unknown schema majors fail closed; preserve prior published shapes via versioned adapters.

# Testing

File-specific proposed acceptance (NotRun): Two synthetic evaluations have same reported number but different record revisions; preserve both and no independently verified outcome.

See [M122-E](../../MAINTENANCE-ANALYTICS-AND-INTEGRATION-ACCEPTANCE-122.md#m122-e) (NotRun). Exercise public imports without a backend, then run the sibling acceptance cases using an explicit fake owner port.
