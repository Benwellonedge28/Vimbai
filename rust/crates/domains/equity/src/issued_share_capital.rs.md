# issued_share_capital.rs design contract

**Contract:** TRUST8-071 · **Owner lane:** Equity · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust file](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/equity/src/issued_share_capital.rs). Pinned path verified. Not a full source, call-site, profile, or runtime review.

## Owned behavior

Record exact issues by class, rights revision and qualified entity decision, distinct from paid-up amount and ledger receipt.

## Boundary and compatibility

Equity owns holding and corporate action facts. It cannot issue tenancy membership, legal permission or financial settlement proofs. Preserve existing exported meaning and accepted data during implementation. Check pinned behavior and consumer fixtures before altering any compatibility interface. Proposed outcome names are semantic labels, not new public Rust or wire types. Implement in Safe Rust with qualified dependency contracts; no claim about the current transitive dependency closure.

## Failure and recovery

ShareIssueAuthorityMissing does not update issued balance. Distinguish operation failure from unknown effect after handoff; when relevant, resolve exact original scoped intent and durable receipt without reissuing under a new identity.

## Acceptance fixture TRUST8-071-A1

Board proposal without verified authority creates no issued-share movement. Record build/profile, exact input revisions, result classification and independently observed owner effects. Keep this fixture NotRun until matching execution evidence is available.


## Authorized issue capacity and confirmed share units

### Ownership

This file owns qualified issue admission against exact class capacity and register receipt.

### Does not own

This file does not own cash collection, user grants or journal posting.

### Invariants

Legacy record_issue stores caller units, proceeds and journal text. A qualified issue uses an approved class revision and guarded capacity decision; only committed register units consume issued capacity. Concurrent issues cannot exceed authorization. Register success does not qualify subscription cash.

### Integration

~~~text
Class authorization and register receipt
   ↓
Authorized issue capacity and confirmed share units
   ↓
Share capital and Accounting readers
~~~

### Scalability

Stream complete class activity at a frozen register frontier without relying on page length.

### Determinism

Class rights, expected capacity revision, operation and recipient allocation fix the decision.

### Resource safety

Use exact integral units and conditional owner admission; reject overflow and never infer cash from calculated proceeds.

### Errors

CapacityExceeded, IssueReceiptMissing, ClassRevisionStale.

### Serialization

Entity/class and decision IDs, authorized and issued units, receipt and separate cash state.

### Testing

**Proposed; NotRun.** 100 units authorized, 60 confirmed, 40 still available. Two racing 30-unit applications cannot both qualify; replay of original 60 does not increase count.
