<!-- Maintenance data centre equipment contract; planned design only, no implementation claimed. -->

# Ownership

This file owns data centre equipment in the Maintenance `sector_profiles/technology` namespace. It is the implementation contract for planned `src/sector_profiles/technology/data_centre_equipment.rs` at repository pin `2187ba166dcc30a77bdfd54f24547caff9a3f0cb`, not a runtime capability.

# Does not own

This file does not own regulatory interpretation, physical procedures or competent authority approval. It does not change the baseline adapter, consumer or stored records; no live dispatch, equipment or vehicle control, hazardous procedures or financial effect.

# Invariants

Associate equipment with room/rack identity and restricted maintenance window; do not infer access. Scope every result to authorized tenant, Book and equipment where applicable; preserve the distinction between observed, proposed and qualified owner evidence.

# Integration

~~~text
approved sector profile owner and civilian asset catalog
   ↓
Maintenance data centre equipment contract
   ↓
maintenance profile selection and review
~~~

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

**Proposed; NotRun.** **Profile edition and Book scope.** Evaluate authorized civilian equipment records under Personal, Household, Community, Hustle, Sole Trader and Company contexts through the same profile resolver. Missing or colliding edition is unresolved; profile selection does not add access, confer release or authorize work. Historical records continue to resolve the pinned edition. Verify the data centre equipment result tracks its own scoped evidence; an unavailable owner result stays unresolved.
