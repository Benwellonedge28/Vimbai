<!-- Consignment interface boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns the scoped consignment public surface, including consigned_resource_reference.rs, consignee_reference.rs, consignment_agreement_reference.rs, consignment_sale.rs, consignor_reference.rs, ownership_transfer_reference.rs, reconciliation.rs, return_reference.rs, sale_confirmation.rs, settlement_reference.rs. The pinned owner design declares `src/consignment/mod.rs` at line 1452.

# Does not own

This file does not own Book or tenancy membership, legal qualification, funds custody, accounting recognition, ledger posting, or the mutable records maintained by an external owner.

# Invariants

Export stable approved interfaces for `consigned_resource_reference.rs`, `consignee_reference.rs`, `consignment_agreement_reference.rs`, `consignment_sale.rs`, `consignor_reference.rs`, `ownership_transfer_reference.rs`, `reconciliation.rs`, `return_reference.rs`, `sale_confirmation.rs`, `settlement_reference.rs`, `unsold_resource_reference.rs`. Module registration must neither create records nor choose defaults for missing authorities. Treat requested, planned, owner-accepted and evidenced actual outcomes as distinct. Every match and write stays within authorized tenant, Book and operator scope.

# Integration

~~~text
qualified title/possession records and commercial agreement
   ↓
Consignment interface boundary
   ↓
consignment store and evidence readers
~~~

# Scalability

No semantic limit is imposed on valid Sales records. Page or stream at a pinned snapshot within caller policy budgets; incomplete results carry continuation or explicit coverage.

# Determinism

Pin input revisions and effective instants; order by consignment line, occurrence and accepted authority version. Do not use runtime wall-clock order as a business revision. Preserve historical editions after correction.

# Resource safety

Use safe Rust and checked arithmetic. Bound temporary buffers and locks; never hold a write lock through external work. Cancel at durable boundaries, and reconcile already-dispatched requests by original scoped ID.

# Errors

Distinguish InvalidInput, ScopeDenied, StaleRevision, Conflict, Unsupported and OutcomeUnknown. Surface qualified rejections separately from absent evidence or disconnected providers; report no confirmed effect until its owner receipt is known.

# Serialization

Use versioned serialization for item/lot, parties, exact units, acceptance, ownership and settlement refs. Carry exact quantities and explicit units, UTC instants with origin timezone where relevant, and stable IDs without lossy normalization. Preserve unknown separately from zero and absent.

# Testing

**Proposed; NotRun.** Consignment title and commission. Receive ten units in custody without title, sell six and document four still unsold. Only separately qualified title evidence changes title. Commission basis uses approved exact six-unit sale under pinned terms; commission approved, paid and posted outcomes stay separate. For consignment, use the following isolated fixture assertion: Import the named documented public surface for consigned_resource_reference.rs, consignee_reference.rs, consignment_agreement_reference.rs, consignment_sale.rs, consignor_reference.rs, ownership_transfer_reference.rs, reconciliation.rs, return_reference.rs, sale_confirmation.rs, settlement_reference.rs in a synthetic fixture. Observe no owner effects from import. The actual case call returns a typed result under its original scope without substituting missing owner evidence.
