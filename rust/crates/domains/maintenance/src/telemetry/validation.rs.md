# Ownership

This file owns validation in the Maintenance `telemetry` namespace. It is the implementation contract for planned `src/telemetry/validation.rs` at repository pin `2187ba166dcc30a77bdfd54f24547caff9a3f0cb`, not a runtime capability.

Exact repository placement verified against [pinned master](../../MAINTENANCE-DESIGN.md) line 830 for `rust/crates/domains/maintenance/src/telemetry/validation.rs`. Planned design only, not implementation evidence.

# Does not own

This file does not own equipment control, instrument configuration or diagnosis. It does not change the baseline adapter, consumer or stored records.

# Invariants

Check scope, units, quality and time; retain suspect readings for review, not automated action. Scope every result to authorized tenant, Book and equipment where applicable; preserve the distinction between observed, proposed and qualified owner evidence.

Reconciliation rule: Validate only ordinary office-facilities external observation metadata scope, review edition and reference presence, not physical readings or equipment suitability.

# Integration

```text
approved read-only civilian equipment evidence source
   ↓
validation
   ↓
condition-evidence review
```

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

File-specific proposed acceptance (NotRun): A qualified metadata note for office furniture A is accepted and a different asset B note with the same label rejected; neither creates a fault or release.

Case trace: [m122-c](../../MAINTENANCE-ANALYTICS-AND-INTEGRATION-ACCEPTANCE-122.md#m122-c).

See [M122-C](../../MAINTENANCE-ANALYTICS-AND-INTEGRATION-ACCEPTANCE-122.md#m122-c) (NotRun). Use the case as the shared fixture; add a dedicated success and rejection assertion for this module’s invariant. Snapshot the output before/after rejected input; no mutation or authoritative success may be emitted on rejection.
