<!-- Sales commercial retention offer contract; planned design only, no implementation claimed. -->

# Ownership

This file owns commercial retention offer for Sales `subscriptions`. Planned Rust target: `src/subscriptions/commercial_retention_offer.rs`. This is a design contract, not an existing callable interface.

# Does not own

This file does not own Book or tenancy membership, legal qualification, funds custody, accounting recognition, ledger posting, or the mutable records maintained by an external owner; no live communications, procurement execution, transfer of funds, physical controls or stock/financial effects.

# Invariants

Track approved proposal and expiry; no unsolicited outreach or auto-renewal

# Integration

~~~text
qualified subscription authority and commercial terms
   ↓
Sales commercial retention offer contract
   ↓
Sales proposal and entitlement readers
~~~

# Scalability

No semantic limit is imposed on valid Sales records. Page or stream at a pinned snapshot within caller policy budgets; incomplete results carry continuation or explicit coverage

# Determinism

Pin input revisions and effective instants; order by subscription scope and accepted command identity. Do not use runtime wall-clock order as a business revision. Preserve historical editions after correction

# Resource safety

Use safe Rust and checked arithmetic. Bound temporary buffers and locks; never hold a write lock through external work. Cancel at durable boundaries, and reconcile already-dispatched requests by original scoped ID

# Errors

Distinguish InvalidInput, ScopeDenied, StaleRevision, Conflict, Unsupported and OutcomeUnknown. Surface qualified rejections separately from absent evidence or disconnected providers; report no confirmed effect until its owner receipt is known

# Serialization

Use versioned serialization for commercial operation, plan edition and independent entitlement/billing evidence. Carry exact quantities and explicit units, UTC instants with origin timezone where relevant, and stable IDs without lossy normalization. Preserve unknown separately from zero and absent

# Testing

**Proposed; NotRun.** Rev176 named scenario (NotRun): Independent entitlements. An offline sale requests loyalty redemption and an elective plan upgrade. Capture intents once; do not consume points or change access until separate owner commitments. Retry unknown outcome with original request; no duplicated redemption or subscription. Exercise the archived commercial retention offer invariant under that exact scoped evidence; check unknown and wrong-scope proof independently and record no dependent effect
