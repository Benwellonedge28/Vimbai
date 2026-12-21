<!-- Sales deferred submission contract; planned design only, no implementation claimed. -->

# Ownership

This file owns deferred submission for Sales `offline`. Planned Rust target: `src/offline/deferred_submission.rs`. This is a design contract, not an existing callable interface.

# Does not own

This file does not own Book or tenancy membership, legal qualification, funds custody, accounting recognition, ledger posting, or the mutable records maintained by an external owner; no live communications, procurement execution or stock/financial effects.

# Invariants

Stage intent on authorized device and preserve operation; commit only after current policy and writer verification

# Integration

~~~text
verified scoped device/context and fresh cache
   ↓
Sales deferred submission contract
   ↓
approved provisional Sales capture and reconciliation
~~~

# Scalability

No semantic limit is imposed on valid Sales records. Page or stream at a pinned snapshot within caller policy budgets; incomplete results carry continuation or explicit coverage

# Determinism

Pin input revisions and effective instants; order by scoped local sequence and committed owner outcome. Do not use runtime wall-clock order as a business revision. Preserve historical editions after correction

# Resource safety

Use safe Rust and checked arithmetic. Bound temporary buffers and locks; never hold a write lock through external work. Cancel at durable boundaries, and reconcile already-dispatched requests by original scoped ID

# Errors

Distinguish InvalidInput, ScopeDenied, StaleRevision, Conflict, Unsupported and OutcomeUnknown. Surface qualified rejections separately from absent evidence or disconnected providers; report no confirmed effect until its owner receipt is known

# Serialization

Use versioned serialization for device epoch, scope, draft edition, original operation and expiry. Carry exact quantities and explicit units, UTC instants with origin timezone where relevant, and stable IDs without lossy normalization. Preserve unknown separately from zero and absent

# Testing

**Proposed; NotRun.** Scenario anchor—not runtime evidence: Offline save and current authority. Capture authorized provisional sale then revoke device before reconnect. Sync acceptance does not permit protected mutation. Preserve eligible local history without counting sale as posted; compare fresh owner result under original operation on authorized replay. Check the deferred submission boundary against the named owner proof.
