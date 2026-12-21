# Funding

**Component:** treasury. **Status:** Proposed / NotRun.  
**Scope and trace:** [Exact master requirement](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/treasury/TREASURY-DESIGN.md#L1232), pinned Git blob 01d7d8a63e57342b4b0e9811d26d98b80eb267f7. [Reconciled master](../TREASURY-DESIGN.md). Proposed logical design, not evidence that this path or provider is already implemented.

## Contract and inputs

Represent funding proposals with purpose, effective terms and qualified currency/context, separately record observed approvals.

## Authority and qualified outcomes

Treasury observes positions and models alternatives. No custody, deal execution, payment initiation, financial posting or legal determination. Record the fixed Book/tenant scope, exact revision or source cutoff, and evidence coverage. Applicable success must come from its named owner. Treat unknown, refused and unqualified as distinct and do not manufacture a success from prior snapshots. A compatible write must preserve original scoped intent/digest and resolve unknown via that identity before retry; a read cannot create or confirm an effect.

## Acceptance and stop

Treasury T1: one exact scoped cash observation and one named dated scenario at the same currency/cut. Compare draft, approvable and confirmed fact. Proposal cannot arrange borrowing, submit payment or recognize unconfirmed liability. Use private synthetic fixtures and independent owner readback rather than a successful UI, mock or transport response alone. Preserve previous selected state whenever prerequisites cannot qualify. Record exact source, tested candidate and named capability profile; design scope does not authorize any runtime action.

## Compatibility boundary

The existing master and owner-authorized contracts determine features; do not remove existing behavior or assert runtime parity from this document. Safe Rust only for prospective implementation. Error or visibility decisions require qualified provider evidence and current scope.


---

## Candidate 108: source-anchored implementation readiness

# Ownership

This file owns financing proposals and availability.

# Does not own

This file does not own effects or source facts outside that lane; an observation cannot authorize funds, settle a payment or post a journal.

# Invariants

Observed pinned source `rust/crates/domains/treasury/src/debt_management.rs:46` (`"lender": or_default(payload, "lender", ""),`): The legacy loan record can retain an empty lender descriptor, and its creation alone is not evidence of the recorded party accepting a funding proposal.

Revision 56 source observation at 2187ba166dcc (blob d0fd3b7945a67c11901e64211f987c542cc14319): The design describes funding as a separate authority seam.
Proposed qualified behavior: Group candidate funding by available terms as-of and record approval versus actual authorised draw observation separately; do not execute transfers.

Reconciliation rule: Keep the historical loan record compatible. A proposal-to-observed-record link requires a separately supplied named party reference and documentary revision; missing evidence retains a provisional association.

# Integration

```text
authorized issuer, obligation or cash position evidence
   ↓
financing proposals and availability
   ↓
qualified reconciliation and treasury consumers
```

# Scalability

No semantic limit is imposed on qualified accounts, source lines or historical revisions. Apply explicit budgets and never silently truncate.

# Determinism

Pin approved revisions, units, method and stable ordering.

# Resource safety

Use Safe Rust, bounded reads, checked arithmetic and scoped, cancellable jobs.

# Errors

Distinguish invalid, incomplete, no authority, stale revision and unknown outcome.

# Serialization

Encode amounts with exact units and basis, and keep scoped revisions, evidence kinds and receipt states distinct.

# Testing

File-specific proposed acceptance (NotRun): Synthetic proposal P and loan L share a display label, but L has empty lender metadata. P cannot be marked externally confirmed by creation of L; supplying separate evidence E creates a qualified link, not a new loan.

Proposed acceptance IDs LQX06, LQX13 in PROFILE-ACCEPTANCE.md. These cases are NotRun.


---

[Original pinned companion retained verbatim above.]