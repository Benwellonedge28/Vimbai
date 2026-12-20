<!-- Manufacturing certification evidence contract; planned design only, no implementation claimed. -->

# Ownership

This file owns certification evidence for Manufacturing `workforce`. Planned Rust target: `src/workforce/certification_evidence.rs`. This is a design contract, not an existing callable interface.

# Does not own

This file does not own Book or tenancy membership, legal qualification, funds custody, accounting recognition, ledger posting, or the mutable records maintained by an external owner; no live dispatch, equipment or vehicle control, hazardous procedures or financial effect.

# Invariants

Read qualified evidence scope and effective date, no certification determination.

# Integration

~~~text
authorized civilian workforce owner and approved time evidence
   ↓
Manufacturing certification evidence contract
   ↓
qualified manufacturing scheduling and Payroll inputs
~~~

# Scalability

No semantic limit is imposed on valid Manufacturing records. Page or stream at a pinned snapshot within caller policy budgets; incomplete results carry continuation or explicit coverage.

# Determinism

Pin input revisions and effective instants; order by worker scope and approved occurrence revision. Do not use runtime wall-clock order as a business revision. Preserve historical editions after correction.

# Resource safety

Use safe Rust and checked arithmetic. Bound temporary buffers and locks; never hold a write lock through external work. Cancel at durable boundaries, and reconcile already-dispatched requests by original scoped ID.

# Errors

Distinguish InvalidInput, ScopeDenied, StaleRevision, Conflict, Unsupported and OutcomeUnknown. Surface qualified rejections separately from absent evidence or disconnected providers; report no confirmed effect until its owner receipt is known.

# Serialization

Use versioned serialization for opaque actor ID, exact time, scope and qualification status. Carry exact quantities and explicit units, UTC instants with origin timezone where relevant, and stable IDs without lossy normalization. Preserve unknown separately from zero and absent.

# Testing

**Proposed; NotRun.** **Work time and employment authority.** Given an approved six-hour time record and a later accepted correction to seven, preserve both editions. Export only qualified time/cost references for Payroll; do not derive wages or mutate approved payroll run. Competency state and scheduled roster remain separate. Verify the certification evidence result tracks its own scoped evidence; an unavailable owner result stays unresolved.
