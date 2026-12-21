<!-- Src Persistence interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `acceptance_repository.rs`, `agreement_repository.rs`, `basket_repository.rs`, `contracts.rs`, `customer_relationship_repository.rs`, `dispute_repository.rs`, `enquiry_repository.rs`, `evidence_repository.rs`, `fulfilment_repository.rs`, `offer_repository.rs`, `operation_repository.rs`, `opportunity_repository.rs`, `order_repository.rs`, `quotation_repository.rs`, `return_repository.rs`, `transaction_contract.rs`. The pinned owner design declares `src/persistence/mod.rs` at line 2268.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Export stable approved interfaces for `acceptance_repository.rs`, `agreement_repository.rs`, `basket_repository.rs`, `contracts.rs`, `customer_relationship_repository.rs`, `dispute_repository.rs`, `enquiry_repository.rs`, `evidence_repository.rs`, `fulfilment_repository.rs`, `offer_repository.rs`, `operation_repository.rs`, `opportunity_repository.rs`, `order_repository.rs`, `quotation_repository.rs`, `return_repository.rs`, `transaction_contract.rs`. Module registration must neither create records nor choose defaults for missing authorities. Treat requested, planned, owner-accepted and evidenced actual outcomes as distinct. Every match and write stays within authorized tenant, Book and operator scope. Verify the declared composition of these previously qualified child contracts: `acceptance_repository.rs`, `agreement_repository.rs`, `basket_repository.rs`, `contracts.rs`, `customer_relationship_repository.rs`, `dispute_repository.rs`, `enquiry_repository.rs`, `evidence_repository.rs`, `fulfilment_repository.rs`, `offer_repository.rs`, `operation_repository.rs`, `opportunity_repository.rs`, `order_repository.rs`, `quotation_repository.rs`, `return_repository.rs`, `transaction_contract.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
qualified storage capabilities and scoped Sales commands
   ↓
Src Persistence interface composition
   ↓
Sales write/read and recovery owners
~~~

# Scalability

No semantic limit is imposed on valid Sales records. Page or stream at a pinned snapshot within caller policy budgets; incomplete results carry continuation or explicit coverage.

# Determinism

Pin input revisions and effective instants; order by authoritative committed revision and operation ID. Do not use runtime wall-clock order as a business revision. Preserve historical editions after correction.

# Resource safety

Use safe Rust and checked arithmetic. Bound temporary buffers and locks; never hold a write lock through external work. Cancel at durable boundaries, and reconcile already-dispatched requests by original scoped ID.

# Errors

Distinguish InvalidInput, ScopeDenied, StaleRevision, Conflict, Unsupported and OutcomeUnknown. Surface qualified rejections separately from absent evidence or disconnected providers; report no confirmed effect until its owner receipt is known.

# Serialization

Use versioned serialization for scope, aggregate ID, expected revision, validated effect and receipt. Carry exact quantities and explicit units, UTC instants with origin timezone where relevant, and stable IDs without lossy normalization. Preserve unknown separately from zero and absent.

# Testing

**Proposed; NotRun.** Parallel sale and return guards. Run two accepted return requests against one remaining unit and same base revision. One qualifying owner commits; loser gets conflict, no return or credit. Capture exact idempotent winning receipt and reject payload change under same ID. For this module, compare closure over `acceptance_repository.rs`, `agreement_repository.rs`, `basket_repository.rs`, `contracts.rs`, `customer_relationship_repository.rs`, `dispute_repository.rs`, `enquiry_repository.rs`, `evidence_repository.rs`, `fulfilment_repository.rs`, `offer_repository.rs`, `operation_repository.rs`, `opportunity_repository.rs`, `order_repository.rs`, `quotation_repository.rs`, `return_repository.rs`, `transaction_contract.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.
