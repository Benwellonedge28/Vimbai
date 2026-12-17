# Mixed backend capability

**Design contract, synthetic, NotRun.** [Handoff](../../BATCH-080-ACCRUAL-REVERSAL-HANDOFF.md) · [Source trace](../../BATCH-080-SOURCE-TRACE.md).

**Scope and design owners:** [BOOKS-DESIGN.md](../../../rust/crates/platform/books/BOOKS-DESIGN.md) · [OFFLINE-SYNC-DESIGN.md](../../../rust/crates/platform/offline-sync/OFFLINE-SYNC-DESIGN.md)

**Typed input / prestate:** Book GraphCapability AtomicReceipts

**Decision / exact output:** Advertise new profile only if runtime authority supports atomic receipts

**Qualification and no-effect condition:** Compatibility backend stays review-only on protected route

**Legacy compatibility:** Preserve accrual and reversal identities, legacy markers and prepayment release records.

## Acceptance cases

### B080-migrate-mixed-backend-capability-01: control

Apply the worked fixture (or this operation’s typed positive example); verify exact output and owner evidence.

### B080-migrate-mixed-backend-capability-02: scope

Change the Book, service obligation or evidence-owner scope alone; reject a request that crosses its permitted boundary.

### B080-migrate-mixed-backend-capability-03: currency

Perturb currency or required money/evidence identity without changing the amount; ensure unrelated numbers cannot qualify.

### B080-migrate-mixed-backend-capability-04: boundary

Exercise the effective date immediately before and at an interval end, or the applicable revision boundary.

### B080-migrate-mixed-backend-capability-05: missing-evidence

Remove a required receipt or completeness fact; no certification or silent zero.

### B080-migrate-mixed-backend-capability-06: known-zero

Supply explicit valid zero and demonstrate it is not confused with missing evidence.

### B080-migrate-mixed-backend-capability-07: exact-replay

Repeat identical identity and digest; no new effect.

### B080-migrate-mixed-backend-capability-08: changed-replay

Reuse the identity for changed input; no overwrite or reuse of unchanged output.

### B080-migrate-mixed-backend-capability-09: interleaving

Race a period fence, same-coverage recognition or reversal; prove exactly one eligible mutation or a stable read.

### B080-migrate-mixed-backend-capability-10: interruption

Interrupt before publication or after possible publication; resolve from original identity, never duplicate.

### B080-migrate-mixed-backend-capability-11: legacy

Compare original route and stored historical representation; no silent reinterpretation.

### B080-migrate-mixed-backend-capability-12: owner-isolation

Assert no outbound payment from any operation; assert no accounting effects from draft, schedule, matching proposal or report. Posting operations are limited to their declared journal.
