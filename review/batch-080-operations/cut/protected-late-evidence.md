# Protected late evidence

**Design contract, synthetic, NotRun.** [Handoff](../../BATCH-080-ACCRUAL-REVERSAL-HANDOFF.md) · [Source trace](../../BATCH-080-SOURCE-TRACE.md).

**Scope and design owners:** [ACCOUNTING-DESIGN.md](../../../rust/crates/domains/accounting/ACCOUNTING-DESIGN.md) · [TAXATION-DESIGN.md](../../../rust/crates/domains/taxation/TAXATION-DESIGN.md)

**Typed input / prestate:** P1Close NewFacts ApprovedDisposition

**Decision / exact output:** Route to governed reopen or explicit open-period correction

**Qualification and no-effect condition:** Never take both paths or silently update frozen P1

**Legacy compatibility:** Keep existing record_accrual and closed-period behavior. New service-coverage proof is opt-in.

## Acceptance cases

### B080-cut-protected-late-evidence-01: control

Apply the worked fixture (or this operation’s typed positive example); verify exact output and owner evidence.

### B080-cut-protected-late-evidence-02: scope

Change the Book, service obligation or evidence-owner scope alone; reject a request that crosses its permitted boundary.

### B080-cut-protected-late-evidence-03: currency

Perturb currency or required money/evidence identity without changing the amount; ensure unrelated numbers cannot qualify.

### B080-cut-protected-late-evidence-04: boundary

Exercise the effective date immediately before and at an interval end, or the applicable revision boundary.

### B080-cut-protected-late-evidence-05: missing-evidence

Remove a required receipt or completeness fact; no certification or silent zero.

### B080-cut-protected-late-evidence-06: known-zero

Supply explicit valid zero and demonstrate it is not confused with missing evidence.

### B080-cut-protected-late-evidence-07: exact-replay

Repeat identical identity and digest; no new effect.

### B080-cut-protected-late-evidence-08: changed-replay

Reuse the identity for changed input; no overwrite or reuse of unchanged output.

### B080-cut-protected-late-evidence-09: interleaving

Race a period fence, same-coverage recognition or reversal; prove exactly one eligible mutation or a stable read.

### B080-cut-protected-late-evidence-10: interruption

Interrupt before publication or after possible publication; resolve from original identity, never duplicate.

### B080-cut-protected-late-evidence-11: legacy

Compare original route and stored historical representation; no silent reinterpretation.

### B080-cut-protected-late-evidence-12: owner-isolation

Assert no outbound payment from any operation; assert no accounting effects from draft, schedule, matching proposal or report. Posting operations are limited to their declared journal.
