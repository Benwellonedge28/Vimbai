# Cash already journaled to clearing

**Design contract, synthetic, NotRun.** [Handoff](../../BATCH-079-REIMBURSEMENT-HANDOFF.md) · [Source trace](../../BATCH-079-SOURCE-TRACE.md).

**Scope and design owners:** [BANKING-DESIGN.md](../../../rust/crates/domains/banking/BANKING-DESIGN.md) · [PAYMENTS-DESIGN.md](../../../rust/crates/domains/payments/PAYMENTS-DESIGN.md)

**Typed input / prestate:** QualifiedClearingReceipt O1 S1

**Decision / exact output:** Dr payable30 Cr same clearing30; no further cash credit

**Qualification and no-effect condition:** Wrong clearing owner or unsupported evidence blocks

**Legacy compatibility:** Keep banking and existing purchases-ledger routes separate. The reimbursement application is a separately protected accounting path.

## Acceptance cases

### B079-settle-cash-already-journaled-to-clearing-01: control

Apply the worked fixture (or this operation’s typed positive example); verify exact output and owner evidence.

### B079-settle-cash-already-journaled-to-clearing-02: scope

Change the Book, employee or evidence-owner scope alone; reject a request that crosses its permitted boundary.

### B079-settle-cash-already-journaled-to-clearing-03: currency

Perturb currency or required money/evidence identity without changing the amount; ensure unrelated numbers cannot qualify.

### B079-settle-cash-already-journaled-to-clearing-04: boundary

Exercise the effective date immediately before and at an interval end, or the applicable revision boundary.

### B079-settle-cash-already-journaled-to-clearing-05: missing-evidence

Remove a required receipt or completeness fact; no certification or silent zero.

### B079-settle-cash-already-journaled-to-clearing-06: known-zero

Supply explicit valid zero and demonstrate it is not confused with missing evidence.

### B079-settle-cash-already-journaled-to-clearing-07: exact-replay

Repeat identical identity and digest; no new effect.

### B079-settle-cash-already-journaled-to-clearing-08: changed-replay

Reuse the identity for changed input; no overwrite or reuse of unchanged output.

### B079-settle-cash-already-journaled-to-clearing-09: interleaving

Race a claim revision, posting or allocation; prove exactly one eligible mutation or a stable read.

### B079-settle-cash-already-journaled-to-clearing-10: interruption

Interrupt before publication or after possible publication; resolve from original identity, never duplicate.

### B079-settle-cash-already-journaled-to-clearing-11: legacy

Compare original route and stored historical representation; no silent reinterpretation.

### B079-settle-cash-already-journaled-to-clearing-12: owner-isolation

Assert no outbound payment from any operation; assert no accounting effects from draft, approval, observation or report. Posting operations are limited to their declared journal.
