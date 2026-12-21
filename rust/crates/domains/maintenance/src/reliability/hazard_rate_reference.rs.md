# Ownership

This file owns hazard rate reference in the Maintenance `reliability` namespace. It is the implementation contract for planned `src/reliability/hazard_rate_reference.rs` at repository pin `2187ba166dcc30a77bdfd54f24547caff9a3f0cb`, not a runtime capability.

Exact repository placement verified against pinned master line 950; planned design only, not implementation evidence.

# Does not own

This file does not own statistical engine, operating permission or release authority. It does not change the baseline adapter, consumer or stored records.

# Invariants

Link conditional risk model and age interval; do not compare with unconditional rate without basis match. Scope every result to authorized tenant, Book and equipment where applicable; preserve the distinction between observed, proposed and qualified owner evidence.

Reconciliation rule: Compare only qualified hazard references with compatible interval and model basis.

# Integration

```text
reviewed failure and operating episodes
   ↓
hazard rate reference
   ↓
reliability estimate reader
```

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

File-specific proposed acceptance (NotRun): A conditional age-interval rate and unconditional average rate carry same number; report incomparable.

See [M122-A](../../MAINTENANCE-ANALYTICS-AND-INTEGRATION-ACCEPTANCE-122.md#m122-a) (NotRun). Use the case as the shared fixture; add a dedicated success and rejection assertion for this module’s invariant. Snapshot the output before/after rejected input; no mutation or authoritative success may be emitted on rejection.
