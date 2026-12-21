# Ownership

This file owns sector profiles / manufacturing public boundary in the Maintenance `sector_profiles/manufacturing` namespace. It is the implementation contract for planned `src/sector_profiles/manufacturing/mod.rs` at repository pin `2187ba166dcc30a77bdfd54f24547caff9a3f0cb`, not a runtime capability.

Exact repository placement verified against pinned master line 2329; planned design only, not implementation evidence.

# Does not own

This file does not own regulatory interpretation, physical procedures or competent authority approval. It does not change the baseline adapter, consumer or stored records.

# Invariants

Expose only agreed DTOs/read or submit ports from this namespace; keep backend selection and authority checks behind the boundary. Preserve sibling distinctions across `production_equipment.rs`, `production_windows.rs`, `reliability_requirements.rs`. A module import must not dispatch work or read stores. Scope every result to authorized tenant, Book and equipment where applicable; preserve the distinction between observed, proposed and qualified owner evidence.

Reconciliation rule: Keep production equipment catalogue, named production-window reference and reliability-document association in distinct descriptor records; importing them does not activate equipment or reserve a window. Exact direct child interfaces: production_equipment.rs, production_windows.rs, reliability_requirements.rs.

# Integration

```text
approved sector profile owner and civilian asset catalog
   ↓
sector profiles / manufacturing public boundary
   ↓
maintenance profile selection and review
```

# Scalability

No semantic limit is imposed on valid records. Use seek pagination or a bounded per-call batch budget; continuation stays on the same authorized snapshot and does not convert partial results to complete ones.

# Determinism

Pin editions and the as-of cutoff explicitly; canonicalize by profile ID, effective range and edition rather than arrival order. Conflicting versions require explicit selection or rejection.

# Resource safety

Use safe Rust, checked arithmetic and caller-driven budgets; do not hold a store lock across external calls. Redact or omit unrelated evidence before crossing scopes. Cancellation after dispatch leaves an unresolved outcome until reconciled.

# Errors

Fail startup/registration on incompatible declared capability; optional absent provider is explicit Unsupported. A retry must not instantiate another owner or replay business effects.

# Serialization

Use a versioned representation carrying qualified profile ID, version, effective scope, evidence class and applicability status. Retain source identifiers and units without lossy coercion. Unknown schema majors fail closed; preserve prior published shapes via versioned adapters.

# Testing

File-specific proposed acceptance (NotRun): A fictitious notebook manufacturer catalogues two office printer profile editions, only one carrying a window reference; missing stays absent and no activity is created.

See [M122-I](../../../MAINTENANCE-ANALYTICS-AND-INTEGRATION-ACCEPTANCE-122.md#m122-i) (NotRun). Exercise public imports without a backend, then run the sibling acceptance cases using an explicit fake owner port.
