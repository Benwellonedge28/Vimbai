# overhead_absorption.rs design contract

**Contract:** TRUST8-064 · **Owner lane:** Costing · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust file](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/costing/src/overhead_absorption.rs). Pinned path verified. Not a full source, call-site, profile, or runtime review.

## Owned behavior

Distinguish applied and incurred overhead then compare exact matched period, currency and driver.

## Boundary and compatibility

Costing owns cost interpretation, not asset record, inventory and durable financial effect authority. Preserve existing exported meaning and accepted data during implementation. Check pinned behavior and consumer fixtures before altering any compatibility interface. Proposed outcome names are semantic labels, not new public Rust or wire types. Implement in Safe Rust with qualified dependency contracts; no claim about the current transitive dependency closure.

## Failure and recovery

OverheadBasisMismatch refuses unaligned difference. Distinguish operation failure from unknown effect after handoff; when relevant, resolve exact original scoped intent and durable receipt without reissuing under a new identity.

## Acceptance fixture TRUST8-064-A1

Applied 18 and incurred 20 at same cut yield 2 underabsorbed without ledger effect. Record build/profile, exact input revisions, result classification and independently observed owner effects. Keep this fixture NotRun until matching execution evidence is available.


## Batch 113 readiness rider: Keep undefined cost basis distinct from zero

[Review scope](../../../../../review/BATCH-113-SALE-STOCK-RECEIVABLES-PACKET.md). Existing design and scoped repository observations reconciled in this sale, stock and receivables packet. The following is proposed protected-profile behavior, not confirmation that all named fields, guarantees or latest routes already exist. Pinned source blob: `ea00bf4ad2a0d917eee7743a112839040d45dbbc`. Retain prior compatibility semantics and deliberately version any functional change.

**Owner and boundary:** Costing calculation owner

**Typed input and preconditions:** BudgetOverhead, exact base units, method, scope and precision; pinned legacy rate may display zero for absent basis..

**Required result:** QualifiedRate uses explicit unit and nonzero basis; expose NoBasis or Invalid separately.

**Failure/no-effect boundary:** No stock value or journal from zero or unavailable denominator.

**Acceptance cases (NotRun):**

- B113-21-A: USD65 per 8 approved hours yields exact USD8.125/hour.
- B113-21-B: Zero hours returns NoBasis on qualified path and compatibility output preserved.


## Overhead rate and actual absorption differ

### Ownership

This file owns typed capacity-based rate and qualified applied cost.

### Does not own

This file does not own declaring activity, replacing evidence or posting.

### Invariants

Legacy base_rate records budgeted overhead in analysis and applied amount is independently computed by a caller. Qualified base binds complete comparable capacity. Observed applied overhead uses its own measured activity; zero denominator never provides a rate.

### Integration

~~~text
Approved overhead basis and activity
   ↓
Overhead rate and actual absorption differ
   ↓
Estimated and observed Costing views
~~~

### Scalability

Page scoped centres and activity coverage.

### Determinism

Pin exact quantity units, edition and effective cut.

### Resource safety

Use exact Money and checked compatible units.

### Errors

UndefinedCapacity, CoverageIncomplete, DriverUnitMismatch.

### Serialization

Basis and rate/denominator, measured application and separate coverage.

### Testing

**Proposed; NotRun.** 84000/28000 machine hours gives 3/hour; at 28000 observed absorbs 84000; zero hours has no rate.
