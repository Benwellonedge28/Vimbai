# Ownership

This file owns the privacy binding contract for Local Runtime `notifications_binding`. The planned target `src/notifications_binding/privacy_binding.rs` appears in the [pinned master](../../LOCAL-RUNTIME-DESIGN.md) at source line 1414.

Exact repository placement verified against [pinned master](../../LOCAL-RUNTIME-DESIGN.md) line 1414 for `rust/apps/local-runtime/src/notifications_binding/privacy_binding.rs`. Planned design only, not implementation evidence.

# Does not own

This file does not own Book authority, domain effects, Accounting recognition, posting, cryptographic primitives or arbitrary remote execution.

# Invariants

Document capture, publication, delivery and ledger commit remain independent; local service may offer a draft without creating a posting or external notification. For privacy binding, respect current verified Book scope and approved owner interface; avoid stale or broader disclosure. Data presence or a local process does not grant access.

Reconciliation rule: The binding descriptor keeps supplied notification presentation classification and local handoff observation independent of publication or delivery evidence.

# Integration

```text
approved evidence projection and qualified local source
   ↓
privacy binding
   ↓
scoped handoff and presentation
```

Preserve original scoped source and exact evidence; observed, staged, reviewed, restored or applied, and independently posted are distinct.

# Scalability

No semantic limit is imposed on eligible privacy binding work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `ProjectionDenied`, `DeliveryUnverified`, `ReviewRequired`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `source_revision`, `projection_ref`, `recipient_scope`, `delivery_status`, `effect_ref`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Supply inert notification descriptor P with privacy classification ReferenceOnly and local observation Draft, and another with delivery observation Unknown; metadata view preserves both independent states without any send.

Case trace: [l05](../../LOCAL-RUNTIME-ACCEPTANCE-176.md#l05).

Apply [L05](../../LOCAL-RUNTIME-ACCEPTANCE-176.md#l05) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
