# Deterministic equal allocation

**Design contract, synthetic, NotRun.** [Handoff](../../BATCH-081-PREPAID-SERVICE-HANDOFF.md) · [Source trace](../../BATCH-081-SOURCE-TRACE.md).

**Scope and design owners:** [CALCULATIONS-DESIGN.md](../../../rust/crates/calculations/CALCULATIONS-DESIGN.md) · [AUTOMATION-DESIGN.md](../../../rust/crates/domains/automation/AUTOMATION-DESIGN.md)

**Typed input / prestate:** USD10000Minor OrderedMonths P1 P2 P3 PolicyRev

**Decision / exact output:** Allocate 3334 3333 3333 with earliest remainder

**Qualification and no-effect condition:** Reject invalid periods or unsupported allocation basis

**Legacy compatibility:** Preserve stored legacy schedules and historical release amounts; new exact profile does not rewrite earlier data.

## Acceptance cases

### B081-schedule-deterministic-equal-allocation-01: control

Apply the worked fixture (or this operation’s typed positive example); verify exact output and owner evidence.

### B081-schedule-deterministic-equal-allocation-02: scope

Change the Book, service obligation or evidence-owner scope alone; reject a request that crosses its permitted boundary.

### B081-schedule-deterministic-equal-allocation-03: currency

Perturb currency or required money/evidence identity without changing the amount; ensure unrelated numbers cannot qualify.

### B081-schedule-deterministic-equal-allocation-04: boundary

Exercise the effective date immediately before and at an interval end, or the applicable revision boundary.

### B081-schedule-deterministic-equal-allocation-05: missing-evidence

Remove a required receipt or completeness fact; no certification or silent zero.

### B081-schedule-deterministic-equal-allocation-06: known-zero

Supply explicit valid zero and demonstrate it is not confused with missing evidence.

### B081-schedule-deterministic-equal-allocation-07: exact-replay

Repeat identical identity and digest; no new effect.

### B081-schedule-deterministic-equal-allocation-08: changed-replay

Reuse the identity for changed input; no overwrite or reuse of unchanged output.

### B081-schedule-deterministic-equal-allocation-09: interleaving

Race a period fence, a competing release or cancellation; prove exactly one eligible mutation or a stable read.

### B081-schedule-deterministic-equal-allocation-10: interruption

Interrupt before publication or after possible publication; resolve from original identity, never duplicate.

### B081-schedule-deterministic-equal-allocation-11: legacy

Compare original route and stored historical representation; no silent reinterpretation.

### B081-schedule-deterministic-equal-allocation-12: owner-isolation

Assert no outbound payment from any operation; assert no accounting effects from draft, schedule, cancellation alone, external observation or report. Posting operations are limited to their declared journal.
