<!-- Condition Evidence evidence boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns condition evidence in the Maintenance `telemetry/environmental` namespace. It is the implementation contract for planned `src/telemetry/environmental/condition_evidence.rs` at repository pin `2187ba166dcc30a77bdfd54f24547caff9a3f0cb`, not a runtime capability. The pinned owner design declares `src/telemetry/environmental/condition_evidence.rs` at line 827.

# Does not own

This file does not own equipment control, instrument configuration or diagnosis. It does not change the baseline adapter, consumer or stored records.

# Invariants

Bind ambient observation location and collection window to asset context; no implication of direct equipment measurement. Scope every result to authorized tenant, Book and equipment where applicable; preserve the distinction between observed, proposed and qualified owner evidence.

# Integration

~~~text
approved read-only civilian equipment evidence source
   ↓
Condition Evidence evidence boundary
   ↓
condition-evidence review
~~~

# Scalability

No semantic limit is imposed on valid records. Use seek pagination or a bounded per-call batch budget; continuation stays on the same authorized snapshot and does not convert partial results to complete ones.

# Determinism

Pin editions and the as-of cutoff explicitly; canonicalize by observation window, source sequence and stable ID rather than arrival order. Conflicting versions require explicit selection or rejection.

# Resource safety

Use safe Rust, checked arithmetic and caller-driven budgets; do not hold a store lock across external calls. Redact or omit unrelated evidence before crossing scopes. Cancellation after dispatch leaves an unresolved outcome until reconciled.

# Errors

Report malformed input, inaccessible evidence, incompatible version or units, stale evidence and incomplete coverage distinctly. Omit unqualified result values without fabricating zero, normal condition or success.

# Serialization

Use a versioned representation carrying sensor installation ID, signal ID, observed/received time, unit, sequence and quality. Retain source identifiers and units without lossy coercion. Unknown schema majors fail closed; preserve prior published shapes via versioned adapters.

# Testing

**Proposed; NotRun.** **Evidence does not confirm a fault.** Replay a duplicated indication and a late correction for an ordinary equipment observation; preserve one accepted observation identity, both revisions, and pending findings when calibration epoch differs. A plausible match, anomaly or missing sample cannot confirm a fault or release equipment; accept a later separately scoped qualified finding without overwriting original evidence. At the condition evidence boundary, make the original observation incomplete while retaining the prior qualified record. Verify: Scope every result to authorized tenant, Book and equipment where applicable; preserve the distinction between observed, proposed and qualified owner evidence. Compare source result, not an inferred write.
