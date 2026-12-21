<!-- Src Lifecycle interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `closure.rs`, `commercial_state.rs`, `completion.rs`, `fulfilment_state.rs`, `invoicing_state_reference.rs`, `recognition_state_reference.rs`, `reconciliation.rs`, `resumption.rs`, `sales_case.rs`, `settlement_state_reference.rs`, `suspension.rs`, `transition.rs`, `transition_evidence.rs`, `transition_guard.rs`. The pinned owner design declares `src/lifecycle/mod.rs` at line 1967.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Export stable approved interfaces for `closure.rs`, `commercial_state.rs`, `completion.rs`, `fulfilment_state.rs`, `invoicing_state_reference.rs`, `recognition_state_reference.rs`, `reconciliation.rs`, `resumption.rs`, `sales_case.rs`, `settlement_state_reference.rs`, `suspension.rs`, `transition.rs`, `transition_evidence.rs`, `transition_guard.rs`. Module registration must neither create records nor choose defaults for missing authorities. Treat requested, planned, owner-accepted and evidenced actual outcomes as distinct. Every match and write stays within authorized tenant, Book and operator scope. Verify the declared composition of these previously qualified child contracts: `closure.rs`, `commercial_state.rs`, `completion.rs`, `fulfilment_state.rs`, `invoicing_state_reference.rs`, `recognition_state_reference.rs`, `reconciliation.rs`, `resumption.rs`, `sales_case.rs`, `settlement_state_reference.rs`, `suspension.rs`, `transition.rs`, `transition_evidence.rs`, `transition_guard.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
qualified independent Sales and downstream evidence
   ↓
Src Lifecycle interface composition
   ↓
case readers and transitions
~~~

# Scalability

No semantic limit is imposed on valid Sales records. Page or stream at a pinned snapshot within caller policy budgets; incomplete results carry continuation or explicit coverage.

# Determinism

Pin input revisions and effective instants; order by case, transition and source revision. Do not use runtime wall-clock order as a business revision. Preserve historical editions after correction.

# Resource safety

Use safe Rust and checked arithmetic. Bound temporary buffers and locks; never hold a write lock through external work. Cancel at durable boundaries, and reconcile already-dispatched requests by original scoped ID.

# Errors

Distinguish InvalidInput, ScopeDenied, StaleRevision, Conflict, Unsupported and OutcomeUnknown. Surface qualified rejections separately from absent evidence or disconnected providers; report no confirmed effect until its owner receipt is known.

# Serialization

Use versioned serialization for case edition and distinct commercial, fulfilment and financial states. Carry exact quantities and explicit units, UTC instants with origin timezone where relevant, and stable IDs without lossy normalization. Preserve unknown separately from zero and absent.

# Testing

**Proposed; NotRun.** Paid label versus posting. Local invoice records USD 25 covering the outstanding amount and returns paid, with journal_posted false. Sales shows owner-reported invoice status without claiming independent settlement or posted journal. Drop a qualified owner reply after commit and resolve original operation without duplication. For this module, compare closure over `closure.rs`, `commercial_state.rs`, `completion.rs`, `fulfilment_state.rs`, `invoicing_state_reference.rs`, `recognition_state_reference.rs`, `reconciliation.rs`, `resumption.rs`, `sales_case.rs`, `settlement_state_reference.rs`, `suspension.rs`, `transition.rs`, `transition_evidence.rs`, `transition_guard.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.
