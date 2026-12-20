# appropriation_control.rs design contract

**Contract:** TRUST7-063 · **Owner lane:** Consumer-facing adapters and domains · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust file](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/budgeting/src/appropriation_control.rs). Pinned path verified. Not a full source, call-site, profile, or runtime review.

## Owned behavior

Check exact available scope and qualified budget cut before returning advisory or authorized decision evidence.

## Boundary and compatibility

The named service owns its own evidence and orchestration only; no new payment custody, permission, or ledger authority. Preserve existing exported meaning and accepted data during implementation. Check pinned behavior and consumer fixtures before altering any compatibility interface. Proposed outcome names are semantic labels, not new public Rust or wire types. Implement in Safe Rust with qualified dependency contracts; no claim about the current transitive dependency closure.

## Failure and recovery

AppropriationLimitExceeded has no effects. Distinguish operation failure from unknown effect after handoff; when relevant, resolve exact original scoped intent and durable receipt without reissuing under a new identity.

## Acceptance fixture TRUST7-063-A1

Request one minor unit over available and observe no accepted change. Record build/profile, exact input revisions, result classification and independently observed owner effects. Keep this fixture NotRun until matching execution evidence is available.


## Spend consumes only its eligible reservation

### Ownership

This file owns conditional appropriation reservation and qualified spend projection.

### Does not own

This file does not own funds movement, Accounting recognition, or universal policy approval.

### Invariants

Legacy transact can drive committed below zero and stores its compatibility behavior. Qualified amount consumption names the exact reservation and current appropriation edition, rejects over-consumption, preserves approved less committed less spent, and uses original effect identity so concurrent reserved capacity is never counted twice.

### Integration

~~~text
Approved appropriation and scoped reservation/spend evidence
   ↓
Spend consumes only its eligible reservation
   ↓
Budget authority views and Accounting intake
~~~

### Scalability

Compute capacity over stable scoped reservation and spend inventory, not recent displayed rows.

### Determinism

Pin cutoff, appropriation/reservation revisions and exact Money; concurrent requests require conditional admission.

### Resource safety

Unknown response recovers original receipt; do not reissue movements or post journals here.

### Errors

ReservationInsufficient, CapacityConflict, EffectUnknown.

### Serialization

Appropriation and reservation IDs, exact approved/committed/spent amounts, receipt and cutoff.

### Testing

**Proposed; NotRun.** USD 100 approved, USD 70 reserved, USD 30 spent from it gives committed 40/spent 30/available 30. New USD 40 request fails; replay does not consume again.
