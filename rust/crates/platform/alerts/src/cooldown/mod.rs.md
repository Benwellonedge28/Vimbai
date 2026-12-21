# Ownership

This file owns the cooldown module surface contract for Alerts `cooldown`. The planned target `src/cooldown/mod.rs` appears in the [pinned master](../../ALERTS-DESIGN.md) at source line 971.

# Does not own

This file does not own event transport, notification delivery, workflow action dispatch, accounting, or financial remediation.

# Invariants

Deduplicate by scope, source and rule edition; rate controls suppress presentation only, not evidence or unresolved state. Resume original operations before updating current state. Expose only the seven mapped direct local interfaces: `cooldown_policy.rs`, `cooldown_scope.rs`, `cooldown_state.rs`, `cooldown_evaluation.rs`, `cooldown_expiration.rs`, `cooldown_override.rs`, `cooldown_recovery.rs`. The separate [hysteresis sibling](../hysteresis/mod.rs.md) independently owns `hysteresis_policy.rs`, `activation_threshold.rs`, `clearance_threshold.rs`, `stability_window.rs`, `flapping_detection.rs`, `sustained_condition.rs`, `hysteresis_evaluation.rs`. All original archived names remain represented in their exact owner scope; hysteresis descriptors are not direct cooldown children. Importing does not call a provider, dispatch delivery or apply effects.

# Integration

```text
scoped fingerprint and durable occurrence history
   ↓
cooldown module surface
   ↓
alert continuation and recovery
```

Preserve original scoped source and exact evidence; staged, admitted, transport acknowledged, receiver processed, and independently applied are distinct.

# Scalability

No semantic limit is imposed on eligible cooldown module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `DuplicateConflict`, `StaleWriter`, `UnknownOutcome`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `alert_scope`, `occurrence_id`, `dedup_basis`, `original_operation_id`, `checkpoint`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Verify exactly seven cooldown direct children and seven independent hysteresis sibling leaves. A synthetic suppressed condition remains unresolved when source history is incomplete; the sibling reference and module import cannot imply clearance or cause delivery or remediation.

Apply [A03](../../ALERTS-ACCEPTANCE-169.md#a03) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
