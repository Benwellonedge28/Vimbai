# Supplier credit correction

**Design contract, synthetic, NotRun.** [Handoff](../../BATCH-080-ACCRUAL-REVERSAL-HANDOFF.md) · [Source trace](../../BATCH-080-SOURCE-TRACE.md).

**Scope and design owners:** [PAYABLES-DESIGN.md](../../../rust/crates/domains/payables/PAYABLES-DESIGN.md) · [PAYMENTS-DESIGN.md](../../../rust/crates/domains/payments/PAYMENTS-DESIGN.md)

**Typed input / prestate:** OriginalBillReceipt AuthorizedCreditDoc NewOp

**Decision / exact output:** Preserve source and post approved correction under bill lineage

**Qualification and no-effect condition:** Cannot amend P1 estimate with supplier credit

**Legacy compatibility:** Keep current creditor movement replay separate from protected invoice and accrual matching.

## Acceptance cases

### B080-bill-supplier-credit-correction-01: control

Apply the worked fixture (or this operation’s typed positive example); verify exact output and owner evidence.

### B080-bill-supplier-credit-correction-02: scope

Change the Book, service obligation or evidence-owner scope alone; reject a request that crosses its permitted boundary.

### B080-bill-supplier-credit-correction-03: currency

Perturb currency or required money/evidence identity without changing the amount; ensure unrelated numbers cannot qualify.

### B080-bill-supplier-credit-correction-04: boundary

Exercise the effective date immediately before and at an interval end, or the applicable revision boundary.

### B080-bill-supplier-credit-correction-05: missing-evidence

Remove a required receipt or completeness fact; no certification or silent zero.

### B080-bill-supplier-credit-correction-06: known-zero

Supply explicit valid zero and demonstrate it is not confused with missing evidence.

### B080-bill-supplier-credit-correction-07: exact-replay

Repeat identical identity and digest; no new effect.

### B080-bill-supplier-credit-correction-08: changed-replay

Reuse the identity for changed input; no overwrite or reuse of unchanged output.

### B080-bill-supplier-credit-correction-09: interleaving

Race a period fence, same-coverage recognition or reversal; prove exactly one eligible mutation or a stable read.

### B080-bill-supplier-credit-correction-10: interruption

Interrupt before publication or after possible publication; resolve from original identity, never duplicate.

### B080-bill-supplier-credit-correction-11: legacy

Compare original route and stored historical representation; no silent reinterpretation.

### B080-bill-supplier-credit-correction-12: owner-isolation

Assert no outbound payment from any operation; assert no accounting effects from draft, schedule, matching proposal or report. Posting operations are limited to their declared journal.
