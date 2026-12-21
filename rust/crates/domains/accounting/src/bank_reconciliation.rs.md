# bank_reconciliation.rs design contract

**Batch 072 implementation handoff reconciliation.** Use independently qualified statement cut and posted same-scope cashbook data, preserving existing matching semantics. See [operation contracts](../../../../../review/BATCH-072-OPERATION-INDEX.md) and [acceptance method](../../../../../review/BATCH-072-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 070 implementation handoff reconciliation.** Do not use legacy same-side bank matching or auto-adjustment to treat cross-currency legs as an authorized composite or journal. See [operation contracts](../../../../../review/BATCH-070-OPERATION-INDEX.md) and [acceptance method](../../../../../review/BATCH-070-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Contract:** TRUST6-025 · **Owner lane:** Accounting · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust file](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/accounting/src/bank_reconciliation.rs). Pinned path verified. Not a full source, call-site, profile, or runtime review.

## Owned behavior

Bind exact Book/account, statement identity, amounts, currency and ledger cut. Candidate match becomes reconciled only after approved evidence.

## Boundary and compatibility

Accounting owns interpretation and posting proposals. Reuse Common Money and Calculations contracts; no duplicate posting authority. Preserve existing exported meaning and accepted data during implementation. Check pinned behavior and consumer fixtures before altering any compatibility interface. Proposed outcome names are semantic labels, not new public Rust or wire types. Implement in Safe Rust with qualified dependency contracts; no claim about the current transitive dependency closure.

## Failure and recovery

AmbiguousReconciliationMatch requires resolution, no automatic settlement. Distinguish operation failure from unknown effect after handoff; when relevant, resolve exact original scoped intent and durable receipt without reissuing under a new identity.

## Acceptance fixture TRUST6-025-A1

Two same-value payments on same date yield two candidates rather than first match. Record build/profile, exact input revisions, result classification and independently observed owner effects. Keep this fixture NotRun until matching execution evidence is available.


## Batch 105 readiness rider: Preserve chosen match edges and remaining unmatched legs

[Review scope](../../../../../review/BATCH-105-MIGRATION-ACTIVATION-PACKET.md). Existing design and scoped repository observations reconciled in this migration and activation packet. The following is proposed protected-profile behavior, not confirmation that all named fields, guarantees or latest routes already exist. Pinned source blob: `eb83d71b98381be1e63e58aeea4a8fe6acb7a002`. Retain prior compatibility semantics and deliberately version any functional change.

**Owner and boundary:** Accounting reconcile owns match evidence, not settlement.

**Typed input and preconditions:** StatementLineId, CashEntryId, MatchRef, Basis, original close balances and cut, ordered unmatched evidence..

**Required result:** Preserve exact paired identities and signed outstanding rows; check posted state and side for the qualified matcher. Compare differences only after edge completeness.

**Failure/no-effect boundary:** No amount-only matching or promotion from pending. Offsetting unmatched rows cannot disappear just because their net is zero.

**Acceptance cases (NotRun):**

- B105-12-A: Two same-amount statement lines preserve their separate chosen links.
- B105-12-B: A dropped equal-and-opposite unmatched pair fails lineage verification despite identical aggregate.


## Batch 114 readiness rider: Bank match does not select a supplier bill

[Review scope](../../../../../review/BATCH-114-PURCHASE-PAYABLES-PACKET.md). Existing design and scoped repository observations reconciled in this purchase and payables packet. The following is proposed protected-profile behavior, not confirmation that all named fields, guarantees or latest routes already exist. Pinned source blob: `eb83d71b98381be1e63e58aeea4a8fe6acb7a002`. Retain prior compatibility semantics and deliberately version any functional change.

**Owner and boundary:** Accounting matches bank/cash; Payables applies obligation

**Typed input and preconditions:** StatementLine, CashLeg, BookScope, exact amount/side and cut; pinned only posted cash with reference/date ranking..

**Required result:** Require original bank match and separate independently authorized BillAllocation for payable reduction.

**Failure/no-effect boundary:** No automatic assignment by equal amount or shared reference.

**Acceptance cases (NotRun):**

- B114-13-A: Valid bank match with two candidate equal bills leaves application pending.
- B114-13-B: Pending cash leg with same ref/amount cannot satisfy qualifying posted match.


## Batch 115 readiness rider: Avoid matching individual claims to aggregate bank evidence by amount only

[Review scope](../../../../../review/BATCH-115-PAYROLL-REIMBURSEMENT-PACKET.md). Existing design and scoped repository observations reconciled in this payroll and reimbursement packet. The following is proposed protected-profile behavior, not confirmation that all named fields, guarantees or latest routes already exist. Pinned source blob: `eb83d71b98381be1e63e58aeea4a8fe6acb7a002`. Retain prior compatibility semantics and deliberately version any functional change.

**Owner and boundary:** Cash reconciliation owner; Payroll/Payables owns allocation

**Typed input and preconditions:** BankLineId, CashLeg, exact amount, posted state and authorized allocation evidence; pinned matches posted line side/amount with reference/date ordering..

**Required result:** Require independent validated allocation map for pay-run aggregate and distinct statutory/net/reimbursement liabilities.

**Failure/no-effect boundary:** Bank matching and cash observation cannot guess individual payees or prove remittance. Sensitive personal details do not appear in generic receipts.

**Acceptance cases (NotRun):**

- B115-06-A: Bank line USD85 linked to posted cash leg but absent employee allocation cannot certify any individual paid.
- B115-06-B: Two same-amount claims remain distinct and only source-linked one qualifies.


## Tie match to uniquely qualified evidence

### Ownership

This file owns Scoped statement comparison.

### Does not own

This file does not own Admitting cash, AP or posted journal.

### Invariants

Legacy matches posted cash and requires positive amount plus direction. If qualified candidate has multiple equal plausible references, keep ambiguity rather than make first-match evidence.

### Integration

~~~text
Bank observation and posted cash references
   ↓
Tie match to uniquely qualified evidence
   ↓
Bank reconciliation review
~~~

### Scalability

Bound reconciliation windows and page stable rows.

### Determinism

Freeze directions and revisions.

### Resource safety

Do not auto-allocate ambiguous rows.

### Errors

AmbiguousMatch, CoverageIncomplete.

### Serialization

Exact signed comparison, original rows and matched proof.

### Testing

**Proposed; NotRun.** Two USD30 statement rows sharing one ref do not auto-match first.
