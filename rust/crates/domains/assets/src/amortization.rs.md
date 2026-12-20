# amortization.rs design contract

**Contract:** TRUST8-034 · **Owner lane:** Assets · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust file](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/assets/src/amortization.rs). Pinned path verified. Not a full source, call-site, profile, or runtime review.

## Owned behavior

Use admitted intangible asset facts and qualified schedule method, keeping carry basis and period edition exact; output proposal not posting.

## Boundary and compatibility

Assets owns the scoped asset register and lifecycle observations; Accounting owns interpretation, and Ledger authority confirms postings. Preserve existing exported meaning and accepted data during implementation. Check pinned behavior and consumer fixtures before altering any compatibility interface. Proposed outcome names are semantic labels, not new public Rust or wire types. Implement in Safe Rust with qualified dependency contracts; no claim about the current transitive dependency closure.

## Failure and recovery

AmortizationScheduleUnqualified blocks stale charge. Distinguish operation failure from unknown effect after handoff; when relevant, resolve exact original scoped intent and durable receipt without reissuing under a new identity.

## Acceptance fixture TRUST8-034-A1

Useful-life amendment after plan generation fences previous proposal. Record build/profile, exact input revisions, result classification and independently observed owner effects. Keep this fixture NotRun until matching execution evidence is available.


## Reconciled implementation contract: Intangible amortization precision and residual exception

### Ownership

This file owns An administrative schedule with exact cost, residual, balance, period and method evidence.

### Does not own

This file does not own Ownership, disposal, method approval or durable posting.

### Invariants

Pinned amortization uses decimal arithmetic, displays lossy float fields and does not floor net book value. Keep historical API output as a compatibility projection; the qualified schedule must distinguish a pre-existing residual breach from a recognized charge.

### Integration

~~~text
Intangible policy and scoped amount evidence producer
   ↓
Intangible amortization precision and residual exception
   ↓
Asset schedule and Accounting evidence reader
~~~

### Scalability

Stream scheduled items under row/byte budgets with no unmarked truncation

### Determinism

Preserve method edition, exact inputs and stable order

### Resource safety

Pre-validate closed period, missing method and inconsistent residual before any protected use

### Errors

MissingMethod, InvalidBasis, ExistingResidualBreach or ResourceLimit without ledger or asset release effect

### Serialization

Serialize exact amount and currency alongside reference and historical display coverage

### Testing

**Proposed; NotRun.** Cost USD100, residual USD10, useful life 5 and accumulated USD90 yields legacy annual charge USD18 and displayed NBV −USD8; qualified evidence identifies residual breach and does not create recognized expense.
