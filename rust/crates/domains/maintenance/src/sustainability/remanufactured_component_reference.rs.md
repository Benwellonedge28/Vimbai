<!-- Maintenance remanufactured component reference contract; planned design only, no implementation claimed. -->

# Ownership

This file owns remanufactured component reference in the Maintenance `sustainability` namespace. It is the implementation contract for planned `src/sustainability/remanufactured_component_reference.rs` at repository pin `2187ba166dcc30a77bdfd54f24547caff9a3f0cb`, not a runtime capability.

# Does not own

This file does not own regulatory reporting authority, treatment or disposal certification. It does not change the baseline adapter, consumer or stored records; no live dispatch, equipment or vehicle control, hazardous procedures or financial effect.

# Invariants

Track separately attested remanufacture status and item provenance; no automatic eligibility for installation. Scope every result to authorized tenant, Book and equipment where applicable; preserve the distinction between observed, proposed and qualified owner evidence.

# Integration

~~~text
qualified maintenance quantities and Environmental evidence
   ↓
Maintenance remanufactured component reference contract
   ↓
sustainability projection reader
~~~

# Scalability

No semantic limit is imposed on valid records. Use seek pagination or a bounded per-call batch budget; continuation stays on the same authorized snapshot and does not convert partial results to complete ones.

# Determinism

Pin editions and the as-of cutoff explicitly; canonicalize by period, work ID and source record revision rather than arrival order. Conflicting versions require explicit selection or rejection.

# Resource safety

Use safe Rust, checked arithmetic and caller-driven budgets; do not hold a store lock across external calls. Redact or omit unrelated evidence before crossing scopes. Cancellation after dispatch leaves an unresolved outcome until reconciled.

# Errors

Report malformed input, inaccessible evidence, incompatible version or units, stale evidence and incomplete coverage distinctly. Omit unqualified result values without fabricating zero, normal condition or success.

# Serialization

Use a versioned representation carrying equipment/work revision, quantity and unit, report period and evidence quality. Retain source identifiers and units without lossy coercion. Unknown schema majors fail closed; preserve prior published shapes via versioned adapters.

# Testing

**Proposed; NotRun.** **Measured resource is not a filing.** Record 5 L measured consumption for one work revision, an estimate for another, and one observed waste record. Keep quantity provenance and no linked disposition or filing. Replaying a superseded observation does not add volume; nonmatching units require a qualified conversion or explicit unresolved outcome. Verify the remanufactured component reference result tracks its own scoped evidence; an unavailable owner result stays unresolved.
