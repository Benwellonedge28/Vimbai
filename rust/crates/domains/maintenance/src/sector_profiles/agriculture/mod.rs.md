# Ownership

This file owns sector profiles / agriculture public boundary in the Maintenance `sector_profiles/agriculture` namespace. It is the implementation contract for planned `src/sector_profiles/agriculture/mod.rs` at repository pin `2187ba166dcc30a77bdfd54f24547caff9a3f0cb`, not a runtime capability.

Exact repository placement verified against pinned master line 2334; planned design only, not implementation evidence.

# Does not own

This file does not own regulatory interpretation, physical procedures or competent authority approval. It does not change the baseline adapter, consumer or stored records.

# Invariants

Expose only agreed DTOs/read or submit ports from this namespace; keep backend selection and authority checks behind the boundary. Preserve sibling distinctions across `agricultural_machinery.rs`, `irrigation_equipment.rs`, `seasonal_requirements.rs`. A module import must not dispatch work or read stores. Scope every result to authorized tenant, Book and equipment where applicable; preserve the distinction between observed, proposed and qualified owner evidence.

Reconciliation rule: Preserve independent agriculture equipment, irrigation equipment and seasonal-profile descriptor IDs and source editions; importing reviewed catalogue records does not authorize operation. Exact direct child interfaces: agricultural_machinery.rs, irrigation_equipment.rs, seasonal_requirements.rs.

# Integration

```text
approved sector profile owner and civilian asset catalog
   ↓
sector profiles / agriculture public boundary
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

File-specific proposed acceptance (NotRun): Two fictional garden supply catalogue records share a seasonal label but reference distinct equipment and irrigation profile editions; the reader preserves both and writes no equipment state.

See [M122-I](../../../MAINTENANCE-ANALYTICS-AND-INTEGRATION-ACCEPTANCE-122.md#m122-i) (NotRun). Exercise public imports without a backend, then run the sibling acceptance cases using an explicit fake owner port.
