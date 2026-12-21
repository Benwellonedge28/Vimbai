# Ownership

This file owns the deduplication module surface contract for Alerts `deduplication`. The planned target `src/deduplication/mod.rs` appears in the [pinned master](../../ALERTS-DESIGN.md) at pinned source line 938.

# Does not own

This file does not own event transport, notification delivery, workflow action dispatch, accounting, or financial remediation.

# Invariants

Deduplicate by scope, source and rule edition; rate controls suppress presentation only, not evidence or unresolved state. Resume original operations before updating current state. Expose the mapped local interfaces: `condition_fingerprint.rs`, `conflicting_duplicate.rs`, `deduplication_key.rs`, `deduplication_policy.rs`, `deduplication_verification.rs`, `deduplication_window.rs`, `duplicate_alert.rs`, `duplicate_occurrence.rs`, `durable_deduplication.rs`, `observation_fingerprint.rs`. Importing does not call a provider, dispatch delivery or apply effects.

Suppress only equivalent causal trigger observations under same scope and rule revision.

# Integration

```text
scoped fingerprint and durable occurrence history
   ↓
deduplication module surface
   ↓
alert continuation and recovery
```

Preserve original scoped source and exact evidence; staged, admitted, transport acknowledged, receiver processed, and independently applied are distinct.

# Scalability

No semantic limit is imposed on eligible deduplication module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `DuplicateConflict`, `StaleWriter`, `UnknownOutcome`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `alert_scope`, `occurrence_id`, `dedup_basis`, `original_operation_id`, `checkpoint`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Two equal balances from different Books produce separate alert observations; replay same original ID produces one.

Original acceptance context: Apply [A03](../../ALERTS-ACCEPTANCE-169.md#a03) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
