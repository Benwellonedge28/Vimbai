# Ownership

This file owns strategy selection in the Maintenance `reliability_engineering/rcm` namespace. It is the implementation contract for planned `src/reliability_engineering/rcm/strategy_selection.rs` at repository pin `2187ba166dcc30a77bdfd54f24547caff9a3f0cb`, not a runtime capability.

Exact repository placement verified against [pinned master](../../../MAINTENANCE-DESIGN.md) line 2109 for `rust/crates/domains/maintenance/src/reliability_engineering/rcm/strategy_selection.rs`. Planned design only, not implementation evidence.

# Does not own

This file does not own generic models, physical instructions or approvals to operate. It does not change the baseline adapter, consumer or stored records.

# Invariants

Record reviewed strategy option and rationale without scheduling, field procedures or acceptance claims. Scope every result to authorized tenant, Book and equipment where applicable; preserve the distinction between observed, proposed and qualified owner evidence.

Reconciliation rule: Administrative selection notes for ordinary office servicing record externally reviewed option identity and rationale reference; selection is not execution or schedule mutation.

# Integration

```text
reviewed civilian asset evidence and responsible analyst
   ↓
strategy selection
   ↓
maintenance engineering record reader
```

# Scalability

No semantic limit is imposed on valid records. Use seek pagination or a bounded per-call batch budget; continuation stays on the same authorized snapshot and does not convert partial results to complete ones.

# Determinism

Pin editions and the as-of cutoff explicitly; canonicalize by analysis revision and stable related-object IDs rather than arrival order. Conflicting versions require explicit selection or rejection.

# Resource safety

Use safe Rust, checked arithmetic and caller-driven budgets; do not hold a store lock across external calls. Redact or omit unrelated evidence before crossing scopes. Cancellation after dispatch leaves an unresolved outcome until reconciled.

# Errors

Report malformed input, inaccessible evidence, incompatible version or units, stale evidence and incomplete coverage distinctly. Omit unqualified result values without fabricating zero, normal condition or success.

# Serialization

Use a versioned representation carrying configuration, analysis type and revision, scoped evidence IDs and review state. Retain source identifiers and units without lossy coercion. Unknown schema majors fail closed; preserve prior published shapes via versioned adapters.

# Testing

File-specific proposed acceptance (NotRun): Two candidate document IDs O1 and O2 are recorded. A review accepts O2 only; expect selected reference O2 and scheduling records unchanged.

Case trace: [m122-h](../../../MAINTENANCE-ANALYTICS-AND-INTEGRATION-ACCEPTANCE-122.md#m122-h).

See [M122-H](../../../MAINTENANCE-ANALYTICS-AND-INTEGRATION-ACCEPTANCE-122.md#m122-h) (NotRun). Use the case as the shared fixture; add a dedicated success and rejection assertion for this module’s invariant. Snapshot the output before/after rejected input; no mutation or authoritative success may be emitted on rejection.
