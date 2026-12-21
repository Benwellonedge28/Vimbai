<!-- Purchases appropriation reference contract; planned design only, no implementation claimed. -->

# Ownership

This file owns appropriation reference for Purchases `budgeting_integration`. Planned Rust target: `src/budgeting_integration/appropriation_reference.rs`. This is a design contract, not an existing callable interface.

# Does not own

This file does not own Book or tenancy membership, legal qualification, funds custody, accounting recognition, ledger posting, or the mutable records maintained by an external owner; no live external communications, procurement execution, transfer of funds, physical controls or stock/financial effects.

# Invariants

Read approved period/authority reference and exact amount, never infer entitlement from association

# Integration

~~~text
approved budget and commitment authorities
   ↓
Purchases appropriation reference contract
   ↓
purchase eligibility and reconciliation
~~~

# Scalability

No semantic limit is imposed on valid Purchases records. Page or stream at a pinned snapshot within caller policy budgets; incomplete results carry continuation or explicit coverage

# Determinism

Pin input revisions and effective instants; order by commitment identity and authoritative version. Do not use runtime wall-clock order as a business revision. Preserve historical editions after correction

# Resource safety

Use safe Rust and checked arithmetic. Bound temporary buffers and locks; never hold a write lock through external work. Cancel at durable boundaries, and reconcile already-dispatched requests by original scoped ID

# Errors

Distinguish InvalidInput, ScopeDenied, StaleRevision, Conflict, Unsupported and OutcomeUnknown. Surface qualified rejections separately from absent evidence or disconnected providers; report no confirmed effect until its owner receipt is known

# Serialization

Use versioned serialization for approved envelope, period, currency and independent status receipts. Carry exact quantities and explicit units, UTC instants with origin timezone where relevant, and stable IDs without lossy normalization. Preserve unknown separately from zero and absent

# Testing

**Proposed; NotRun.** Rev176 named scenario (NotRun): Budget headroom after interrupted release. Budget owner reserved USD 50. Request USD 20 release then drop response. Keep headroom unresolved until qualified original cancellation/release is found; if it committed, release exactly once. Receipt or estimate from Purchase cannot approve spare budget. Check the archived appropriation reference invariant at this exact owner boundary. Assert that missing or incompatible proof does not qualify a new dependent effect
