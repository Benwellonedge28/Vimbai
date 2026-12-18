# Residual carrying value

**Design contract, synthetic, NotRun.** [Handoff](../../BATCH-081-PREPAID-SERVICE-HANDOFF.md) · [Source trace](../../BATCH-081-SOURCE-TRACE.md).

**Scope and design owners:** [REPORTING-DESIGN.md](../../../rust/crates/domains/reporting/REPORTING-DESIGN.md) · [AUDIT-DESIGN.md](../../../rust/crates/domains/audit/AUDIT-DESIGN.md)

**Typed input / prestate:** F1 P1 P2 SameWatermark Completeness

**Decision / exact output:** Report asset33.33 and released66.67

**Qualification and no-effect condition:** Missing receipt not substituted by scheduled amount

**Legacy compatibility:** Preserve current list and reports while a new evidence-qualified cut keeps projected and posted figures distinct.

## Acceptance cases

### B081-report-residual-carrying-value-01: control

Apply the worked fixture (or this operation’s typed positive example); verify exact output and owner evidence.

### B081-report-residual-carrying-value-02: scope

Change the Book, service obligation or evidence-owner scope alone; reject a request that crosses its permitted boundary.

### B081-report-residual-carrying-value-03: currency

Perturb currency or required money/evidence identity without changing the amount; ensure unrelated numbers cannot qualify.

### B081-report-residual-carrying-value-04: boundary

Exercise the effective date immediately before and at an interval end, or the applicable revision boundary.

### B081-report-residual-carrying-value-05: missing-evidence

Remove a required receipt or completeness fact; no certification or silent zero.

### B081-report-residual-carrying-value-06: known-zero

Supply explicit valid zero and demonstrate it is not confused with missing evidence.

### B081-report-residual-carrying-value-07: exact-replay

Repeat identical identity and digest; no new effect.

### B081-report-residual-carrying-value-08: changed-replay

Reuse the identity for changed input; no overwrite or reuse of unchanged output.

### B081-report-residual-carrying-value-09: interleaving

Race a period fence, a competing release or cancellation; prove exactly one eligible mutation or a stable read.

### B081-report-residual-carrying-value-10: interruption

Interrupt before publication or after possible publication; resolve from original identity, never duplicate.

### B081-report-residual-carrying-value-11: legacy

Compare original route and stored historical representation; no silent reinterpretation.

### B081-report-residual-carrying-value-12: owner-isolation

Assert no outbound payment from any operation; assert no accounting effects from draft, schedule, cancellation alone, external observation or report. Posting operations are limited to their declared journal.
