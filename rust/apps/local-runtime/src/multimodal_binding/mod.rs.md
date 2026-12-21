# Ownership

This file owns the multimodal binding module surface contract for Local Runtime `multimodal_binding`. The planned target `src/multimodal_binding/mod.rs` appears in the [pinned master](../../LOCAL-RUNTIME-DESIGN.md) at source line 1351.

# Does not own

This file does not own Book authority, domain effects, Accounting recognition, posting, cryptographic primitives or arbitrary remote execution.

# Invariants

Document capture, publication, delivery and ledger commit remain independent; local service may offer a draft without creating a posting or external notification. Expose the mapped local interfaces: `audio_input.rs`, `availability.rs`, `camera_input.rs`, `configuration.rs`, `file_input.rs`, `image_input.rs`, `local_processing_binding.rs`, `model_availability.rs`, `resource_policy_binding.rs`, `review_binding.rs`, `streaming_input.rs`. Loading a module does not activate permissions or change durable state.

The facade preserves source capture and review status for each draft rather than treating processing as acceptance.

# Integration

```text
approved evidence projection and qualified local source
   ↓
multimodal binding module surface
   ↓
scoped handoff and presentation
```

Preserve original scoped source and exact evidence; observed, staged, reviewed, restored or applied, and independently posted are distinct.

# Scalability

No semantic limit is imposed on eligible multimodal binding module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `ProjectionDenied`, `DeliveryUnverified`, `ReviewRequired`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `source_revision`, `projection_ref`, `recipient_scope`, `delivery_status`, `effect_ref`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Fixture receipt image I and transcript T produce one draft D pending review; summary shows both sources and pending D, zero accepted editions.

Apply [L05](../../LOCAL-RUNTIME-ACCEPTANCE-176.md#l05) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
