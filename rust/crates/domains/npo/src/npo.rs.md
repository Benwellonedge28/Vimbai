# npo.rs design contract

## As built, 2026-12-27

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

Non-profit organisations: funds, grants, donors.

| Rule | Where it is tested |
| --- | --- |
| A donor whose total cannot be read is refused; it was saved as zero before | Not tested in this file |
| A period holds its whole first and last day, however the caller writes them. Until 2026-12-27 dates were compared as text, and an entry of the first or last day could be left out | `a_period_holds_its_first_and_its_last_day_however_they_are_written` in `rust/crates/common/src/dates.rs` |

**Batch 065 implementation handoff reconciliation.** Preserve existing fundraising and contribution routes and response statuses; legacy labels are not independently reconciled bank, Accounting or restriction evidence. See [operation contracts](../../../../../review/BATCH-065-OPERATION-INDEX.md) and [acceptance method](../../../../../review/BATCH-065-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Contract:** TRUST9-061 · **Owner lane:** Consumer-facing adapters and domains · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust file](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/npo/src/npo.rs). Pinned path verified. Not a full source, call-site, profile, or runtime review.

## Owned behavior

Bind program, funding restriction and applicable revision to authoritative organisation and exact financial references.

## Boundary and compatibility

The named service owns its own evidence and orchestration only; no new payment custody, permission, or ledger authority. Preserve existing exported meaning and accepted data during implementation. Check pinned behavior and consumer fixtures before altering any compatibility interface. Proposed outcome names are semantic labels, not new public Rust or wire types. Implement in Safe Rust with qualified dependency contracts; no claim about the current transitive dependency closure.

## Failure and recovery

NpoFundRestrictionMissing never defaults to unrestricted. Distinguish operation failure from unknown effect after handoff; when relevant, resolve exact original scoped intent and durable receipt without reissuing under a new identity.

## Acceptance fixture TRUST9-061-A1

Restricted donation remains restricted through migration absent superseding proof. Record build/profile, exact input revisions, result classification and independently observed owner effects. Keep this fixture NotRun until matching execution evidence is available.


## Restricted fund commitments preserve programme balances

### Ownership

This file owns restriction-aware availability and income-use references.

### Does not own

This file does not own settling transfers, creating donor permissions or ledger posting independently.

### Invariants

Persist fund transaction facts while protected commitments use the qualified restriction plus independently verified balance and original scope. Available restriction balance subtracts only qualified current commitments/usages. Competing commitments cannot exceed capacity and programme B cannot use A's funds even when association names match.

### Integration

~~~text
Verified restricted fund balance and authorized programme request
   ↓
Restricted fund commitments preserve programme balances
   ↓
NPO approval and Accounting intake
~~~

### Scalability

Page commitments and uses per restricted fund at one freeze point.

### Determinism

Pin fund, restriction edition, programme and original operation ID; different programmes remain independent.

### Resource safety

Use exact Money and guarded capacity check, keep evidence separate from cash movement.

### Errors

RestrictionMismatch, InsufficientEligible, ReservationUnresolved.

### Serialization

Fund/ programme/restriction IDs, exact qualified principal, committed and available values, receipt and window.

### Testing

**Proposed; NotRun.** USD 100 restricted for A, USD 70 committed, USD 30 remains. A further 40 is refused and B sees zero eligible from this fund.
