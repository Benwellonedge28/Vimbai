<!-- Manufacturing production completion reference contract; planned design only, no implementation claimed. -->

# Ownership

This file owns production completion reference for Manufacturing `accounting_integration`. Planned Rust target: `src/accounting_integration/production_completion_reference.rs`. This is a design contract, not an existing callable interface.

# Does not own

This file does not own Book or tenancy membership, legal qualification, funds custody, accounting recognition, ledger posting, or the mutable records maintained by an external owner; no live communications, equipment, process or vehicle control, technical procedures, physical handling, custody, stock or financial effects.

# Invariants

Send qualified operational completion and accepted owner facts, not an accounting outcome

# Integration

~~~text
approved civilian quantities and Accounting/Ledger dispositions
   ↓
Manufacturing production completion reference contract
   ↓
Manufacturing financial evidence readers
~~~

# Scalability

No semantic limit is imposed on valid Manufacturing records. Page or stream at a pinned snapshot within caller policy budgets; incomplete results carry continuation or explicit coverage

# Determinism

Pin input revisions and effective instants; order by original operation and owner revision. Do not use runtime wall-clock order as a business revision. Preserve historical editions after correction

# Resource safety

Use safe Rust and checked arithmetic. Bound temporary buffers and locks; never hold a write lock through external work. Cancel at durable boundaries, and reconcile already-dispatched requests by original scoped ID

# Errors

Distinguish InvalidInput, ScopeDenied, StaleRevision, Conflict, Unsupported and OutcomeUnknown. Surface qualified rejections separately from absent evidence or disconnected providers; report no confirmed effect until its owner receipt is known

# Serialization

Use versioned serialization for job, order, approved exact amounts and independent receipt kinds. Carry exact quantities and explicit units, UTC instants with origin timezone where relevant, and stable IDs without lossy normalization. Preserve unknown separately from zero and absent

# Testing

**Proposed; NotRun.** Scenario anchor—not runtime evidence: Cost line is not aggregate or posting. Given a qualified cost line, an unrefreshed job total and no posting proof, show a line without qualified total or posted status. Receive qualified aggregate later but keep posted unknown; any separate ledger receipt has to match original operation and exact scope. Check the production completion reference boundary against the named owner proof.
