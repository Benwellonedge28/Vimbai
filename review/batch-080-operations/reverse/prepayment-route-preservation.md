# Prepayment route preservation

**Design contract, synthetic, NotRun.** [Handoff](../../BATCH-080-ACCRUAL-REVERSAL-HANDOFF.md) · [Source trace](../../BATCH-080-SOURCE-TRACE.md).

**Scope and design owners:** [LEDGER-SERVICES-DESIGN.md](../../../rust/crates/kernel/ledger-services/LEDGER-SERVICES-DESIGN.md) · [AUTOMATION-DESIGN.md](../../../rust/crates/domains/automation/AUTOMATION-DESIGN.md)

**Typed input / prestate:** LegacyPrepaymentRef ReleaseHistory CurrentRoute

**Decision / exact output:** Leave release timing, cash recording and remainder allocation intact

**Qualification and no-effect condition:** Cannot route released asset via accrued-liability reversal

**Legacy compatibility:** Preserve both legacy backend paths and prepayments. Do not certify two-step backend fallback as atomic.

## Acceptance cases

### B080-reverse-prepayment-route-preservation-01: control

Apply the worked fixture (or this operation’s typed positive example); verify exact output and owner evidence.

### B080-reverse-prepayment-route-preservation-02: scope

Change the Book, service obligation or evidence-owner scope alone; reject a request that crosses its permitted boundary.

### B080-reverse-prepayment-route-preservation-03: currency

Perturb currency or required money/evidence identity without changing the amount; ensure unrelated numbers cannot qualify.

### B080-reverse-prepayment-route-preservation-04: boundary

Exercise the effective date immediately before and at an interval end, or the applicable revision boundary.

### B080-reverse-prepayment-route-preservation-05: missing-evidence

Remove a required receipt or completeness fact; no certification or silent zero.

### B080-reverse-prepayment-route-preservation-06: known-zero

Supply explicit valid zero and demonstrate it is not confused with missing evidence.

### B080-reverse-prepayment-route-preservation-07: exact-replay

Repeat identical identity and digest; no new effect.

### B080-reverse-prepayment-route-preservation-08: changed-replay

Reuse the identity for changed input; no overwrite or reuse of unchanged output.

### B080-reverse-prepayment-route-preservation-09: interleaving

Race a period fence, same-coverage recognition or reversal; prove exactly one eligible mutation or a stable read.

### B080-reverse-prepayment-route-preservation-10: interruption

Interrupt before publication or after possible publication; resolve from original identity, never duplicate.

### B080-reverse-prepayment-route-preservation-11: legacy

Compare original route and stored historical representation; no silent reinterpretation.

### B080-reverse-prepayment-route-preservation-12: owner-isolation

Assert no outbound payment from any operation; assert no accounting effects from draft, schedule, matching proposal or report. Posting operations are limited to their declared journal.
