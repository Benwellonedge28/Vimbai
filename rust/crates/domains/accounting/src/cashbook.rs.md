# cashbook.rs design contract

**Contract:** TRUST6-027 · **Owner lane:** Accounting · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust file](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/accounting/src/cashbook.rs). Pinned path verified. Not a full source, call-site, profile, or runtime review.

## Owned behavior

Build scoped ordered view from qualified cut and owner receipts, distinguishing pending, posted and reversed movements.

## Boundary and compatibility

Accounting owns interpretation and posting proposals. Reuse Common Money and Calculations contracts; no duplicate posting authority. Preserve existing exported meaning and accepted data during implementation. Check pinned behavior and consumer fixtures before altering any compatibility interface. Proposed outcome names are semantic labels, not new public Rust or wire types. Implement in Safe Rust with qualified dependency contracts; no claim about the current transitive dependency closure.

## Failure and recovery

CashbookCutIncomplete blocks certified balance. Distinguish operation failure from unknown effect after handoff; when relevant, resolve exact original scoped intent and durable receipt without reissuing under a new identity.

## Acceptance fixture TRUST6-027-A1

One missing page prevents completeness regardless of totals on visible page. Record build/profile, exact input revisions, result classification and independently observed owner effects. Keep this fixture NotRun until matching execution evidence is available.


## Batch 101 readiness rider: Cash status and already-booked cash

[Review scope](../../../../../review/BATCH-101-READINESS-DEPTH.md). Source-path identity: pinned blob `8e98c1e6add281662bbd5816cf65f3da6ed21677`. The following is proposed protected-profile behavior, not confirmation that all named fields, guarantees or latest routes already exist. Retain prior compatibility semantics and deliberately version any functional change.

**Owner and boundary:** Cashbook state is not in itself durable receipt evidence; qualified postings need independent owner proof.

**Typed input and preconditions:** OutsideMovement, ExistingClearingOrDirectReceipt, Approval, ExpectedCapacity.

**Required result:** If qualified posting exists, link original or use exact approved clearing counterpart; select only one branch.

**Failure/no-effect boundary:** A status patch or equal amount cannot prove cash not previously credited; ambiguous settlement stays held.

**Acceptance cases (NotRun):**

- B101-11-A: USD15 previously in clearing is applied against that clearing without extra cash debit.
- B101-11-B: Unverified cash history leaves no new effect or payout.


## Batch 105 readiness rider: Reconcile stored and posted-only balances on their own bases

[Review scope](../../../../../review/BATCH-105-MIGRATION-ACTIVATION-PACKET.md). Existing design and scoped repository observations reconciled in this migration and activation packet. The following is proposed protected-profile behavior, not confirmation that all named fields, guarantees or latest routes already exist. Pinned source blob: `8e98c1e6add281662bbd5816cf65f3da6ed21677`. Retain prior compatibility semantics and deliberately version any functional change.

**Owner and boundary:** Cashbook owns stored cash view; Accounting interprets posted-only summary.

**Typed input and preconditions:** CashAccountId, Cut, posted/pending row set, native currency, stored base money and original rate metadata..

**Required result:** Keep both views and their independently sourced exact evidence; preserve provisional status and rate provenance. Compare stored-to-stored and posted-to-posted.

**Failure/no-effect boundary:** No auto-fix based on comparing different bases; no FX refresh. Missing pending row blocks lineage even if posted totals equal.

**Acceptance cases (NotRun):**

- B105-11-A: Synthetic stored120 versus posted100 with pending20 keeps both views as distinct facts.
- B105-11-B: Native 40 and stored rate1.25 retain base50; old unverified rate evidence stays unverified.


## Batch 114 readiness rider: Separate Book cash effect from allocation and reversal

[Review scope](../../../../../review/BATCH-114-PURCHASE-PAYABLES-PACKET.md). Existing design and scoped repository observations reconciled in this purchase and payables packet. The following is proposed protected-profile behavior, not confirmation that all named fields, guarantees or latest routes already exist. Pinned source blob: `8e98c1e6add281662bbd5816cf65f3da6ed21677`. Retain prior compatibility semantics and deliberately version any functional change.

**Owner and boundary:** Cashbook and Ledger Services

**Typed input and preconditions:** BookScope, cash account, exact amount, currency, original observation and posted receipt; pinned stored balance and posted summary have different inclusion rules..

**Required result:** Qualified payments retain cash effect receipt and separate AP application. Corrections use distinct approved reversal with independent effect, not mutable reclassification.

**Failure/no-effect boundary:** Pending movements and legacy balance changes never reduce qualified AP. Do not replay void over same original effect.

**Acceptance cases (NotRun):**

- B114-02-A: Opening100 plus pending debit30 produces legacy stored130 and posted close100, not an inconsistency to auto-fix.
- B114-02-B: Posted cash out30 without verified bill allocation keeps AP unchanged.


## Batch 115 readiness rider: Only confirmed cash movement can settle a payroll liability

[Review scope](../../../../../review/BATCH-115-PAYROLL-REIMBURSEMENT-PACKET.md). Existing design and scoped repository observations reconciled in this payroll and reimbursement packet. The following is proposed protected-profile behavior, not confirmation that all named fields, guarantees or latest routes already exist. Pinned source blob: `8e98c1e6add281662bbd5816cf65f3da6ed21677`. Retain prior compatibility semantics and deliberately version any functional change.

**Owner and boundary:** Cashbook observes cash; payroll allocation and ledger owner apply liability

**Typed input and preconditions:** BookScope, posted cash receipt, external observation ID, payee/ref at approved disclosure level, related obligation and exact amount; pinned pending cash can affect stored view but not posted summary..

**Required result:** Store observed cash state separately from qualified settlement/liability application. Idempotent application consumes remaining withheld/net/reimbursement balance independently.

**Failure/no-effect boundary:** Status, reference or same amount is not matching owner proof. Do not erase already recognized expense.

**Acceptance cases (NotRun):**

- B115-04-A: Visible legacy stored balance changes on pending USD30 row but qualified liability remains 45.
- B115-04-B: Qualified exact application of USD30 reduces eligible reimbursement to 15; repeating same effect yields same result.


## Original cashbook post on unknown outcome

### Ownership

This file owns Exact cashbook admission.

### Does not own

This file does not own Provider transfer or AP matching.

### Invariants

Preserve separate pending entry and posting; only original verified owner result qualifies posted.

### Integration

~~~text
Scoped authorized entry
   ↓
Original cashbook post on unknown outcome
   ↓
Cashbook projection and Ledger
~~~

### Scalability

Page original references.

### Determinism

Pin scope and original exact digest.

### Resource safety

No retry with fresh ID.

### Errors

OutcomeUnknown, DigestConflict.

### Serialization

Entry and qualified journal receipt IDs.

### Testing

**Proposed; NotRun.** Lose posting reply and resolve same USD30 result once.
