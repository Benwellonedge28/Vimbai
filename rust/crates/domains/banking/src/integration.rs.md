# integration.rs design contract

**Contract:** TRUST9-040 · **Owner lane:** Consumer-facing adapters and domains · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust file](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/banking/src/integration.rs). Pinned path verified. Not a full source, call-site, profile, or runtime review.

## Owned behavior

Recheck provider grant, Book and scope before qualified handoff. External provider receipt is not financial commit.

## Boundary and compatibility

The named service owns its own evidence and orchestration only; no new payment custody, permission, or ledger authority. Preserve existing exported meaning and accepted data during implementation. Check pinned behavior and consumer fixtures before altering any compatibility interface. Proposed outcome names are semantic labels, not new public Rust or wire types. Implement in Safe Rust with qualified dependency contracts; no claim about the current transitive dependency closure.

## Failure and recovery

BankIntegrationGrantUnavailable prevents external call. Distinguish operation failure from unknown effect after handoff; when relevant, resolve exact original scoped intent and durable receipt without reissuing under a new identity.

## Acceptance fixture TRUST9-040-A1

Expired grant causes zero provider calls and aggregate remains incomplete. Record build/profile, exact input revisions, result classification and independently observed owner effects. Keep this fixture NotRun until matching execution evidence is available.


## Batch 112 readiness rider: Separate active connection from actual provider evidence

[Review scope](../../../../../review/BATCH-112-IMPORT-CAPTURE-EXPORT-PACKET.md). Existing design and scoped repository observations reconciled in this import, capture and export packet. The following is proposed protected-profile behavior, not confirmation that all named fields, guarantees or latest routes already exist. Pinned source blob: `42a81d24a493581fd626d58385601591f9036b9d`. Retain prior compatibility semantics and deliberately version any functional change.

**Owner and boundary:** Banking connection owner

**Typed input and preconditions:** ConnectionId, scoped account identity, state and independent feed receipt; pinned active sync can stamp time and disconnect retains record..

**Required result:** Keep historical connection; distinguish SyncRecorded from observed import coverage and Disconnected from deleted.

**Failure/no-effect boundary:** Sync timestamp no proof of authentic provider coverage or posting.

**Acceptance cases (NotRun):**

- B112-16-A: Active legacy sync updates timestamp while coverage Pending.
- B112-16-B: Disconnected connection remains historical and refuses a new sync.


## Bank availability separates placeholder, observed and spendable

### Ownership

This file owns qualified Banking account balance categories and freshness.

### Does not own

This file does not own making external transfers or treating provider placeholders as custody proof.

### Invariants

Preserve legacy balance responses as compatibility. Separately project observed, available and restricted amounts with independent source and observation cutoff. A caller may not subtract a restriction from a legacy observation to assert spendable cash unless authoritative basis and completeness qualify. Degraded state never silently emits verified zero.

### Integration

~~~text
Resolved bank mapping and authorized owner balance observation
   ↓
Bank availability separates placeholder, observed and spendable
   ↓
Treasury and reconciliation readers
~~~

### Scalability

Read bounded views per account and currency cut, with explicit missing coverage.

### Determinism

Original scoped bank account, currency, source edition and observed basis pin any derived view.

### Resource safety

Do not disclose cross-Book account references and never initiate a transfer on read.

### Errors

BalanceUnverified, AvailabilityBasisMissing, StaleObservation.

### Serialization

Account/source revision, exact amount per category and currency, time and readiness reason.

### Testing

**Proposed; NotRun.** Legacy USD 0 placeholder and observed USD 100 with USD 20 restriction do not prove USD 80 spendable. A verified available amount is shown separately.
