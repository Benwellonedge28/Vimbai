# Final ordinary release

**Design contract, synthetic, NotRun.** [Handoff](../../BATCH-081-PREPAID-SERVICE-HANDOFF.md) · [Source trace](../../BATCH-081-SOURCE-TRACE.md).

**Scope and design owners:** [LEDGER-SERVICES-DESIGN.md](../../../rust/crates/kernel/ledger-services/LEDGER-SERVICES-DESIGN.md) · [OFFLINE-SYNC-DESIGN.md](../../../rust/crates/platform/offline-sync/OFFLINE-SYNC-DESIGN.md)

**Typed input / prestate:** F1 PriorReleased66.67 P3Eligible

**Decision / exact output:** Post33.33; carry0 expense100 exactly

**Qualification and no-effect condition:** Cancellation or insufficient carry blocks

**Legacy compatibility:** Keep both legacy release paths; do not certify the separate marker update as atomic posting or change closed-period behavior.

## Acceptance cases

### B081-release-final-ordinary-release-01: control

Apply the worked fixture (or this operation’s typed positive example); verify exact output and owner evidence.

### B081-release-final-ordinary-release-02: scope

Change the Book, service obligation or evidence-owner scope alone; reject a request that crosses its permitted boundary.

### B081-release-final-ordinary-release-03: currency

Perturb currency or required money/evidence identity without changing the amount; ensure unrelated numbers cannot qualify.

### B081-release-final-ordinary-release-04: boundary

Exercise the effective date immediately before and at an interval end, or the applicable revision boundary.

### B081-release-final-ordinary-release-05: missing-evidence

Remove a required receipt or completeness fact; no certification or silent zero.

### B081-release-final-ordinary-release-06: known-zero

Supply explicit valid zero and demonstrate it is not confused with missing evidence.

### B081-release-final-ordinary-release-07: exact-replay

Repeat identical identity and digest; no new effect.

### B081-release-final-ordinary-release-08: changed-replay

Reuse the identity for changed input; no overwrite or reuse of unchanged output.

### B081-release-final-ordinary-release-09: interleaving

Race a period fence, a competing release or cancellation; prove exactly one eligible mutation or a stable read.

### B081-release-final-ordinary-release-10: interruption

Interrupt before publication or after possible publication; resolve from original identity, never duplicate.

### B081-release-final-ordinary-release-11: legacy

Compare original route and stored historical representation; no silent reinterpretation.

### B081-release-final-ordinary-release-12: owner-isolation

Assert no outbound payment from any operation; assert no accounting effects from draft, schedule, cancellation alone, external observation or report. Posting operations are limited to their declared journal.
