<!-- Src Intercompany interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `consolidation_reference.rs`, `fulfilment_evidence.rs`, `intercompany_sale.rs`, `purchasing_entity_reference.rs`, `reciprocal_agreement_reference.rs`, `reciprocal_order_reference.rs`, `reconciliation.rs`, `related_party_reference.rs`, `selling_entity_reference.rs`, `transfer_price_reference.rs`. The pinned owner design declares `src/intercompany/mod.rs` at line 1587.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Export stable approved interfaces for `consolidation_reference.rs`, `fulfilment_evidence.rs`, `intercompany_sale.rs`, `purchasing_entity_reference.rs`, `reciprocal_agreement_reference.rs`, `reciprocal_order_reference.rs`, `reconciliation.rs`, `related_party_reference.rs`, `selling_entity_reference.rs`, `transfer_price_reference.rs`. Module registration must neither create records nor choose defaults for missing authorities. Treat requested, planned, owner-accepted and evidenced actual outcomes as distinct. Every match and write stays within authorized tenant, Book and operator scope. Verify the declared composition of these previously qualified child contracts: `consolidation_reference.rs`, `fulfilment_evidence.rs`, `intercompany_sale.rs`, `purchasing_entity_reference.rs`, `reciprocal_agreement_reference.rs`, `reciprocal_order_reference.rs`, `reconciliation.rs`, `related_party_reference.rs`, `selling_entity_reference.rs`, `transfer_price_reference.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
independently qualified seller/buyer Books and owner records
   ↓
Src Intercompany interface composition
   ↓
pairing and consolidation evidence readers
~~~

# Scalability

No semantic limit is imposed on valid Sales records. Page or stream at a pinned snapshot within caller policy budgets; incomplete results carry continuation or explicit coverage.

# Determinism

Pin input revisions and effective instants; order by seller/receiver scope and matched result revision. Do not use runtime wall-clock order as a business revision. Preserve historical editions after correction.

# Resource safety

Use safe Rust and checked arithmetic. Bound temporary buffers and locks; never hold a write lock through external work. Cancel at durable boundaries, and reconcile already-dispatched requests by original scoped ID.

# Errors

Distinguish InvalidInput, ScopeDenied, StaleRevision, Conflict, Unsupported and OutcomeUnknown. Surface qualified rejections separately from absent evidence or disconnected providers; report no confirmed effect until its owner receipt is known.

# Serialization

Use versioned serialization for party/Book refs, reciprocal line, currency/quantity and result state. Carry exact quantities and explicit units, UTC instants with origin timezone where relevant, and stable IDs without lossy normalization. Preserve unknown separately from zero and absent.

# Testing

**Proposed; NotRun.** Intercompany and nonmonetary scope. Create separate reciprocal sale and purchase evidence of the same nominal amount but in incompatible currencies; reconcile no payable or settlement until qualified matching exists. Represent USD cash and measured commodity consideration separately; a valuation alone proves neither transfer nor recognition. For this module, compare closure over `consolidation_reference.rs`, `fulfilment_evidence.rs`, `intercompany_sale.rs`, `purchasing_entity_reference.rs`, `reciprocal_agreement_reference.rs`, `reciprocal_order_reference.rs`, `reconciliation.rs`, `related_party_reference.rs`, `selling_entity_reference.rs`, `transfer_price_reference.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.
