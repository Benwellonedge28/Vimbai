<!-- Src Federation interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `carrier_handover.rs`, `cross_operator_custody.rs`, `disclosure_validation.rs`, `federated_operator_reference.rs`, `federated_service_reference.rs`, `federation_verification.rs`, `inter_operator_agreement_reference.rs`, `interline_reservation_binding.rs`, `settlement_reference.rs`, `shared_journey_reference.rs`, `shared_ticket_reference.rs`. The pinned owner design declares `src/federation/mod.rs` at line 2731.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Export stable approved interfaces for `carrier_handover.rs`, `cross_operator_custody.rs`, `disclosure_validation.rs`, `federated_operator_reference.rs`, `federated_service_reference.rs`, `federation_verification.rs`, `inter_operator_agreement_reference.rs`, `interline_reservation_binding.rs`, `settlement_reference.rs`, `shared_journey_reference.rs`, `shared_ticket_reference.rs`. Module registration must neither create records nor choose defaults for missing authorities. Treat requested, planned, owner-accepted and evidenced actual outcomes as distinct. Every match and write stays within authorized tenant, Book and operator scope. Verify the declared composition of these previously qualified child contracts: `carrier_handover.rs`, `cross_operator_custody.rs`, `disclosure_validation.rs`, `federated_operator_reference.rs`, `federated_service_reference.rs`, `federation_verification.rs`, `inter_operator_agreement_reference.rs`, `interline_reservation_binding.rs`, `settlement_reference.rs`, `shared_journey_reference.rs`, `shared_ticket_reference.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
qualified operator agreements and partner receipts
   ↓
Src Federation interface composition
   ↓
inter-operator reconciliation
~~~

# Scalability

No semantic limit is imposed on valid Transport records. Page or stream at a pinned snapshot within caller policy budgets; incomplete results carry continuation or explicit coverage.

# Determinism

Pin input revisions and effective instants; order by operation identity and owner response revision. Do not use runtime wall-clock order as a business revision. Preserve historical editions after correction.

# Resource safety

Use safe Rust and checked arithmetic. Bound temporary buffers and locks; never hold a write lock through external work. Cancel at durable boundaries, and reconcile already-dispatched requests by original scoped ID.

# Errors

Distinguish InvalidInput, ScopeDenied, StaleRevision, Conflict, Unsupported and OutcomeUnknown. Surface qualified rejections separately from absent evidence or disconnected providers; report no confirmed effect until its owner receipt is known.

# Serialization

Use versioned serialization for foreign namespace, agreement edition, permission and accepted portions. Carry exact quantities and explicit units, UTC instants with origin timezone where relevant, and stable IDs without lossy normalization. Preserve unknown separately from zero and absent.

# Testing

**Proposed; NotRun.** Partial cross-operator result. Release offer for eight cargo units: remote carrier accepts six, rejects one and provides no outcome for one. Preserve prior current custody for the two unaccepted units. Do not treat an integration acknowledgment or commercial settlement status as custody authority. For this module, compare closure over `carrier_handover.rs`, `cross_operator_custody.rs`, `disclosure_validation.rs`, `federated_operator_reference.rs`, `federated_service_reference.rs`, `federation_verification.rs`, `inter_operator_agreement_reference.rs`, `interline_reservation_binding.rs`, `settlement_reference.rs`, `shared_journey_reference.rs`, `shared_ticket_reference.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.
