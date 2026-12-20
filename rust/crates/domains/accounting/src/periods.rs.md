# periods.rs design contract

**Batch 074 implementation handoff reconciliation.** Separate effective lease and Accounting posting dates; late amendments require separately eligible action, not automatic period reopening. See [operation contracts](../../../../../review/BATCH-074-OPERATION-INDEX.md) and [acceptance method](../../../../../review/BATCH-074-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 061 implementation handoff reconciliation.** Keep legacy date, status and history semantics; the pilot distinguishes advisory close observation from durable ledger fence. See [operation contracts](../../../../../review/BATCH-061-OPERATION-INDEX.md) and [acceptance method](../../../../../review/BATCH-061-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Contract:** TRUST6-036 · **Owner lane:** Accounting · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust file](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/accounting/src/periods.rs). Pinned path verified. Not a full source, call-site, profile, or runtime review.

## Owned behavior

Bind exact Book, effective date and period generation at proposal and recheck using effect boundary before commit.

## Boundary and compatibility

Accounting owns interpretation and posting proposals. Reuse Common Money and Calculations contracts; no duplicate posting authority. Preserve existing exported meaning and accepted data during implementation. Check pinned behavior and consumer fixtures before altering any compatibility interface. Proposed outcome names are semantic labels, not new public Rust or wire types. Implement in Safe Rust with qualified dependency contracts; no claim about the current transitive dependency closure.

## Failure and recovery

PeriodGenerationChanged refuses stale period admission. Distinguish operation failure from unknown effect after handoff; when relevant, resolve exact original scoped intent and durable receipt without reissuing under a new identity.

## Acceptance fixture TRUST6-036-A1

Approved staging while open cannot post after a governing close commits. Record build/profile, exact input revisions, result classification and independently observed owner effects. Keep this fixture NotRun until matching execution evidence is available.


## Batch 101 readiness rider: Commit-time period fence

[Review scope](../../../../../review/BATCH-101-READINESS-DEPTH.md). Source-path identity: pinned blob `2d2afa96bc81e0bc0dd7dd28d484d383a4c75fe3`. The following is proposed protected-profile behavior, not confirmation that all named fields, guarantees or latest routes already exist. Retain prior compatibility semantics and deliberately version any functional change.

**Owner and boundary:** Accounting owns business period decision, coordinated under durable writer ordering.

**Typed input and preconditions:** OccurrenceDate, EffectiveDate, CalendarRev, PeriodFence, Approval.

**Required result:** Validate effective-date fence at commit and preserve both dates.

**Failure/no-effect boundary:** If close wins ordering, reject without effect. Do not silently reschedule or reopen.

**Acceptance cases (NotRun):**

- B101-10-A: Two contenders show close-winning writer abort without adding journal.
- B101-10-B: Approved new open-period correction preserves historical original.


## Batch 104 readiness rider: Append period lifecycle transitions

[Review scope](../../../../../review/BATCH-104-REPORT-PUBLICATION-PERIOD-CLOSE.md). Existing design and scoped repository observations reconciled in this reporting and period-close packet. The following is proposed protected-profile behavior, not confirmation that all named fields, guarantees or latest routes already exist. Pinned source blob: `2d2afa96bc81e0bc0dd7dd28d484d383a4c75fe3`. Retain prior compatibility semantics and deliberately version any functional change.

**Owner and boundary:** Accounting owns close decision; Ledger Services and store enforce fence.

**Typed input and preconditions:** BookId, CalendarRevision, PeriodId, OperationId, ExpectedGeneration, effective date, decision and prior CloseReceipt for reopen.

**Required result:** Compare-and-swap active generation and append immutable transition with owner receipt. Legacy list and field shapes stay compatible.

**Failure/no-effect boundary:** Pinned close checks then creates and reopen patches active record; do not infer historical immutability or atomicity from these routes.

**Acceptance cases (NotRun):**

- B104-09-A: Two concurrent distinct close decisions commit one active transition; loser gets StaleGeneration.
- B104-09-B: Close→reopen→reclose keeps three immutable events and one active generation.


## Batch 105 readiness rider: Preserve both effective lock and original transition history

[Review scope](../../../../../review/BATCH-105-MIGRATION-ACTIVATION-PACKET.md). Existing design and scoped repository observations reconciled in this migration and activation packet. The following is proposed protected-profile behavior, not confirmation that all named fields, guarantees or latest routes already exist. Pinned source blob: `2d2afa96bc81e0bc0dd7dd28d484d383a4c75fe3`. Retain prior compatibility semantics and deliberately version any functional change.

**Owner and boundary:** Accounting owns effective calendar; store preserves events.

**Typed input and preconditions:** BookScope, FiscalCalendarRevision, Cut, CloseDecisionRef, optional ReopenDecisionRef and transition order..

**Required result:** Compare effective read state and original transition lineage independently; retain distinct close/reopen events or preserve legacy snapshots explicitly as legacy.

**Failure/no-effect boundary:** Missing authoritative transition evidence blocks protected qualification without inventing history. Moving storage does not reopen a closed period.

**Acceptance cases (NotRun):**

- B105-09-A: Closed then reopened remains open with both decisions identifiable.
- B105-09-B: Two Books closing the same month remain disjoint and neither lock can be inherited.


## Batch 115 readiness rider: Preserve earning versus posting periods under correction

[Review scope](../../../../../review/BATCH-115-PAYROLL-REIMBURSEMENT-PACKET.md). Existing design and scoped repository observations reconciled in this payroll and reimbursement packet. The following is proposed protected-profile behavior, not confirmation that all named fields, guarantees or latest routes already exist. Pinned source blob: `2d2afa96bc81e0bc0dd7dd28d484d383a4c75fe3`. Retain prior compatibility semantics and deliberately version any functional change.

**Owner and boundary:** Accounting period authority and ledger owner

**Typed input and preconditions:** Original PayrollRunId, earning month, explicit correction posting day, expected generation and retrospective context; pinned closed month refuses posting and reopen separate..

**Required result:** Use independently approved open posting period or authorized reopen, keeping original earning period and original journal intact.

**Failure/no-effect boundary:** No silent date shift or retroactive report rewrite. Stale generation leaves no new journal.

**Acceptance cases (NotRun):**

- B115-05-A: Expected open period closes before correction commit; no effect and original remains.
- B115-05-B: Approved correction in next open period references original earning period without restating already issued report implicitly.


## Separate operating snapshot from admission lock

### Ownership

This file owns Authoritative period lifecycle projection.

### Does not own

This file does not own Rewriting journal or authorizing late writes.

### Invariants

Pinned close records a Book decision and is distinct from later reopen. A summary cut or missing backend cannot satisfy effective period-lock proof.

### Integration

~~~text
Authorized exact Book/month action
   ↓
Separate operating snapshot from admission lock
   ↓
Posting eligibility
~~~

### Scalability

Cover tenant period ranges with keys.

### Determinism

Pin state version and effective month.

### Resource safety

Require independent closing role.

### Errors

AlreadyClosed, EffectiveStateUnknown.

### Serialization

Original close or reopen receipt and guard revision.

### Testing

**Proposed; NotRun.** Backend guard confirms late post refused while frozen balances are inspectable.
