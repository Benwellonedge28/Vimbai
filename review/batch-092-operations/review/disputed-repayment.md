# Disputed repayment

**Design contract, synthetic, NotRun.** [Handoff](../../BATCH-092-HUSTLE-TRADE-CREDIT-HANDOFF.md) · [Source trace](../../BATCH-092-SOURCE-TRACE.md).

**Scope and design owners:** [OFFLINE-SYNC-DESIGN.md](../../../rust/crates/platform/offline-sync/OFFLINE-SYNC-DESIGN.md) · [PAYMENTS-DESIGN.md](../../../rust/crates/domains/payments/PAYMENTS-DESIGN.md)

**Typed input / prestate:** BankDisputeEvidence OriginalReportedTxn AuthorizedReview

**Decision / exact output:** Record dispute and preserve actual posted amount independently

**Qualification and no-effect condition:** No automatic debit, waiver or undo

**Legacy compatibility:** Do not let old conflict or bank status silently change Accounting or authorize new actions.

## Acceptance cases

### B092-review-disputed-repayment-01: control

Apply the worked fixture (or this operation’s typed positive example); verify exact output and owner evidence.

### B092-review-disputed-repayment-02: scope

Change the Book, device generation, operation or evidence-owner scope alone; reject a request that crosses its permitted boundary.

### B092-review-disputed-repayment-03: currency

Perturb currency or required money/evidence identity without changing the amount; ensure unrelated numbers cannot qualify.

### B092-review-disputed-repayment-04: boundary

Exercise the effective date immediately before and at an interval end, or the applicable revision boundary.

### B092-review-disputed-repayment-05: missing-evidence

Remove a required receipt or completeness fact; no certification or silent zero.

### B092-review-disputed-repayment-06: known-zero

Supply explicit valid zero and demonstrate it is not confused with missing evidence.

### B092-review-disputed-repayment-07: exact-replay

Repeat identical identity and digest; no new effect.

### B092-review-disputed-repayment-08: changed-replay

Reuse the identity for changed input; no overwrite or reuse of unchanged output.

### B092-review-disputed-repayment-09: interleaving

Race competing payment application, independent correction or period closure; prove exactly one eligible mutation or a stable read.

### B092-review-disputed-repayment-10: interruption

Interrupt before publication or after possible publication; resolve from original identity, never duplicate.

### B092-review-disputed-repayment-11: legacy

Compare original route and stored historical representation; no silent reinterpretation.

### B092-review-disputed-repayment-12: owner-isolation

Assert zero outbound collection or transfer; only separately qualified journals can change posted balances.
