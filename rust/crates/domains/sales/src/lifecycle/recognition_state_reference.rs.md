<!-- Sales recognition state reference contract; planned design only, no implementation claimed. -->

# Ownership

This file owns recognition state reference for Sales `lifecycle`. Planned Rust target: `src/lifecycle/recognition_state_reference.rs`. This is a design contract, not an existing callable interface.

# Does not own

This file does not own Book or tenancy membership, legal qualification, funds custody, accounting recognition, ledger posting, or the mutable records maintained by an external owner; no live communications, procurement execution or stock/financial effects.

# Invariants

Read qualified Accounting decision separately from accepted delivery and ledger receipt

# Integration

~~~text
qualified independent Sales and downstream evidence
   ↓
Sales recognition state reference contract
   ↓
case readers and transitions
~~~

# Scalability

No semantic limit is imposed on valid Sales records. Page or stream at a pinned snapshot within caller policy budgets; incomplete results carry continuation or explicit coverage

# Determinism

Pin input revisions and effective instants; order by case, transition and source revision. Do not use runtime wall-clock order as a business revision. Preserve historical editions after correction

# Resource safety

Use safe Rust and checked arithmetic. Bound temporary buffers and locks; never hold a write lock through external work. Cancel at durable boundaries, and reconcile already-dispatched requests by original scoped ID

# Errors

Distinguish InvalidInput, ScopeDenied, StaleRevision, Conflict, Unsupported and OutcomeUnknown. Surface qualified rejections separately from absent evidence or disconnected providers; report no confirmed effect until its owner receipt is known

# Serialization

Use versioned serialization for case edition and distinct commercial, fulfilment and financial states. Carry exact quantities and explicit units, UTC instants with origin timezone where relevant, and stable IDs without lossy normalization. Preserve unknown separately from zero and absent

# Testing

**Proposed; NotRun.** Scenario anchor—not runtime evidence: Paid label versus posting. Local invoice records USD 25 covering the outstanding amount and returns paid, with journal_posted false. Sales shows owner-reported invoice status without claiming independent settlement or posted journal. Drop a qualified owner reply after commit and resolve original operation without duplication. Check the recognition state reference boundary against the named owner proof.
