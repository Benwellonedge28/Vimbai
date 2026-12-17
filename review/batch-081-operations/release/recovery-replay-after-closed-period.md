# Recovery replay after closed period

**Design contract, synthetic, NotRun.** [Handoff](../../BATCH-081-PREPAID-SERVICE-HANDOFF.md) · [Source trace](../../BATCH-081-SOURCE-TRACE.md).

**Scope and design owners:** [LEDGER-SERVICES-DESIGN.md](../../../rust/crates/kernel/ledger-services/LEDGER-SERVICES-DESIGN.md) · [OFFLINE-SYNC-DESIGN.md](../../../rust/crates/platform/offline-sync/OFFLINE-SYNC-DESIGN.md)

**Typed input / prestate:** PreviouslyCommittedReceipt SameOperation NowClosed

**Decision / exact output:** Allow authorized read of prior durable result without reproposing

**Qualification and no-effect condition:** New operation into closed period rejects

**Legacy compatibility:** Keep both legacy release paths; do not certify the separate marker update as atomic posting or change closed-period behavior.

## Acceptance cases

### B081-release-recovery-replay-after-closed-period-01: control

Apply the worked fixture (or this operation’s typed positive example); verify exact output and owner evidence.

### B081-release-recovery-replay-after-closed-period-02: scope

Change the Book, service obligation or evidence-owner scope alone; reject a request that crosses its permitted boundary.

### B081-release-recovery-replay-after-closed-period-03: currency

Perturb currency or required money/evidence identity without changing the amount; ensure unrelated numbers cannot qualify.

### B081-release-recovery-replay-after-closed-period-04: boundary

Exercise the effective date immediately before and at an interval end, or the applicable revision boundary.

### B081-release-recovery-replay-after-closed-period-05: missing-evidence

Remove a required receipt or completeness fact; no certification or silent zero.

### B081-release-recovery-replay-after-closed-period-06: known-zero

Supply explicit valid zero and demonstrate it is not confused with missing evidence.

### B081-release-recovery-replay-after-closed-period-07: exact-replay

Repeat identical identity and digest; no new effect.

### B081-release-recovery-replay-after-closed-period-08: changed-replay

Reuse the identity for changed input; no overwrite or reuse of unchanged output.

### B081-release-recovery-replay-after-closed-period-09: interleaving

Race a period fence, a competing release or cancellation; prove exactly one eligible mutation or a stable read.

### B081-release-recovery-replay-after-closed-period-10: interruption

Interrupt before publication or after possible publication; resolve from original identity, never duplicate.

### B081-release-recovery-replay-after-closed-period-11: legacy

Compare original route and stored historical representation; no silent reinterpretation.

### B081-release-recovery-replay-after-closed-period-12: owner-isolation

Assert no outbound payment from any operation; assert no accounting effects from draft, schedule, cancellation alone, external observation or report. Posting operations are limited to their declared journal.
