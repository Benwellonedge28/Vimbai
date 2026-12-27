# payroll.rs design contract

## As built, 2026-12-27

| Rule | Where it is tested |
| --- | --- |
| A posting that stopped after its journal and before its register row is finished by the same request, with no second journal | `a_posting_that_stopped_halfway_is_finished_and_not_repeated` |
| The same reference with other figures is refused | the same test |
| The list of posted runs is in the money the Book keeps now; `recorded_runs` gives them as they were written | `what_was_begun_before_a_change_is_posted_in_the_money_it_was_begun_in` in `rust/apps/api-server/tests/money_of_the_book_http.rs` |

`entry_for` is public so the application layer can ask whether a run already has a journal. Everything below is the earlier design.

**Contract:** TRUST7-049 · **Owner lane:** Accounting · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust file](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/accounting/src/payroll.rs). Pinned path verified. Not a full source, call-site, profile, or runtime review.

## Owned behavior

Consume approved payroll result and liabilities under posting profile, no recalculation or payment initiation.

## Boundary and compatibility

Accounting owns interpretation and posting proposals. Reuse Common Money and Calculations contracts; no duplicate posting authority. Preserve existing exported meaning and accepted data during implementation. Check pinned behavior and consumer fixtures before altering any compatibility interface. Proposed outcome names are semantic labels, not new public Rust or wire types. Implement in Safe Rust with qualified dependency contracts; no claim about the current transitive dependency closure.

## Failure and recovery

PayrollOutcomeUnapproved does not yield verified payable. Distinguish operation failure from unknown effect after handoff; when relevant, resolve exact original scoped intent and durable receipt without reissuing under a new identity.

## Acceptance fixture TRUST7-049-A1

Estimated run without receipt produces no qualified posting proposal. Record build/profile, exact input revisions, result classification and independently observed owner effects. Keep this fixture NotRun until matching execution evidence is available.


## Batch 115 readiness rider: Qualify stated payroll separately from computation and cash

[Review scope](../../../../../review/BATCH-115-PAYROLL-REIMBURSEMENT-PACKET.md). Existing design and scoped repository observations reconciled in this payroll and reimbursement packet. The following is proposed protected-profile behavior, not confirmation that all named fields, guarantees or latest routes already exist. Pinned source blob: `077e60047c87a447f5d664bfcf186f88b59ad704`. Retain prior compatibility semantics and deliberately version any functional change.

**Owner and boundary:** Accounting prepares payroll journal; Ledger Services owns durable effect

**Typed input and preconditions:** BookScope, PayrollRunId/revision, earning period, exact gross/deductions/employer costs, qualified policy basis, journal OpId and period fence; pinned journal takes stated figures and groups deductions with itemized notes..

**Required result:** Preserve known four-role balanced fact mapping; verify frozen payroll sums, liability breakdown, current period and exact approved command. Accounting posts stated figures, not a second payroll calculator.

**Failure/no-effect boundary:** No external funds move; approval not ledger receipt; prevent duplicate active run application and historical mutation.

**Acceptance cases (NotRun):**

- B115-01-A: Gross100, employee deductions15, employer costs8 produces costs108, net payable85 and withheld/employer liabilities23, with zero cash movement.
- B115-01-B: Run loses reply after verified posting; identical authorized retry resolves same owner receipt and no new journal.


## Closed payroll adjustment and posting recovery

### Ownership

This file owns Accounting recognition of qualified original-linked delta.

### Does not own

This file does not own changing timesheets, calculating payroll or paying.

### Invariants

Legacy post_run checks period and writes journal before projection. Protect original result and use separate adjustment with approved period and exact source link. Recover original durable receipt after lost reply, then repair projection without second posting.

### Integration

~~~text
Approved Payroll correction and original receipt
   ↓
Closed payroll adjustment and posting recovery
   ↓
Ledger Services and Accounting register
~~~

### Scalability

Page by stable run/adjustment IDs.

### Determinism

Pin original, delta and period decision revisions.

### Resource safety

Exact Money and original-owner readback; no remittance.

### Errors

ClosedPeriodBlocked, AdjustmentBasisMismatch, PostingUnknown.

### Serialization

Original and adjustment IDs, exact delta/currency and owner receipt.

### Testing

**Proposed; NotRun.** Original 24 hours at USD10 yields 240. Corrected 26 yields separate USD20 once and no paid claim.
