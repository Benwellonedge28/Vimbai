<!-- Maintenance expected maintenance cost reference contract; planned design only, no implementation claimed. -->

# Ownership

This file owns expected maintenance cost reference in the Maintenance `actuarial_integration` namespace. It is the implementation contract for planned `src/actuarial_integration/expected_maintenance_cost_reference.rs` at repository pin `2187ba166dcc30a77bdfd54f24547caff9a3f0cb`, not a runtime capability.

# Does not own

This file does not own model implementation, pricing or generic mathematics. It does not change the baseline adapter, consumer or stored records; no live dispatch, equipment or vehicle control, hazardous procedures or financial effect.

# Invariants

Bind forecast amount and currency to frequency/severity result, horizon and uncertainty; never emit an incurred expense. Scope every result to authorized tenant, Book and equipment where applicable; preserve the distinction between observed, proposed and qualified owner evidence.

# Integration

~~~text
qualified population and actuarial owner
   ↓
Maintenance expected maintenance cost reference contract
   ↓
maintenance planning reader
~~~

# Scalability

No semantic limit is imposed on valid records. Use seek pagination or a bounded per-call batch budget; continuation stays on the same authorized snapshot and does not convert partial results to complete ones.

# Determinism

Pin editions and the as-of cutoff explicitly; canonicalize by cohort ID and risk-origin/episode ID rather than arrival order. Conflicting versions require explicit selection or rejection.

# Resource safety

Use safe Rust, checked arithmetic and caller-driven budgets; do not hold a store lock across external calls. Redact or omit unrelated evidence before crossing scopes. Cancellation after dispatch leaves an unresolved outcome until reconciled.

# Errors

Report malformed input, inaccessible evidence, incompatible version or units, stale evidence and incomplete coverage distinctly. Omit unqualified result values without fabricating zero, normal condition or success.

# Serialization

Use a versioned representation carrying cohort ID, exposure basis/unit, model/validation edition, as-of, coverage, result status. Retain source identifiers and units without lossy coercion. Unknown schema majors fail closed; preserve prior published shapes via versioned adapters.

# Testing

**Proposed; NotRun.** **Exposure and censoring.** Start with three eligible units: one failed after 100 h, one withdrawn at 80 h, and one observed for 120 h without failure. Preserve all 300 evidenced hours for the specified simple exposure cohort, exactly one observed failure, and distinct censoring reasons; a repeated report for the same episode adds neither failure nor exposure. Reject a cycles-based observation in this hour-based cohort rather than convert. Model validation remains a separate owner receipt. Verify the expected maintenance cost reference result tracks its own scoped evidence; an unavailable owner result stays unresolved.
