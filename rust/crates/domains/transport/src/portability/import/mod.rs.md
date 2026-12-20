<!-- Src Portability Import interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `document_extraction_binding.rs`, `fleet_import.rs`, `identity_resolution_binding.rs`, `import_checkpoint.rs`, `import_manifest.rs`, `import_receipt.rs`, `import_request.rs`, `route_import.rs`, `schedule_import.rs`, `shipment_import.rs`, `staged_validation.rs`, `telemetry_import.rs`, `trip_import.rs`. The pinned owner design declares `src/portability/import/mod.rs` at line 2927.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Export stable approved interfaces for `document_extraction_binding.rs`, `fleet_import.rs`, `identity_resolution_binding.rs`, `import_checkpoint.rs`, `import_manifest.rs`, `import_receipt.rs`, `import_request.rs`, `route_import.rs`, `schedule_import.rs`, `shipment_import.rs`, `staged_validation.rs`, `telemetry_import.rs`, `trip_import.rs`. Module registration must neither create records nor choose defaults for missing authorities. Treat requested, planned, owner-accepted and evidenced actual outcomes as distinct. Every match and write stays within authorized tenant, Book and operator scope. Verify the declared composition of these previously qualified child contracts: `document_extraction_binding.rs`, `fleet_import.rs`, `identity_resolution_binding.rs`, `import_checkpoint.rs`, `import_manifest.rs`, `import_receipt.rs`, `import_request.rs`, `route_import.rs`, `schedule_import.rs`, `shipment_import.rs`, `staged_validation.rs`, `telemetry_import.rs`, `trip_import.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
authorized exporter/importer and valid snapshot owners
   ↓
Src Portability Import interface composition
   ↓
authorized target, migration and export reviewers
~~~

# Scalability

No semantic limit is imposed on valid Transport records. Page or stream at a pinned snapshot within caller policy budgets; incomplete results carry continuation or explicit coverage.

# Determinism

Pin input revisions and effective instants; order by source manifest, scoped stable ID and disposition revision. Do not use runtime wall-clock order as a business revision. Preserve historical editions after correction.

# Resource safety

Use safe Rust and checked arithmetic. Bound temporary buffers and locks; never hold a write lock through external work. Cancel at durable boundaries, and reconcile already-dispatched requests by original scoped ID.

# Errors

Distinguish InvalidInput, ScopeDenied, StaleRevision, Conflict, Unsupported and OutcomeUnknown. Surface qualified rejections separately from absent evidence or disconnected providers; report no confirmed effect until its owner receipt is known.

# Serialization

Use versioned serialization for operation, schema, Book, checkpoint, digest and qualified disposition. Carry exact quantities and explicit units, UTC instants with origin timezone where relevant, and stable IDs without lossy normalization. Preserve unknown separately from zero and absent.

# Testing

**Proposed; NotRun.** Restore and private publication. Stage source with matching row counts but mismatched custody and participant references. Block activation until resolved. A separately approved export uses a frozen watermark and only authorized fields; revoke the recipient before resumption and deny further output without exposing rows. For this module, compare closure over `document_extraction_binding.rs`, `fleet_import.rs`, `identity_resolution_binding.rs`, `import_checkpoint.rs`, `import_manifest.rs`, `import_receipt.rs`, `import_request.rs`, `route_import.rs`, `schedule_import.rs`, `shipment_import.rs`, `staged_validation.rs`, `telemetry_import.rs`, `trip_import.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.
