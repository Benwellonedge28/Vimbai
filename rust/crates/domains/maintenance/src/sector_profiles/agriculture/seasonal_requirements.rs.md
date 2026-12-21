# Ownership

This file owns seasonal requirements in the Maintenance `sector_profiles/agriculture` namespace. It is the implementation contract for planned `src/sector_profiles/agriculture/seasonal_requirements.rs` at repository pin `2187ba166dcc30a77bdfd54f24547caff9a3f0cb`, not a runtime capability.

Exact planned location: [pinned master](../../../MAINTENANCE-DESIGN.md) line 2337; design only, not implementation or execution evidence.

# Does not own

This file does not own regulatory interpretation, physical procedures or competent authority approval. It does not change the baseline adapter, consumer or stored records.

# Invariants

Resolve local season boundaries from an explicit calendar edition; absent season is not year-round approval. Scope every result to authorized tenant, Book and equipment where applicable; preserve the distinction between observed, proposed and qualified owner evidence.

Reconciliation rule: A seasonal requirements record retains period label and source edition, not a service schedule or instructions.

# Integration

```text
approved sector profile owner and civilian asset catalog
   ↓
seasonal requirements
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

Report malformed input, inaccessible evidence, incompatible version or units, stale evidence and incomplete coverage distinctly. Omit unqualified result values without fabricating zero, normal condition or success.

# Serialization

Use a versioned representation carrying qualified profile ID, version, effective scope, evidence class and applicability status. Retain source identifiers and units without lossy coercion. Unknown schema majors fail closed; preserve prior published shapes via versioned adapters.

# Testing

File-specific proposed acceptance (NotRun): Two editions describe different seasons and missing review for later edition; retain separately.

See [M122-I](../../../MAINTENANCE-ANALYTICS-AND-INTEGRATION-ACCEPTANCE-122.md#m122-i) (NotRun). Use the case as the shared fixture; add a dedicated success and rejection assertion for this module’s invariant. Snapshot the output before/after rejected input; no mutation or authoritative success may be emitted on rejection.
