# Ownership

This file owns the correlation module surface contract for Alerts `correlation`. The planned target `src/correlation/mod.rs` appears in the [pinned master](../../ALERTS-DESIGN.md) at source line 1042.

# Does not own

This file does not own event transport, notification delivery, workflow action dispatch, accounting, or financial remediation.

# Invariants

Deduplicate by scope, source and rule edition; rate controls suppress presentation only, not evidence or unresolved state. Resume original operations before updating current state. Expose the mapped local interfaces: `alert_group.rs`, `causal_reference.rs`, `correlation_context.rs`, `correlation_evidence.rs`, `correlation_key.rs`, `correlation_policy.rs`, `correlation_verification.rs`, `group_identity.rs`, `group_lifecycle.rs`, `group_severity.rs`, `group_statistics.rs`, `grouping_policy.rs`, `hierarchical_grouping.rs`, `related_alert.rs`, `related_event.rs`, `related_subject.rs`, `source_grouping.rs`, `subject_grouping.rs`, `temporal_grouping.rs`. Importing does not call a provider, dispatch delivery or apply effects.

Correlated occurrences retain their individual source identities independently of group identifier.

# Integration

```text
scoped fingerprint and durable occurrence history
   ↓
correlation module surface
   ↓
alert continuation and recovery
```

Preserve original scoped source and exact evidence; staged, admitted, transport acknowledged, receiver processed, and independently applied are distinct.

# Scalability

No semantic limit is imposed on eligible correlation module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `DuplicateConflict`, `StaleWriter`, `UnknownOutcome`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `alert_scope`, `occurrence_id`, `dedup_basis`, `original_operation_id`, `checkpoint`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Two observations grouped under C1 remain two records and are not silently replaced by one.

Apply [A03](../../ALERTS-ACCEPTANCE-169.md#a03) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
