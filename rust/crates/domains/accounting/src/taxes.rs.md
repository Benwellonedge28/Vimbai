# taxes.rs design contract

**Contract:** TRUST8-033 · **Owner lane:** Accounting · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust file](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/accounting/src/taxes.rs). Pinned path verified. Not a full source, call-site, profile, or runtime review.

## Owned behavior

Group approved classifications with exact units and common cut. Do not implement separate rate selection.

## Boundary and compatibility

Accounting owns interpretation and posting proposals. Reuse Common Money and Calculations contracts; no duplicate posting authority. Preserve existing exported meaning and accepted data during implementation. Check pinned behavior and consumer fixtures before altering any compatibility interface. Proposed outcome names are semantic labels, not new public Rust or wire types. Implement in Safe Rust with qualified dependency contracts; no claim about the current transitive dependency closure.

## Failure and recovery

TaxClassificationAmbiguous cannot populate competing categories. Distinguish operation failure from unknown effect after handoff; when relevant, resolve exact original scoped intent and durable receipt without reissuing under a new identity.

## Acceptance fixture TRUST8-033-A1

One ambiguous assessment cannot contribute simultaneously to current and deferred totals. Record build/profile, exact input revisions, result classification and independently observed owner effects. Keep this fixture NotRun until matching execution evidence is available.


## Version tax rules independently of posting

### Ownership

This file owns Book-scoped typed rule configuration.

### Does not own

This file does not own Certification, legal advice or retroactive posting.

### Invariants

Apply date, side and precedence to presented rule only. Persist exact effective snapshot; approving a rule does not establish any computed amount or authorize a filing.

### Integration

~~~text
Authorized policy input
   ↓
Version tax rules independently of posting
   ↓
Accounting tax consumers
~~~

### Scalability

Page rules by stable ID and edition.

### Determinism

Pin effective date and order.

### Resource safety

No retroactive rule replacement.

### Errors

RuleConflict, UnsupportedScope.

### Serialization

Rule ID, period and independent posting evidence.

### Testing

**Proposed; NotRun.** Configured backend distinguishes versions even when percentage totals agree.
