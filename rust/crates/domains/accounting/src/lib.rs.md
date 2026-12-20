# lib.rs design contract

**Contract:** TRUST8-030 · **Owner lane:** Accounting · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust file](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/accounting/src/lib.rs). Pinned path verified. Not a full source, call-site, profile, or runtime review.

## Owned behavior

Expose accounting interpretation and presentation, consume qualified Common/Calculations, and hand off scoped posting proposals without taking effect authority.

## Boundary and compatibility

Accounting owns interpretation and posting proposals. Reuse Common Money and Calculations contracts; no duplicate posting authority. Preserve existing exported meaning and accepted data during implementation. Check pinned behavior and consumer fixtures before altering any compatibility interface. Proposed outcome names are semantic labels, not new public Rust or wire types. Implement in Safe Rust with qualified dependency contracts; no claim about the current transitive dependency closure.

## Failure and recovery

AccountingCapabilityUnavailable refuses unqualified profile. Distinguish operation failure from unknown effect after handoff; when relevant, resolve exact original scoped intent and durable receipt without reissuing under a new identity.

## Acceptance fixture TRUST8-030-A1

Client generating approved proposal but lacking posting authority cannot obtain ledger receipt. Record build/profile, exact input revisions, result classification and independently observed owner effects. Keep this fixture NotRun until matching execution evidence is available.


## Accounting module exports are not authority delegation

### Ownership

This file owns Accounting interface boundaries.

### Does not own

This file does not own Banking, posting integrity or register ownership.

### Invariants

Preserve public module placement while making each consumer assert exact source owner and qualified receipt. Matching numbers from another module cannot satisfy authoritative use.

### Integration

~~~text
Domain input contracts
   ↓
Accounting module exports are not authority delegation
   ↓
Accounting consumers
~~~

### Scalability

Read fixed source vectors by owner.

### Determinism

Pin API generation and effective dates.

### Resource safety

No role expansion through imports.

### Errors

OwnerUnqualified, CoverageIncomplete.

### Serialization

Source component and receipt identifiers.

### Testing

**Proposed; NotRun.** Required configured backend absent is NotRun even if module resolves.
