<!-- Tax Assessment Reference; planned design only, no implementation claimed. -->

# Ownership

This file owns the `tax assessment reference` boundary for Departmental `transfer_pricing`. The pinned owner design declares `src/transfer_pricing/tax_assessment_reference.rs` at line 1641.

# Does not own

This file does not own external owner records, Book membership, accounting recognition, cash custody or transfer, or Ledger posting. Preserve existing Accounting departmental APIs as compatibility surfaces, not as proof of qualified authority or financial outcome.

# Invariants

Keep only Taxation/Regulatory-owned evidence and status; no independent tax conclusion. Scope every state or reference to the authoritative organization and, where applicable, Book and tenant. Disallow mutations unless the exact expected revision, applicable authority and prerequisite evidence match.

# Integration

~~~text
Pricing policy and approved observations
   ↓
Tax Assessment Reference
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

**Proposed; NotRun.** Charging, costing and finance (NotRun). At approved USD2.50 per accepted unit for C, the supported draft amount is USD15.00; no receipt means not posted. Legacy approved bill with a proposed entry remains a legacy response, not Ledger confirmation. For a USD90.00 pool, certified headcounts 2:1 yield Costing USD60.00/USD30.00; an equal-share USD45/USD45 legacy response stays compatible but does not qualify as headcount allocation. A per-line Costing record without final pool outcome remains incomplete. In the tax assessment reference projection verify: Keep only Taxation/Regulatory-owned evidence and status; no independent tax conclusion. No owner state changes when inspecting the result.
