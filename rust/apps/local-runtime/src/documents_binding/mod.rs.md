# Ownership

This file owns the documents binding module surface contract for Local Runtime `documents_binding`. The planned target `src/documents_binding/mod.rs` appears in the [pinned master](../../LOCAL-RUNTIME-DESIGN.md) at source line 1331.

Exact owning design pin: [rust/apps/local-runtime/LOCAL-RUNTIME-DESIGN.md:1331](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/apps/local-runtime/LOCAL-RUNTIME-DESIGN.md#L1331).

# Does not own

This file does not own Book authority, domain effects, Accounting recognition, posting, cryptographic primitives or arbitrary remote execution.

# Invariants

Document capture, publication, delivery and ledger commit remain independent; local service may offer a draft without creating a posting or external notification. Expose the mapped local interfaces: `availability.rs`, `document_export.rs`, `document_import.rs`, `document_preview_binding.rs`, `file_selection.rs`, `local_content_binding.rs`, `printing_binding.rs`, `protected_temporary_content.rs`, `service_configuration.rs`. Loading a module does not activate permissions or change durable state.

**File-specific invariant:** Expose precisely availability, document_export, document_import, document_preview_binding, file_selection, local_content_binding, printing_binding, protected_temporary_content and service_configuration child descriptors. No catalogue entry implies actual data movement. Direct owner-local child contracts: `availability.rs.md`, `document_export.rs.md`, `document_import.rs.md`, `document_preview_binding.rs.md`, `file_selection.rs.md`, `local_content_binding.rs.md`, `printing_binding.rs.md`, `protected_temporary_content.rs.md`, `service_configuration.rs.md`.

# Integration

```text
approved evidence projection and qualified local source
   ↓
documents binding module surface
   ↓
scoped handoff and presentation
```

Preserve original scoped source and exact evidence; observed, staged, reviewed, restored or applied, and independently posted are distinct.

# Scalability

No semantic limit is imposed on eligible documents binding module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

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

**File-specific proposed acceptance (NotRun):** Inspect nine synthetic descriptors with an independently supplied draft observation and export NotRun. Preserve both markers and nine entries without importing, exporting, printing or viewing content.

Original acceptance trace: `rust/apps/local-runtime/LOCAL-RUNTIME-ACCEPTANCE-176.md#l05`. This is design qualification only; execution and owner acceptance remain NotRun.
