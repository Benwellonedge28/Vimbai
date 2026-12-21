<!-- Src Transfer Pricing module boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns composition of the named transfer pricing module interfaces, including `approval_evidence.rs`, `comparable_transaction_reference.rs`, `cost_based_reference.rs`, `dual_pricing_reference.rs`, `internal_service_reference.rs`, `jurisdiction_reference.rs`, `market_based_reference.rs`, `negotiated_price_reference.rs`, `reconciliation.rs`, `standard_cost_reference.rs`, `tax_assessment_reference.rs`, `transfer_context.rs`, `transfer_policy_reference.rs`. The pinned owner design declares `src/transfer_pricing/mod.rs` at line 1630.

# Does not own

This file does not own another crate’s authority, runtime effects from module import, or implementation of its child modules.

# Invariants

Compose and expose the designated family contracts without reinterpreting owner outcomes. Immediate siblings in scope: `approval_evidence`, `comparable_transaction_reference`, `cost_based_reference`, `dual_pricing_reference`, `internal_service_reference`, `jurisdiction_reference`, `market_based_reference`, `negotiated_price_reference`, `reconciliation`, `standard_cost_reference`, `tax_assessment_reference`, `transfer_context`, `transfer_policy_reference`. Require callers to use the individual contract for state transitions; module initialization produces no domain effect. Scope every state or reference to the authoritative organization and, where applicable, Book and tenant. Disallow mutations unless the exact expected revision, applicable authority and prerequisite evidence match. Expose each previously verified child interface only in its declared role: `approval_evidence.rs`, `comparable_transaction_reference.rs`, `cost_based_reference.rs`, `dual_pricing_reference.rs`, `internal_service_reference.rs`, `jurisdiction_reference.rs`, `market_based_reference.rs`, `negotiated_price_reference.rs`, `reconciliation.rs`, `standard_cost_reference.rs`, `tax_assessment_reference.rs`, `transfer_context.rs`, `transfer_policy_reference.rs`. Importing the group dispatches no work.

# Integration

~~~text
Pricing policy and approved observations
   ↓
Src Transfer Pricing module boundary
   ↓
Accounting and independent approval
~~~

# Scalability

No semantic limit is imposed on valid transfer pricing records. Read by scoped index and pinned snapshot; apply execution budgets and return explicit continuation or unavailable coverage rather than partial silent success.

# Determinism

Pin the declared input editions, effective instant and cutoff. Order by Book, currency, applicable period, financial source identity. Compare canonical values, not display labels or wall-clock arrival. Keep effective history when later corrections arrive.

# Resource safety

Use safe Rust. Scope buffers to bounded pages and avoid write locks across owner calls. Use checked exact arithmetic where quantities apply, and release uncommitted resources on cancellation; reconcile dispatched effects before retrying.

# Errors

Separate InvalidInput, ScopeDenied, StaleRevision, Conflict, EvidenceMissing and OutcomeUnknown. Report definitive rejection separately from unresolved downstream state; never coerce ambiguity to completion or zero. Rejected transitions leave prior committed state unchanged.

# Serialization

Versioned boundary fields: `basis_ref`, `price`, `unit`, `currency`, `period`, `approval_ref`. Keep stable scoped identifiers, explicit units and exact values without binary float conversion. For external dates retain governing zone/calendar where applicable. Unrecognized required evidence or enum revisions must not activate state.

# Testing

**Proposed; NotRun.** Charging, costing and finance (NotRun). At approved USD2.50 per accepted unit for C, the supported draft amount is USD15.00; no receipt means not posted. Legacy approved bill with a proposed entry remains a legacy response, not Ledger confirmation. For a USD90.00 pool, certified headcounts 2:1 yield Costing USD60.00/USD30.00; an equal-share USD45/USD45 legacy response stays compatible but does not qualify as headcount allocation. A per-line Costing record without final pool outcome remains incomplete. In a synthetic composition fixture, import each previously qualified child (`approval_evidence.rs`, `comparable_transaction_reference.rs`, `cost_based_reference.rs`, `dual_pricing_reference.rs`, `internal_service_reference.rs`, `jurisdiction_reference.rs`, `market_based_reference.rs`, `negotiated_price_reference.rs`, `reconciliation.rs`, `standard_cost_reference.rs`, `tax_assessment_reference.rs`, `transfer_context.rs`, `transfer_policy_reference.rs`) from the owner module and compare its typed scope with the declared evidence. A child missing or from an incompatible scope must not silently reappear via a sibling export. Observe no service calls or owner writes when importing this module.
