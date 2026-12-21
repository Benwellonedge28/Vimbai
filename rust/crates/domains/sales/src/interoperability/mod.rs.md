<!-- Src Interoperability module boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns composition of the named interoperability module interfaces, including `compatibility.rs`, `export_contract.rs`, `external_identifier.rs`, `external_order_reference.rs`, `import_contract.rs`, `mapping_evidence.rs`, `schema_mapping.rs`. The pinned owner design declares `src/interoperability/mod.rs` at line 2652.

# Does not own

This file does not own another crate’s authority, runtime effects from module import, or implementation of its child modules.

# Invariants

Export stable approved interfaces for `compatibility.rs`, `electronic_commerce`, `export_contract.rs`, `external_identifier.rs`, `external_order_reference.rs`, `import_contract.rs`, `legacy`, `mapping_evidence.rs`, `schema_mapping.rs`, `standards`. Module registration must neither create records nor choose defaults for missing authorities. Treat requested, planned, owner-accepted and evidenced actual outcomes as distinct. Every match and write stays within authorized tenant, Book and operator scope. Expose each previously verified child interface only in its declared role: `compatibility.rs`, `export_contract.rs`, `external_identifier.rs`, `external_order_reference.rs`, `import_contract.rs`, `mapping_evidence.rs`, `schema_mapping.rs`. Importing the group dispatches no work.

# Integration

~~~text
approved standardized or legacy data owner
   ↓
Src Interoperability module boundary
   ↓
authorized Sales staging and export
~~~

# Scalability

No semantic limit is imposed on valid Sales records. Page or stream at a pinned snapshot within caller policy budgets; incomplete results carry continuation or explicit coverage.

# Determinism

Pin input revisions and effective instants; order by source namespace, identity and version. Do not use runtime wall-clock order as a business revision. Preserve historical editions after correction.

# Resource safety

Use safe Rust and checked arithmetic. Bound temporary buffers and locks; never hold a write lock through external work. Cancel at durable boundaries, and reconcile already-dispatched requests by original scoped ID.

# Errors

Distinguish InvalidInput, ScopeDenied, StaleRevision, Conflict, Unsupported and OutcomeUnknown. Surface qualified rejections separately from absent evidence or disconnected providers; report no confirmed effect until its owner receipt is known.

# Serialization

Use versioned serialization for authorized external namespace, revision, schema, typed units and outcome. Carry exact quantities and explicit units, UTC instants with origin timezone where relevant, and stable IDs without lossy normalization. Preserve unknown separately from zero and absent.

# Testing

**Proposed; NotRun.** Import relationship collision. Migrate equal aggregate row counts and amounts but swapped original customer/order linkage. Prevent cutover, keep old reads live, preserve original terms/issued invoices and publish only after verified injective mappings and tested rollback. In a synthetic composition fixture, import each previously qualified child (`compatibility.rs`, `export_contract.rs`, `external_identifier.rs`, `external_order_reference.rs`, `import_contract.rs`, `mapping_evidence.rs`, `schema_mapping.rs`) from the owner module and compare its typed scope with the declared evidence. A child missing or from an incompatible scope must not silently reappear via a sibling export. Observe no service calls or owner writes when importing this module.
