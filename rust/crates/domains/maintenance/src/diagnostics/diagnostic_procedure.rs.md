<!-- Maintenance diagnostic procedure contract; planned design only, no implementation claimed. -->

# Ownership

This file owns diagnostic procedure in the Maintenance `diagnostics` namespace. It is the implementation contract for planned `src/diagnostics/diagnostic_procedure.rs` at repository pin `2187ba166dcc30a77bdfd54f24547caff9a3f0cb`, not a runtime capability.

# Does not own

This file does not own physical diagnostic/repair procedures, control or release authority. It does not change the baseline adapter, consumer or stored records; no live dispatch, equipment or vehicle control, hazardous procedures or financial effect.

# Invariants

Reference externally authorized procedure ID and edition only; store no operational directions or settings. Scope every result to authorized tenant, Book and equipment where applicable; preserve the distinction between observed, proposed and qualified owner evidence.

# Integration

~~~text
reviewed civilian equipment evidence and qualified adjudicator
   ↓
Maintenance diagnostic procedure contract
   ↓
maintenance finding register
~~~

# Scalability

No semantic limit is imposed on valid records. Use seek pagination or a bounded per-call batch budget; continuation stays on the same authorized snapshot and does not convert partial results to complete ones.

# Determinism

Pin editions and the as-of cutoff explicitly; canonicalize by finding ID and immutable observation edition rather than arrival order. Conflicting versions require explicit selection or rejection.

# Resource safety

Use safe Rust, checked arithmetic and caller-driven budgets; do not hold a store lock across external calls. Redact or omit unrelated evidence before crossing scopes. Cancellation after dispatch leaves an unresolved outcome until reconciled.

# Errors

Report malformed input, inaccessible evidence, incompatible version or units, stale evidence and incomplete coverage distinctly. Omit unqualified result values without fabricating zero, normal condition or success.

# Serialization

Use a versioned representation carrying request ID, equipment/configuration ID, observation edition, finding state and reviewer reference. Retain source identifiers and units without lossy coercion. Unknown schema majors fail closed; preserve prior published shapes via versioned adapters.

# Testing

**Proposed; NotRun.** **Evidence does not confirm a fault.** Replay a duplicated indication and a late correction for an ordinary equipment observation; preserve one accepted observation identity, both revisions, and pending findings when calibration epoch differs. A plausible match, anomaly or missing sample cannot confirm a fault or release equipment; accept a later separately scoped qualified finding without overwriting original evidence. Verify the diagnostic procedure result tracks its own scoped evidence; an unavailable owner result stays unresolved.
