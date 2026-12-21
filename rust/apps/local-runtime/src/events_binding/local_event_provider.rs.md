# Ownership

This file owns the local event provider contract for Local Runtime `events_binding`. The planned target `src/events_binding/local_event_provider.rs` appears in the [pinned master](../../LOCAL-RUNTIME-DESIGN.md) at source line 1393.

# Does not own

This file does not own Book authority, domain effects, Accounting recognition, posting, cryptographic primitives or arbitrary remote execution.

# Invariants

Document capture, publication, delivery and ledger commit remain independent; local service may offer a draft without creating a posting or external notification. For local event provider, carry events binding data with immutable identity, effective scope and version. Evidence from each owner advances only its own outcome.

The provider observation catalogue distinguishes a known empty collection from unobserved history.

# Integration

```text
approved evidence projection and qualified local source
   ↓
local event provider
   ↓
scoped handoff and presentation
```

Preserve original scoped source and exact evidence; observed, staged, reviewed, restored or applied, and independently posted are distinct.

# Scalability

No semantic limit is imposed on eligible local event provider work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `ProjectionDenied`, `DeliveryUnverified`, `ReviewRequired`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `source_revision`, `projection_ref`, `recipient_scope`, `delivery_status`, `effect_ref`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): An empty complete history and an unavailable history return zero and unknown respectively.

Apply [L05](../../LOCAL-RUNTIME-ACCEPTANCE-176.md#l05) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
