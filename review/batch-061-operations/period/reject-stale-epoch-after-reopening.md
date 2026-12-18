# Reject stale epoch after reopening

**Design contract, synthetic, NotRun.** [Handoff](../../BATCH-061-FISCAL-CLOSE-HANDOFF.md) · [Source trace](../../BATCH-061-SOURCE-TRACE.md).

**Scope and design owners:** [ACCOUNTING-DESIGN.md](../../../rust/crates/domains/accounting/ACCOUNTING-DESIGN.md) · [periods.rs.md](../../../rust/crates/domains/accounting/src/periods.rs.md) · [period_access.rs.md](../../../rust/crates/domains/security/src/ledger_security/period_access.rs.md)

**Typed input / prestate:** P1Id, OldEpoch, PreCloseCommand

**Decision / exact output:** StalePeriodFence

**Qualification and no-effect condition:** Reopen cannot revive queued writes

**Legacy compatibility:** Keep original rejection

## Acceptance cases

### B061-period-reject-stale-epoch-after-reopening-01: control

Run the exact typed operation on named P1/P2 cuts and check output plus the persisted owner receipt.

### B061-period-reject-stale-epoch-after-reopening-02: scope

Substitute different Book, legal entity, ledger account, period, report profile or currency with matching labels. No unauthorized state or disclosure.

### B061-period-reject-stale-epoch-after-reopening-03: missing-proof

Substitute balanced totals, soft close, report generated status, payment acknowledgement or an unrelated checklist for required owner evidence.

### B061-period-reject-stale-epoch-after-reopening-04: boundary

Use boundary dates, stale epoch, missing/signed/nonzero amount or one-minor-unit difference according to the typed contract. No hidden clipping or reopening.

### B061-period-reject-stale-epoch-after-reopening-05: replay

Replay the exact scoped identity, then change its digest. Check no duplicate balance correction, issue or fence transition.

### B061-period-reject-stale-epoch-after-reopening-06: interleaving

Exercise conflicting close and append, reopen and stale queue, or report and correction cuts. Neither published snapshots nor original journals are rewritten.

### B061-period-reject-stale-epoch-after-reopening-07: interrupted

Interrupt before or after possible commit; recover via original identity, cut and owner; unknown is not no-effect.

### B061-period-reject-stale-epoch-after-reopening-08: legacy

Capture pinned legacy behavior independently and retain response shape, rows, terms and IDs without upgrading evidence strength.

### B061-period-reject-stale-epoch-after-reopening-09: owner-isolation

Require independent evidence for fiscal close, journals, issued reports and bank/stock effects; no external send or unsupported reopening.
