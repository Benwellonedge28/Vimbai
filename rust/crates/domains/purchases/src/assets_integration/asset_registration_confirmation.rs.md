<!-- Purchases asset registration confirmation contract; planned design only, no implementation claimed. -->

# Ownership

This file owns asset registration confirmation for Purchases `assets_integration`. Planned Rust target: `src/assets_integration/asset_registration_confirmation.rs`. This is a design contract, not an existing callable interface.

# Does not own

This file does not own Book or tenancy membership, legal qualification, funds custody, accounting recognition, ledger posting, or the mutable records maintained by an external owner; no live external communications, procurement execution, transfer of funds, physical controls or stock/financial effects.

# Invariants

Require durable qualified registration outcome with exact prior operation and Asset version

# Integration

~~~text
qualified acquisition and independently issued Assets records
   ↓
Purchases asset registration confirmation contract
   ↓
registration and cost evidence ports
~~~

# Scalability

No semantic limit is imposed on valid Purchases records. Page or stream at a pinned snapshot within caller policy budgets; incomplete results carry continuation or explicit coverage

# Determinism

Pin input revisions and effective instants; order by asset request and accepted revision. Do not use runtime wall-clock order as a business revision. Preserve historical editions after correction

# Resource safety

Use safe Rust and checked arithmetic. Bound temporary buffers and locks; never hold a write lock through external work. Cancel at durable boundaries, and reconcile already-dispatched requests by original scoped ID

# Errors

Distinguish InvalidInput, ScopeDenied, StaleRevision, Conflict, Unsupported and OutcomeUnknown. Surface qualified rejections separately from absent evidence or disconnected providers; report no confirmed effect until its owner receipt is known

# Serialization

Use versioned serialization for asset and purchase IDs, accepted evidence and status. Carry exact quantities and explicit units, UTC instants with origin timezone where relevant, and stable IDs without lossy normalization. Preserve unknown separately from zero and absent

# Testing

**Proposed; NotRun.** Rev176 named scenario (NotRun): Asset and digital classification. Goods arrival and received supplier document interact with physical asset registration or digital access issuance. Qualified register entry does not prove commissioning or capitalization; login/invoice does not prove licence grant. Require competent authorization, original purchase scope and correct evidence edition. Check the archived asset registration confirmation invariant at this exact owner boundary. Assert that missing or incompatible proof does not qualify a new dependent effect
