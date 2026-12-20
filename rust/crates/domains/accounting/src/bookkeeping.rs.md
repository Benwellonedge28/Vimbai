# bookkeeping.rs design contract

**Contract:** TRUST6-026 · **Owner lane:** Accounting · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust file](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/accounting/src/bookkeeping.rs). Pinned path verified. Not a full source, call-site, profile, or runtime review.

## Owned behavior

Translate authorized facts into exact Money proposal with account/period editions and stable operation identity; downstream owner alone confirms canonical outcome.

## Boundary and compatibility

Accounting owns interpretation and posting proposals. Reuse Common Money and Calculations contracts; no duplicate posting authority. Preserve existing exported meaning and accepted data during implementation. Check pinned behavior and consumer fixtures before altering any compatibility interface. Proposed outcome names are semantic labels, not new public Rust or wire types. Implement in Safe Rust with qualified dependency contracts; no claim about the current transitive dependency closure.

## Failure and recovery

PostingIntentConflict for same key with altered terms. Distinguish operation failure from unknown effect after handoff; when relevant, resolve exact original scoped intent and durable receipt without reissuing under a new identity.

## Acceptance fixture TRUST6-026-A1

Change amount on replay: prior accepted decision preserved and no second effect. Record build/profile, exact input revisions, result classification and independently observed owner effects. Keep this fixture NotRun until matching execution evidence is available.


## Keep voucher, fund and Ledger semantics separate

### Ownership

This file owns Book-scoped voucher record.

### Does not own

This file does not own Cash transfer and inferred fund custody.

### Invariants

Preserve documented legacy account/category compatibility separately; voucher receipt alone does not certify balance movement or duplicate posting.

### Integration

~~~text
Authorized original voucher
   ↓
Keep voucher, fund and Ledger semantics separate
   ↓
Ledger and bookkeeping projection
~~~

### Scalability

Page original IDs.

### Determinism

Pin exact gross, profile and scope.

### Resource safety

No fund custody changed by replay.

### Errors

OutcomeUnknown, CategoryUnqualified.

### Serialization

Voucher and journal IDs, independent custody status.

### Testing

**Proposed; NotRun.** Lost USD30 voucher response resolves original only; no second journal.
