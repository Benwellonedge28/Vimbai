<!-- Sales segregation of duties contract; planned design only, no implementation claimed. -->

# Ownership

This file owns segregation of duties for Sales `controls`. Planned Rust target: `src/controls/segregation_of_duties.rs`. This is a design contract, not an existing callable interface.

# Does not own

This file does not own Book or tenancy membership, legal qualification, funds custody, accounting recognition, ledger posting, or the mutable records maintained by an external owner; no live communications, procurement execution, transfer of funds, physical controls or stock/financial effects.

# Invariants

Require independently authorized duty/approval roles for configured policy; same principal cannot satisfy both by alias

# Integration

~~~text
verified owner policies, quantities and exact price evidence
   ↓
Sales segregation of duties contract
   ↓
Sales command approval and commit guards
~~~

# Scalability

No semantic limit is imposed on valid Sales records. Page or stream at a pinned snapshot within caller policy budgets; incomplete results carry continuation or explicit coverage

# Determinism

Pin input revisions and effective instants; order by action and frozen evaluated inputs. Do not use runtime wall-clock order as a business revision. Preserve historical editions after correction

# Resource safety

Use safe Rust and checked arithmetic. Bound temporary buffers and locks; never hold a write lock through external work. Cancel at durable boundaries, and reconcile already-dispatched requests by original scoped ID

# Errors

Distinguish InvalidInput, ScopeDenied, StaleRevision, Conflict, Unsupported and OutcomeUnknown. Surface qualified rejections separately from absent evidence or disconnected providers; report no confirmed effect until its owner receipt is known

# Serialization

Use versioned serialization for scope, evaluated revision, typed control status and receipts. Carry exact quantities and explicit units, UTC instants with origin timezone where relevant, and stable IDs without lossy normalization. Preserve unknown separately from zero and absent

# Testing

**Proposed; NotRun.** Rev176 named scenario (NotRun): Six Books, one workflow. Apply profile defaults in Personal, Household, Community, Hustle, Sole Trader and Company while using the same canonical order ID, version and guard semantics. A profile change never grants authority. A stale approval or missing applicable independent policy blocks mutation. Hustle can capture provisionally offline without company registration. Exercise the archived segregation of duties invariant under that exact scoped evidence; check unknown and wrong-scope proof independently and record no dependent effect
