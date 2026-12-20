<!-- Maintenance failure rate reference contract; planned design only, no implementation claimed. -->

# Ownership

This file owns failure rate reference in the Maintenance `reliability` namespace. It is the implementation contract for planned `src/reliability/failure_rate_reference.rs` at repository pin `2187ba166dcc30a77bdfd54f24547caff9a3f0cb`, not a runtime capability.

# Does not own

This file does not own statistical engine, operating permission or release authority. It does not change the baseline adapter, consumer or stored records; no live dispatch, equipment or vehicle control, hazardous procedures or financial effect.

# Invariants

Carry numerator, exposure and unit with owner estimate; reject denominator zero without losing observed events. Scope every result to authorized tenant, Book and equipment where applicable; preserve the distinction between observed, proposed and qualified owner evidence.

# Integration

~~~text
reviewed failure and operating episodes
   ↓
Maintenance failure rate reference contract
   ↓
reliability estimate reader
~~~

# Scalability

No semantic limit is imposed on valid records. Use seek pagination or a bounded per-call batch budget; continuation stays on the same authorized snapshot and does not convert partial results to complete ones.

# Determinism

Pin editions and the as-of cutoff explicitly; canonicalize by cohort, episode ID and dated source sequence rather than arrival order. Conflicting versions require explicit selection or rejection.

# Resource safety

Use safe Rust, checked arithmetic and caller-driven budgets; do not hold a store lock across external calls. Redact or omit unrelated evidence before crossing scopes. Cancellation after dispatch leaves an unresolved outcome until reconciled.

# Errors

Report malformed input, inaccessible evidence, incompatible version or units, stale evidence and incomplete coverage distinctly. Omit unqualified result values without fabricating zero, normal condition or success.

# Serialization

Use a versioned representation carrying equipment/configuration ID, episode ID, exposure unit, evidence cutoff, estimate state. Retain source identifiers and units without lossy coercion. Unknown schema majors fail closed; preserve prior published shapes via versioned adapters.

# Testing

**Proposed; NotRun.** **Exposure and censoring.** Start with three eligible units: one failed after 100 h, one withdrawn at 80 h, and one observed for 120 h without failure. Preserve all 300 evidenced hours for the specified simple exposure cohort, exactly one observed failure, and distinct censoring reasons; a repeated report for the same episode adds neither failure nor exposure. Reject a cycles-based observation in this hour-based cohort rather than convert. Model validation remains a separate owner receipt. Verify the failure rate reference result tracks its own scoped evidence; an unavailable owner result stays unresolved.
