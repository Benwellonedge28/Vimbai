# lease_termination.rs design contract

## As built, 2026-12-27

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

What it costs to end a lease early. The rules of the calculation are tested in the file.

| Rule | Where it is tested |
| --- | --- |
| Amounts are read and changed in the money the Book keeps now | No test of its own yet; tested in `rust/crates/platform/books/src/configuration/figures.rs` |

**Batch 074 implementation handoff reconciliation.** Keep legacy termination calculations observable; a candidate gain/loss or draft event does not prove asset return, liability release or journal. See [operation contracts](../../../../../review/BATCH-074-OPERATION-INDEX.md) and [acceptance method](../../../../../review/BATCH-074-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Contract:** TRUST8-046 · **Owner lane:** Assets · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust file](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/assets/src/lease_termination.rs). Pinned path verified. Not a full source, call-site, profile, or runtime review.

## Owned behavior

Bind admitted lease contract and modification revisions, remaining rights and exact cost evidence; stage qualified accounting intent.

## Boundary and compatibility

Assets owns the scoped asset register and lifecycle observations; Accounting owns interpretation, and Ledger authority confirms postings. Preserve existing exported meaning and accepted data during implementation. Check pinned behavior and consumer fixtures before altering any compatibility interface. Proposed outcome names are semantic labels, not new public Rust or wire types. Implement in Safe Rust with qualified dependency contracts; no claim about the current transitive dependency closure.

## Failure and recovery

LeaseTerminationBasisChanged suspends durable update. Distinguish operation failure from unknown effect after handoff; when relevant, resolve exact original scoped intent and durable receipt without reissuing under a new identity.

## Acceptance fixture TRUST8-046-A1

Partial modification supersedes proposal; old request has no financial effect. Record build/profile, exact input revisions, result classification and independently observed owner effects. Keep this fixture NotRun until matching execution evidence is available.


## Reconciled implementation contract: Lease-exit status versus independently verified effects

### Ownership

This file owns Lease-exit status versus independently verified effects as an exact, scoped administrative record.

### Does not own

This file does not own Ledger posting, external actions, ownership change or live authority.

### Invariants

Pinned local completion checks approved then writes completed and the string now. Preserve the local status as workflow evidence; it is neither a physical handover nor an externally confirmed effective date, settlement or posting.

### Integration

~~~text
Assets owner evidence
   ↓
Lease-exit status versus independently verified effects
   ↓
Lease-exit status versus independently verified effects consumer with a pinned Book scope
~~~

### Scalability

Admit bounded source rows and exact-unit work before processing; keep explicit incomplete coverage

### Determinism

Pin scope, policy version and source ordering; original source IDs survive replay

### Resource safety

Use checked arithmetic and cancellation without partial qualified publication

### Errors

Missing or mismatched evidence yields a typed unresolved state without downstream business effects

### Serialization

Version amount, currency, unit, snapshot and provenance separately from compatibility presentation

### Testing

**Proposed; NotRun.** Approved exit appears locally completed; absent asset handover and posting evidence leaves those effects pending. Replay of the same completion does not create a second lifecycle event.
