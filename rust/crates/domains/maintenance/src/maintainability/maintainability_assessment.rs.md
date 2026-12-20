<!-- Maintenance maintainability assessment contract; planned design only, no implementation claimed. -->

# Ownership

This file owns maintainability assessment in the Maintenance `maintainability` namespace. It is the implementation contract for planned `src/maintainability/maintainability_assessment.rs` at repository pin `2187ba166dcc30a77bdfd54f24547caff9a3f0cb`, not a runtime capability.

# Does not own

This file does not own physical procedures, diagnosis or release permission. It does not change the baseline adapter, consumer or stored records; no live dispatch, equipment or vehicle control, hazardous procedures or financial effect.

# Invariants

Bind comparative assessment to equipment configuration, team/resource assumptions and observation windows. Scope every result to authorized tenant, Book and equipment where applicable; preserve the distinction between observed, proposed and qualified owner evidence.

# Integration

~~~text
approved work timeline and declared resource constraints
   ↓
Maintenance maintainability assessment contract
   ↓
maintainability analysis reader
~~~

# Scalability

No semantic limit is imposed on valid records. Use seek pagination or a bounded per-call batch budget; continuation stays on the same authorized snapshot and does not convert partial results to complete ones.

# Determinism

Pin editions and the as-of cutoff explicitly; canonicalize by episode ID, segment basis and normalized bounds rather than arrival order. Conflicting versions require explicit selection or rejection.

# Resource safety

Use safe Rust, checked arithmetic and caller-driven budgets; do not hold a store lock across external calls. Redact or omit unrelated evidence before crossing scopes. Cancellation after dispatch leaves an unresolved outcome until reconciled.

# Errors

Report malformed input, inaccessible evidence, incompatible version or units, stale evidence and incomplete coverage distinctly. Omit unqualified result values without fabricating zero, normal condition or success.

# Serialization

Use a versioned representation carrying equipment/configuration ID, episode ID, duration basis, valid-at and qualification status. Retain source identifiers and units without lossy coercion. Unknown schema majors fail closed; preserve prior published shapes via versioned adapters.

# Testing

**Proposed; NotRun.** **Hands-on repair is not restoration.** Replay timeline evidence where diagnosis consumes 20 min, hands-on repair 40 min and separately recorded waiting 30 min, with no competent release yet. Preserve typed durations; restoration remains open at explicit cutoff. Reject a reversed interval. An approved release later closes restoration from the original qualifying start, not from repair completion. Verify the maintainability assessment result tracks its own scoped evidence; an unavailable owner result stays unresolved.
