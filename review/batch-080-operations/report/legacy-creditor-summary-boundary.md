# Legacy creditor summary boundary

**Design contract, synthetic, NotRun.** [Handoff](../../BATCH-080-ACCRUAL-REVERSAL-HANDOFF.md) · [Source trace](../../BATCH-080-SOURCE-TRACE.md).

**Scope and design owners:** [REPORTING-DESIGN.md](../../../rust/crates/domains/reporting/REPORTING-DESIGN.md) · [AUDIT-DESIGN.md](../../../rust/crates/domains/audit/AUDIT-DESIGN.md)

**Typed input / prestate:** LedgerRows MovementTypes Watermark

**Decision / exact output:** Keep current replay representation separate from cross-period certification

**Qualification and no-effect condition:** Replayed total is not a payout or estimate proof

**Legacy compatibility:** Preserve existing views and responses. A legacy list or status is not a cut-qualified accounting snapshot.

## Acceptance cases

### B080-report-legacy-creditor-summary-boundary-01: control

Apply the worked fixture (or this operation’s typed positive example); verify exact output and owner evidence.

### B080-report-legacy-creditor-summary-boundary-02: scope

Change the Book, service obligation or evidence-owner scope alone; reject a request that crosses its permitted boundary.

### B080-report-legacy-creditor-summary-boundary-03: currency

Perturb currency or required money/evidence identity without changing the amount; ensure unrelated numbers cannot qualify.

### B080-report-legacy-creditor-summary-boundary-04: boundary

Exercise the effective date immediately before and at an interval end, or the applicable revision boundary.

### B080-report-legacy-creditor-summary-boundary-05: missing-evidence

Remove a required receipt or completeness fact; no certification or silent zero.

### B080-report-legacy-creditor-summary-boundary-06: known-zero

Supply explicit valid zero and demonstrate it is not confused with missing evidence.

### B080-report-legacy-creditor-summary-boundary-07: exact-replay

Repeat identical identity and digest; no new effect.

### B080-report-legacy-creditor-summary-boundary-08: changed-replay

Reuse the identity for changed input; no overwrite or reuse of unchanged output.

### B080-report-legacy-creditor-summary-boundary-09: interleaving

Race a period fence, same-coverage recognition or reversal; prove exactly one eligible mutation or a stable read.

### B080-report-legacy-creditor-summary-boundary-10: interruption

Interrupt before publication or after possible publication; resolve from original identity, never duplicate.

### B080-report-legacy-creditor-summary-boundary-11: legacy

Compare original route and stored historical representation; no silent reinterpretation.

### B080-report-legacy-creditor-summary-boundary-12: owner-isolation

Assert no outbound payment from any operation; assert no accounting effects from draft, schedule, matching proposal or report. Posting operations are limited to their declared journal.
