# Ownership

This file owns public facilities in the Maintenance `sector_profiles/infrastructure` namespace. It is the implementation contract for planned `src/sector_profiles/infrastructure/public_facilities.rs` at repository pin `2187ba166dcc30a77bdfd54f24547caff9a3f0cb`, not a runtime capability.


Exact planned placement: [pinned master](../../../MAINTENANCE-DESIGN.md) at source line 2365; this is a design contract, not a source implementation or execution assertion.

# Does not own

This file does not own regulatory interpretation, physical procedures or competent authority approval. It does not change the baseline adapter, consumer or stored records.

# Invariants

Track maintenance scope and access restrictions by facility; publishing status is not public access approval. Scope every result to authorized tenant, Book and equipment where applicable; preserve the distinction between observed, proposed and qualified owner evidence.

Reconciliation rule: For ordinary public-office furniture service records, facility association and authorized publication of non-sensitive summaries do not grant access to private underlying records.

# Integration

```text
approved sector profile owner and civilian asset catalog
   ↓
public facilities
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

File-specific acceptance (NotRun): Public summary names a service count for office chairs; unauthorized reader cannot retrieve individual customer contacts or service attachment IDs.

See [M122-I](../../../MAINTENANCE-ANALYTICS-AND-INTEGRATION-ACCEPTANCE-122.md#m122-i) (NotRun). Use the case as the shared fixture; add a dedicated success and rejection assertion for this module’s invariant. Snapshot the output before/after rejected input; no mutation or authoritative success may be emitted on rejection.
