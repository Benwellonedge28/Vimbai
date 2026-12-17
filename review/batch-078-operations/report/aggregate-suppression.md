# Aggregate suppression

**Design contract, synthetic, NotRun.** [Handoff](../../BATCH-078-CASH-FORECAST-HANDOFF.md) · [Source trace](../../BATCH-078-SOURCE-TRACE.md).

**Scope and design owners:** [REPORTING-DESIGN.md](../../../rust/crates/domains/reporting/REPORTING-DESIGN.md) · [BOOKS-DESIGN.md](../../../rust/crates/platform/books/BOOKS-DESIGN.md) · [OFFLINE-SYNC-DESIGN.md](../../../rust/crates/platform/offline-sync/OFFLINE-SYNC-DESIGN.md)

**Typed input / prestate:** Scope SourceVisibility RunId

**Decision / exact output:** Suppress nonauthorized aggregate

**Qualification and no-effect condition:** Do not display partial data as full scope

**Legacy compatibility:** Keep legacy report and dashboard responses; returning an envelope is not evidence of a published forecast artifact.

## Acceptance cases

### B078-report-aggregate-suppression-01: control

Apply the worked fixture (or this operation’s typed positive example); verify exact output and owner evidence.

### B078-report-aggregate-suppression-02: scope

Change Book or account perimeter alone; do not read, reuse, or publish the original result for the new scope.

### B078-report-aggregate-suppression-03: currency

Perturb currency or required valuation identity without changing the amount; ensure unrelated numbers cannot qualify.

### B078-report-aggregate-suppression-04: boundary

Exercise the effective date immediately before and at an interval end, or the applicable revision boundary.

### B078-report-aggregate-suppression-05: missing-evidence

Remove a required receipt or completeness fact; no certification or silent zero.

### B078-report-aggregate-suppression-06: known-zero

Supply explicit valid zero and demonstrate it is not confused with missing evidence.

### B078-report-aggregate-suppression-07: exact-replay

Repeat identical identity and digest; no new effect.

### B078-report-aggregate-suppression-08: changed-replay

Reuse the identity for changed input; no overwrite or reuse of unchanged output.

### B078-report-aggregate-suppression-09: interleaving

Race a successor revision or cut advancement; ensure snapshots do not mix versions.

### B078-report-aggregate-suppression-10: interruption

Interrupt before publication or after possible publication; resolve from original identity, never duplicate.

### B078-report-aggregate-suppression-11: legacy

Compare original route and stored historical representation; no silent reinterpretation.

### B078-report-aggregate-suppression-12: owner-isolation

Assert no payment, settlement, cash posting or accounting mutation from this design operation.
