<!-- Transport document extraction binding contract; planned design only, no implementation claimed. -->

# Ownership

This file owns document extraction binding for Transport `portability/import`. Planned Rust target: `src/portability/import/document_extraction_binding.rs`. This is a design contract, not an existing callable interface.

# Does not own

This file does not own Book or tenancy membership, legal qualification, funds custody, accounting recognition, ledger posting, or the mutable records maintained by an external owner; no live dispatch, equipment or vehicle control, hazardous procedures or financial effect.

# Invariants

Keep extracted fields separate from reviewed source mapping; low-confidence input cannot activate.

# Integration

~~~text
authorized exporter/importer and valid snapshot owners
   ↓
Transport document extraction binding contract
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

**Proposed; NotRun.** **Restore and private publication.** Stage source with matching row counts but mismatched custody and participant references. Block activation until resolved. A separately approved export uses a frozen watermark and only authorized fields; revoke the recipient before resumption and deny further output without exposing rows. Verify the document extraction binding result tracks its own scoped evidence; an unavailable owner result stays unresolved.
