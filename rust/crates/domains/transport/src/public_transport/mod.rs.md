<!-- Src Public Transport interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `accessibility_requirement.rs`, `concession_contract_reference.rs`, `concession_evidence.rs`, `concession_performance.rs`, `eligible_service_fact.rs`, `operating_right_reference.rs`, `passenger_demand_binding.rs`, `passenger_eligibility_reference.rs`, `public_service_evidence.rs`, `public_service_reference.rs`, `service_coverage.rs`, `service_delivery_evidence.rs`, `service_frequency.rs`, `service_obligation_reference.rs`, `service_performance.rs`, `subsidy_agreement_reference.rs`, `subsidy_claim_input.rs`, `subsidy_reconciliation.rs`. The pinned owner design declares `src/public_transport/mod.rs` at line 1880.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Export stable approved interfaces for `accessibility_requirement.rs`, `concession_contract_reference.rs`, `concession_evidence.rs`, `concession_performance.rs`, `eligible_service_fact.rs`, `operating_right_reference.rs`, `passenger_demand_binding.rs`, `passenger_eligibility_reference.rs`, `public_service_evidence.rs`, `public_service_reference.rs`, `service_coverage.rs`, `service_delivery_evidence.rs`, `service_frequency.rs`, `service_obligation_reference.rs`, `service_performance.rs`, `subsidy_agreement_reference.rs`, `subsidy_claim_input.rs`, `subsidy_reconciliation.rs`. Module registration must neither create records nor choose defaults for missing authorities. Treat requested, planned, owner-accepted and evidenced actual outcomes as distinct. Every match and write stays within authorized tenant, Book and operator scope. Verify the declared composition of these previously qualified child contracts: `accessibility_requirement.rs`, `concession_contract_reference.rs`, `concession_evidence.rs`, `concession_performance.rs`, `eligible_service_fact.rs`, `operating_right_reference.rs`, `passenger_demand_binding.rs`, `passenger_eligibility_reference.rs`, `public_service_evidence.rs`, `public_service_reference.rs`, `service_coverage.rs`, `service_delivery_evidence.rs`, `service_frequency.rs`, `service_obligation_reference.rs`, `service_performance.rs`, `subsidy_agreement_reference.rs`, `subsidy_claim_input.rs`, `subsidy_reconciliation.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
qualified public service and agreement sources
   ↓
Src Public Transport interface composition
   ↓
subsidy/obligation reconciliation readers
~~~

# Scalability

No semantic limit is imposed on valid Transport records. Page or stream at a pinned snapshot within caller policy budgets; incomplete results carry continuation or explicit coverage.

# Determinism

Pin input revisions and effective instants; order by agreement, period, service occurrence and receipt. Do not use runtime wall-clock order as a business revision. Preserve historical editions after correction.

# Resource safety

Use safe Rust and checked arithmetic. Bound temporary buffers and locks; never hold a write lock through external work. Cancel at durable boundaries, and reconcile already-dispatched requests by original scoped ID.

# Errors

Distinguish InvalidInput, ScopeDenied, StaleRevision, Conflict, Unsupported and OutcomeUnknown. Surface qualified rejections separately from absent evidence or disconnected providers; report no confirmed effect until its owner receipt is known.

# Serialization

Use versioned serialization for agreement revision, qualifying facts, period, scope and receipt kind. Carry exact quantities and explicit units, UTC instants with origin timezone where relevant, and stable IDs without lossy normalization. Preserve unknown separately from zero and absent.

# Testing

**Proposed; NotRun.** Subsidy and independent receipts. An agreement permits 10 candidate rides, of which 7 carry qualified service evidence and 5 carry qualified eligibility. If the sets intersect in 4 rides, claim input holds 4, not 5 or 7. A claim acknowledgment contributes no settlement or posted amount. For this module, compare closure over `accessibility_requirement.rs`, `concession_contract_reference.rs`, `concession_evidence.rs`, `concession_performance.rs`, `eligible_service_fact.rs`, `operating_right_reference.rs`, `passenger_demand_binding.rs`, `passenger_eligibility_reference.rs`, `public_service_evidence.rs`, `public_service_reference.rs`, `service_coverage.rs`, `service_delivery_evidence.rs`, `service_frequency.rs`, `service_obligation_reference.rs`, `service_performance.rs`, `subsidy_agreement_reference.rs`, `subsidy_claim_input.rs`, `subsidy_reconciliation.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.
