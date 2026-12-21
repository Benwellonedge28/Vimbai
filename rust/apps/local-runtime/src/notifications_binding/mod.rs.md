# Ownership

This file owns the notifications binding module surface contract for Local Runtime `notifications_binding`. The planned target `src/notifications_binding/mod.rs` appears in the [pinned master](../../LOCAL-RUNTIME-DESIGN.md) at source line 1409.

Exact owning design pin: [rust/apps/local-runtime/LOCAL-RUNTIME-DESIGN.md:1409](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/apps/local-runtime/LOCAL-RUNTIME-DESIGN.md#L1409).

# Does not own

This file does not own Book authority, domain effects, Accounting recognition, posting, cryptographic primitives or arbitrary remote execution.

# Invariants

Document capture, publication, delivery and ledger commit remain independent; local service may offer a draft without creating a posting or external notification. Expose the mapped local interfaces: `availability.rs`, `configuration.rs`, `local_notification_binding.rs`, `permission_binding.rs`, `platform_delivery_binding.rs`, `privacy_binding.rs`. Loading a module does not activate permissions or change durable state.

**File-specific invariant:** Expose availability, configuration, local_notification_binding, permission_binding, platform_delivery_binding and privacy_binding descriptors only; no catalogue entry implies draft publication or delivery. Direct owner-local child contracts: `availability.rs.md`, `configuration.rs.md`, `local_notification_binding.rs.md`, `permission_binding.rs.md`, `platform_delivery_binding.rs.md`, `privacy_binding.rs.md`.

# Integration

```text
approved evidence projection and qualified local source
   ↓
notifications binding module surface
   ↓
scoped handoff and presentation
```

Preserve original scoped source and exact evidence; observed, staged, reviewed, restored or applied, and independently posted are distinct.

# Scalability

No semantic limit is imposed on eligible notifications binding module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `ProjectionDenied`, `DeliveryUnverified`, `ReviewRequired`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `source_revision`, `projection_ref`, `recipient_scope`, `delivery_status`, `effect_ref`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

Apply [L05](../../LOCAL-RUNTIME-ACCEPTANCE-176.md#l05) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.

**File-specific proposed acceptance (NotRun):** Inspect six inert notification descriptors with local draft observation Saved and independent owner delivery Unknown. Retain six entries and both statuses without notifying anyone.

Original acceptance trace: `rust/apps/local-runtime/LOCAL-RUNTIME-ACCEPTANCE-176.md#l05`. This is design qualification only; execution and owner acceptance remain NotRun.
