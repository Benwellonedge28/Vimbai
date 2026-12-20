<!-- Sales profile binding contract; planned design only, no implementation claimed. -->

# Ownership

This file owns profile binding for Sales `profiles/extensible`. Planned Rust target: `src/profiles/extensible/profile_binding.rs`. This is a design contract, not an existing callable interface.

# Does not own

This file does not own Book or tenancy membership, legal qualification, funds custody, accounting recognition, ledger posting, or the mutable records maintained by an external owner; no live external communications, procurement execution, transfer of funds, physical controls or stock/financial effects.

# Invariants

Register compatible new profile through the capability interface; unknown profile cannot widen permissions

# Integration

~~~text
Book authority and approved capability declarations
   ↓
Sales profile binding contract
   ↓
shared user-facing Sales workflow
~~~

# Scalability

No semantic limit is imposed on valid Sales records. Page or stream at a pinned snapshot within caller policy budgets; incomplete results carry continuation or explicit coverage

# Determinism

Pin input revisions and effective instants; order by profile and Book scope with explicit effective edition. Do not use runtime wall-clock order as a business revision. Preserve historical editions after correction

# Resource safety

Use safe Rust and checked arithmetic. Bound temporary buffers and locks; never hold a write lock through external work. Cancel at durable boundaries, and reconcile already-dispatched requests by original scoped ID

# Errors

Distinguish InvalidInput, ScopeDenied, StaleRevision, Conflict, Unsupported and OutcomeUnknown. Surface qualified rejections separately from absent evidence or disconnected providers; report no confirmed effect until its owner receipt is known

# Serialization

Use versioned serialization for profile/edition, capability, scope, defaults and validation result. Carry exact quantities and explicit units, UTC instants with origin timezone where relevant, and stable IDs without lossy normalization. Preserve unknown separately from zero and absent

# Testing

**Proposed; NotRun.** Rev176 named scenario (NotRun): Six Books, one workflow. Apply profile defaults in Personal, Household, Community, Hustle, Sole Trader and Company while using the same canonical order ID, version and guard semantics. A profile change never grants authority. A stale approval or missing applicable independent policy blocks mutation. Hustle can capture provisionally offline without company registration. Check the archived profile binding invariant at this exact owner boundary. Assert that missing or incompatible proof does not qualify a new dependent effect
