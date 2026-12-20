# lib.rs design contract

**Contract:** TRUST8-052 · **Owner lane:** Budgeting · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust file](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/budgeting/src/lib.rs). Pinned path verified. Not a full source, call-site, profile, or runtime review.

## Owned behavior

Expose planning, forecasts and approval handoff without posting authority or implicit entitlement.

## Boundary and compatibility

Budgeting owns plan and forecast revisions, not actual results or ledger posting. Preserve existing exported meaning and accepted data during implementation. Check pinned behavior and consumer fixtures before altering any compatibility interface. Proposed outcome names are semantic labels, not new public Rust or wire types. Implement in Safe Rust with qualified dependency contracts; no claim about the current transitive dependency closure.

## Failure and recovery

BudgetCapabilityUnqualified cannot mutate through preview. Distinguish operation failure from unknown effect after handoff; when relevant, resolve exact original scoped intent and durable receipt without reissuing under a new identity.

## Acceptance fixture TRUST8-052-A1

Read-only consumer can open plan but cannot publish revision. Record build/profile, exact input revisions, result classification and independently observed owner effects. Keep this fixture NotRun until matching execution evidence is available.


## Reservation-to-spend projection boundary

### Ownership

This file owns public compatibility handoff from authorized budget amounts to reservation and spend projections.

### Does not own

This file does not own authorizing purchase, recording bank cash, posting journal or silently treating corrections as approvals.

### Invariants

Expose three distinct source-backed states: reserved/committed, spent, and available. A qualified transfer from reservation to spend removes the matching committed portion, then admits spent against the same governing edition. Neither amount alone nor an HTTP acknowledgement proves the transition.

### Integration

~~~text
Approved scope and owner reservation/spend receipts
   ↓
Reservation-to-spend projection boundary
   ↓
Budget availability and planning clients
~~~

### Scalability

Compose projection with cursor-keyed cuts and scoped retries; incomplete movement coverage cannot authorize a reserve.

### Determinism

Freeze budget edition, line and original transition identity; project retry from committed receipt rather than arrival order.

### Resource safety

Require source admission and exact Money; avoid committing effects from report reads.

### Errors

BudgetEditionConflict; AvailabilityUnknown; AdmissionReceiptMissing.

### Serialization

Carry budget line/edition, exact reserved/spent/available values, coverage, and original owner receipt refs.

### Testing

**Proposed; NotRun.** For approved USD 100, reserve USD 70 then convert USD 30 to spent: committed USD 40, spent USD 30, available USD 30. A USD 40 request fails and retry of the conversion cannot consume again.

Provenance: pinned owner source, line 22; original design case `rust/crates/domains/budgeting/BUDGETING-ACCEPTANCE-154.md#C`.
