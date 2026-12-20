<!-- Sales commission reconciliation contract; planned design only, no implementation claimed. -->

# Ownership

This file owns commission reconciliation for Sales `reconciliation`. Planned Rust target: `src/reconciliation/commission_reconciliation.rs`. This is a design contract, not an existing callable interface.

# Does not own

This file does not own Book or tenancy membership, legal qualification, funds custody, accounting recognition, ledger posting, or the mutable records maintained by an external owner; no live communications, procurement execution or stock/financial effects.

# Invariants

Match qualified sale basis and commission receipt; earnings, paid and posted statuses independent

# Integration

~~~text
qualified Sales, stock, invoices, payment and posting evidence
   ↓
Sales commission reconciliation contract
   ↓
approved discrepancy reviewers
~~~

# Scalability

No semantic limit is imposed on valid Sales records. Page or stream at a pinned snapshot within caller policy budgets; incomplete results carry continuation or explicit coverage

# Determinism

Pin input revisions and effective instants; order by period, line and authority receipt IDs. Do not use runtime wall-clock order as a business revision. Preserve historical editions after correction

# Resource safety

Use safe Rust and checked arithmetic. Bound temporary buffers and locks; never hold a write lock through external work. Cancel at durable boundaries, and reconcile already-dispatched requests by original scoped ID

# Errors

Distinguish InvalidInput, ScopeDenied, StaleRevision, Conflict, Unsupported and OutcomeUnknown. Surface qualified rejections separately from absent evidence or disconnected providers; report no confirmed effect until its owner receipt is known

# Serialization

Use versioned serialization for original IDs, amounts/units, coverage and outcome kind. Carry exact quantities and explicit units, UTC instants with origin timezone where relevant, and stable IDs without lossy normalization. Preserve unknown separately from zero and absent

# Testing

**Proposed; NotRun.** Scenario anchor—not runtime evidence: Independent recognition and settlement. Given ten ordered units, six accepted, an issued invoice for six and a local paid marker with no independently qualified settlement or posting receipt, display those independently. Do not recreate invoice on lost reply; use the original ID. An equal amount from unrelated Book cannot qualify. Check the commission reconciliation boundary against the named owner proof.
