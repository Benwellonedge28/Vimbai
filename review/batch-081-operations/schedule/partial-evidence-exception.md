# Partial evidence exception

**Design contract, synthetic, NotRun.** [Handoff](../../BATCH-081-PREPAID-SERVICE-HANDOFF.md) · [Source trace](../../BATCH-081-SOURCE-TRACE.md).

**Scope and design owners:** [CALCULATIONS-DESIGN.md](../../../rust/crates/calculations/CALCULATIONS-DESIGN.md) · [AUTOMATION-DESIGN.md](../../../rust/crates/domains/automation/AUTOMATION-DESIGN.md)

**Typed input / prestate:** PeriodSlice CoverageFraction PolicyRev

**Decision / exact output:** Separate unresolved partial coverage for review in initial whole-slice profile

**Qualification and no-effect condition:** Do not auto-prorate amounts

**Legacy compatibility:** Preserve stored legacy schedules and historical release amounts; new exact profile does not rewrite earlier data.

## Acceptance cases

### B081-schedule-partial-evidence-exception-01: control

Apply the worked fixture (or this operation’s typed positive example); verify exact output and owner evidence.

### B081-schedule-partial-evidence-exception-02: scope

Change the Book, service obligation or evidence-owner scope alone; reject a request that crosses its permitted boundary.

### B081-schedule-partial-evidence-exception-03: currency

Perturb currency or required money/evidence identity without changing the amount; ensure unrelated numbers cannot qualify.

### B081-schedule-partial-evidence-exception-04: boundary

Exercise the effective date immediately before and at an interval end, or the applicable revision boundary.

### B081-schedule-partial-evidence-exception-05: missing-evidence

Remove a required receipt or completeness fact; no certification or silent zero.

### B081-schedule-partial-evidence-exception-06: known-zero

Supply explicit valid zero and demonstrate it is not confused with missing evidence.

### B081-schedule-partial-evidence-exception-07: exact-replay

Repeat identical identity and digest; no new effect.

### B081-schedule-partial-evidence-exception-08: changed-replay

Reuse the identity for changed input; no overwrite or reuse of unchanged output.

### B081-schedule-partial-evidence-exception-09: interleaving

Race a period fence, a competing release or cancellation; prove exactly one eligible mutation or a stable read.

### B081-schedule-partial-evidence-exception-10: interruption

Interrupt before publication or after possible publication; resolve from original identity, never duplicate.

### B081-schedule-partial-evidence-exception-11: legacy

Compare original route and stored historical representation; no silent reinterpretation.

### B081-schedule-partial-evidence-exception-12: owner-isolation

Assert no outbound payment from any operation; assert no accounting effects from draft, schedule, cancellation alone, external observation or report. Posting operations are limited to their declared journal.
