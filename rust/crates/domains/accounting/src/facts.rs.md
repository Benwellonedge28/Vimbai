# facts.rs design contract

**Contract:** TRUST6-029 · **Owner lane:** Accounting · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust file](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/accounting/src/facts.rs). Pinned path verified. Not a full source, call-site, profile, or runtime review.

## Owned behavior

Keep typed observations separate from derived assertions and require exact unit, source revision and dates in evidence.

## Boundary and compatibility

Accounting owns interpretation and posting proposals. Reuse Common Money and Calculations contracts; no duplicate posting authority. Preserve existing exported meaning and accepted data during implementation. Check pinned behavior and consumer fixtures before altering any compatibility interface. Proposed outcome names are semantic labels, not new public Rust or wire types. Implement in Safe Rust with qualified dependency contracts; no claim about the current transitive dependency closure.

## Failure and recovery

AccountingFactProvenanceMissing blocks authoritative use. Distinguish operation failure from unknown effect after handoff; when relevant, resolve exact original scoped intent and durable receipt without reissuing under a new identity.

## Acceptance fixture TRUST6-029-A1

Balanced input without required source revision still cannot be proposed as qualified. Record build/profile, exact input revisions, result classification and independently observed owner effects. Keep this fixture NotRun until matching execution evidence is available.


## Reject ambiguous chart account evidence

### Ownership

This file owns Scoped externally interpretable accounting fact.

### Does not own

This file does not own Granting chart authority or moving cash.

### Invariants

Exact owner chart lookup refuses zero or multiple matches. Equal amount under wrong account identity is not the same fact.

### Integration

~~~text
Approved Book-specific source
   ↓
Reject ambiguous chart account evidence
   ↓
Ledger Services and reporting
~~~

### Scalability

Page scoped candidate accounts.

### Determinism

Pin account mapping revision.

### Resource safety

No guessed choice.

### Errors

AmbiguousAccount, MissingAccount.

### Serialization

Fact, resolved owner account and original receipt.

### Testing

**Proposed; NotRun.** Configured backend refuses equal balances with wrong account IDs.
