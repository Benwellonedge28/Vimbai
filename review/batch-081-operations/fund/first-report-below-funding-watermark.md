# First report below funding watermark

**Design contract, synthetic, NotRun.** [Handoff](../../BATCH-081-PREPAID-SERVICE-HANDOFF.md) · [Source trace](../../BATCH-081-SOURCE-TRACE.md).

**Scope and design owners:** [ACCOUNTING-DESIGN.md](../../../rust/crates/domains/accounting/ACCOUNTING-DESIGN.md) · [BANKING-DESIGN.md](../../../rust/crates/domains/banking/BANKING-DESIGN.md)

**Typed input / prestate:** ReportCut FundingCommit

**Decision / exact output:** Show no certified funded asset from excluded F1

**Qualification and no-effect condition:** Never substitute future evidence for original cut

**Legacy compatibility:** Retain existing record_prepayment behavior and funding evidence paths. Linking an already posted journal is opt-in and cannot duplicate cash.

## Acceptance cases

### B081-fund-first-report-below-funding-watermark-01: control

Apply the worked fixture (or this operation’s typed positive example); verify exact output and owner evidence.

### B081-fund-first-report-below-funding-watermark-02: scope

Change the Book, service obligation or evidence-owner scope alone; reject a request that crosses its permitted boundary.

### B081-fund-first-report-below-funding-watermark-03: currency

Perturb currency or required money/evidence identity without changing the amount; ensure unrelated numbers cannot qualify.

### B081-fund-first-report-below-funding-watermark-04: boundary

Exercise the effective date immediately before and at an interval end, or the applicable revision boundary.

### B081-fund-first-report-below-funding-watermark-05: missing-evidence

Remove a required receipt or completeness fact; no certification or silent zero.

### B081-fund-first-report-below-funding-watermark-06: known-zero

Supply explicit valid zero and demonstrate it is not confused with missing evidence.

### B081-fund-first-report-below-funding-watermark-07: exact-replay

Repeat identical identity and digest; no new effect.

### B081-fund-first-report-below-funding-watermark-08: changed-replay

Reuse the identity for changed input; no overwrite or reuse of unchanged output.

### B081-fund-first-report-below-funding-watermark-09: interleaving

Race a period fence, a competing release or cancellation; prove exactly one eligible mutation or a stable read.

### B081-fund-first-report-below-funding-watermark-10: interruption

Interrupt before publication or after possible publication; resolve from original identity, never duplicate.

### B081-fund-first-report-below-funding-watermark-11: legacy

Compare original route and stored historical representation; no silent reinterpretation.

### B081-fund-first-report-below-funding-watermark-12: owner-isolation

Assert no outbound payment from any operation; assert no accounting effects from draft, schedule, cancellation alone, external observation or report. Posting operations are limited to their declared journal.
