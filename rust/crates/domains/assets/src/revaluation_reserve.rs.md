# revaluation_reserve.rs design contract

## As built, 2026-12-27

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

Assets valued again, and the reserve that comes from it.

| Rule | Where it is tested |
| --- | --- |
| The summary adds up every revaluation | Not tested in this file; the reading itself is tested in the database part |
| Amounts are read and changed in the money the Book keeps now | No test of its own yet; tested in `rust/crates/platform/books/src/configuration/figures.rs` |

**Contract:** TRUST8-049 · **Owner lane:** Assets · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust file](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/assets/src/revaluation_reserve.rs). Pinned path verified. Not a full source, call-site, profile, or runtime review.

## Owned behavior

Reconcile reserve movements by asset, approved policy and Ledger Core receipt; no implicit reserve from owner estimate.

## Boundary and compatibility

Assets owns the scoped asset register and lifecycle observations; Accounting owns interpretation, and Ledger authority confirms postings. Preserve existing exported meaning and accepted data during implementation. Check pinned behavior and consumer fixtures before altering any compatibility interface. Proposed outcome names are semantic labels, not new public Rust or wire types. Implement in Safe Rust with qualified dependency contracts; no claim about the current transitive dependency closure.

## Failure and recovery

AssetReserveCoverageUnverified blocks recognized view. Distinguish operation failure from unknown effect after handoff; when relevant, resolve exact original scoped intent and durable receipt without reissuing under a new identity.

## Acceptance fixture TRUST8-049-A1

Approved estimate without posted receipt cannot change durable reported reserve. Record build/profile, exact input revisions, result classification and independently observed owner effects. Keep this fixture NotRun until matching execution evidence is available.


## Reconciled implementation contract: Reserve utilization record versus durable ledger receipt

### Ownership

This file owns Reserve utilization record versus durable ledger receipt as an exact, scoped administrative record.

### Does not own

This file does not own Ledger posting, external actions, ownership change or live authority.

### Invariants

Pinned utilization builds journal-shaped output after saving a local record. Preserve that response and scoped record independently; only a matching original Ledger Services receipt may qualify posted reserve movement.

### Integration

~~~text
Assets owner evidence
   ↓
Reserve utilization record versus durable ledger receipt
   ↓
Reserve utilization record versus durable ledger receipt consumer with a pinned Book scope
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

**Proposed; NotRun.** The synthetic USD25 reserve adjustment has a local record and two balanced candidate lines, but no receipt: not posted. Same totals under another Book or operation do not qualify.
