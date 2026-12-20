# changes.rs design contract

**Contract:** TRUST9-064 · **Owner lane:** Consumer-facing adapters and domains · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust file](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/partnerships/src/changes.rs). Pinned path verified. Not a full source, call-site, profile, or runtime review.

## Owned behavior

Stage partnership changes against exact predecessor and authorized source and verify durable write before issuing current facts.

## Boundary and compatibility

The named service owns its own evidence and orchestration only; no new payment custody, permission, or ledger authority. Preserve existing exported meaning and accepted data during implementation. Check pinned behavior and consumer fixtures before altering any compatibility interface. Proposed outcome names are semantic labels, not new public Rust or wire types. Implement in Safe Rust with qualified dependency contracts; no claim about the current transitive dependency closure.

## Failure and recovery

PartnershipChangeStale prevents double successor. Distinguish operation failure from unknown effect after handoff; when relevant, resolve exact original scoped intent and durable receipt without reissuing under a new identity.

## Acceptance fixture TRUST9-064-A1

Two changes based on same expected revision produce at most one winning version. Record build/profile, exact input revisions, result classification and independently observed owner effects. Keep this fixture NotRun until matching execution evidence is available.


## Partner-change effectiveness versus settlement

### Ownership

This file owns authorized predecessor/successor and a separately qualified settlement view.

### Does not own

This file does not own valuation approval, finance execution or ledger posting.

### Invariants

Keep legacy settle_change response separate from protected effects: status alone verifies nothing. An approved change binds exact predecessor, successor, required approvals and effective date; a later retirement payment cannot make an unapproved change effective. On the effective view show the selected agreement revision; qualified monetary closure also needs complete scoped application evidence.

### Integration

~~~text
Approved agreement transition and settlement observations
   ↓
Partner-change effectiveness versus settlement
   ↓
Partner register and Accounting intake
~~~

### Scalability

Page by predecessor history and fixed cutoff, without using recent displayed status as source.

### Determinism

Time of approval, effective cutoff, predecessor and original operation identify the outcome independently of query order.

### Resource safety

Use guarded transition writes and append corrections; never overwrite the previous effective agreement.

### Errors

ChangeNotAuthorized, StalePredecessor, SettlementUnverified.

### Serialization

Transition and agreement revision IDs, approval reference, effective date, application receipt references.

### Testing

**Proposed; NotRun.** A payment received July 1 for an unapproved transfer does not change June or July ownership. After proper approval, effective register and monetary closure remain separately evidenced.
