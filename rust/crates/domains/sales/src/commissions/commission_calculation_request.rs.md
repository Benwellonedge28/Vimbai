<!-- Sales commission calculation request contract; planned design only, no implementation claimed. -->

# Ownership

This file owns commission calculation request for Sales `commissions`. Planned Rust target: `src/commissions/commission_calculation_request.rs`. This is a design contract, not an existing callable interface.

# Does not own

This file does not own Book or tenancy membership, legal qualification, funds custody, accounting recognition, ledger posting, or the mutable records maintained by an external owner; no live communications, procurement execution, transfer of funds, physical controls or stock/financial effects.

# Invariants

Send qualified immutable basis and operation ID to appropriate authority; no payroll calculation

# Integration

~~~text
qualified commercial facts and governing commission authority
   ↓
Sales commission calculation request contract
   ↓
commission and payroll review readers
~~~

# Scalability

No semantic limit is imposed on valid Sales records. Page or stream at a pinned snapshot within caller policy budgets; incomplete results carry continuation or explicit coverage

# Determinism

Pin input revisions and effective instants; order by sale line and qualified commission source revision. Do not use runtime wall-clock order as a business revision. Preserve historical editions after correction

# Resource safety

Use safe Rust and checked arithmetic. Bound temporary buffers and locks; never hold a write lock through external work. Cancel at durable boundaries, and reconcile already-dispatched requests by original scoped ID

# Errors

Distinguish InvalidInput, ScopeDenied, StaleRevision, Conflict, Unsupported and OutcomeUnknown. Surface qualified rejections separately from absent evidence or disconnected providers; report no confirmed effect until its owner receipt is known

# Serialization

Use versioned serialization for agreement/basis edition, qualifying sale, exact currency and outcome kind. Carry exact quantities and explicit units, UTC instants with origin timezone where relevant, and stable IDs without lossy normalization. Preserve unknown separately from zero and absent

# Testing

**Proposed; NotRun.** Rev176 named scenario (NotRun): Consignment title and commission. Receive ten units in custody without title, sell six and document four still unsold. Only separately qualified title evidence changes title. Commission basis uses approved exact six-unit sale under pinned terms; commission approved, paid and posted outcomes stay separate. Exercise the archived commission calculation request invariant under that exact scoped evidence; check unknown and wrong-scope proof independently and record no dependent effect
