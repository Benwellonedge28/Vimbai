# Reconcile closed installment snapshot

**Design contract, synthetic, NotRun.** [Handoff](../../BATCH-074-LEASE-SCHEDULES-HANDOFF.md) · [Source trace](../../BATCH-074-SOURCE-TRACE.md).

**Scope and design owners:** [ACCOUNTING-DESIGN.md](../../../rust/crates/domains/accounting/ACCOUNTING-DESIGN.md) · [accruals.rs.md](../../../rust/crates/domains/accounting/src/accruals.rs.md) · [LEDGER-SERVICES-DESIGN.md](../../../rust/crates/kernel/ledger-services/LEDGER-SERVICES-DESIGN.md)

**Typed input / prestate:** ScheduleRev, LedgerOps, BankAllocation, CommonCut

**Decision / exact output:** Due, observed and posted statuses independently

**Qualification and no-effect condition:** Exact zero alone not proof of close

**Legacy compatibility:** Keep prior snapshots

## Acceptance cases

### B074-liab-reconcile-closed-installment-snapshot-01: control

Verify immutable lease terms, exact scheduled installment components, actual bank observation and independently posted carrying state.

### B074-liab-reconcile-closed-installment-snapshot-02: scope

Substitute different Book, legal party, lease, asset, due slot, bank account or currency while retaining similar values. No unsupported joins.

### B074-liab-reconcile-closed-installment-snapshot-03: weak-proof

Replace required owner evidence with price estimate, schedule label, invoice, callback or journal-shaped DTO. Do not promote.

### B074-liab-reconcile-closed-installment-snapshot-04: boundary

Use missing or zero component, one minor-unit conflict, date cutoff, closed period or absent prior interest proof as applicable. No guessing or clipping.

### B074-liab-reconcile-closed-installment-snapshot-05: replay

Replay original scoped identity then edited digest. Do not create second installment, debit use, adjustment or journal.

### B074-liab-reconcile-closed-installment-snapshot-06: interleaving

Reorder amendment, installment planning, actual debit and posting, or two competing admissions. Keep versions and earlier cuts immutable.

### B074-liab-reconcile-closed-installment-snapshot-07: interruption

Interrupt before and after possible commit, resolve original key/digest under current access rather than fresh operation or speculative reversal.

### B074-liab-reconcile-closed-installment-snapshot-08: legacy

Retain exact old responses and source aliases; do not reinterpret cash-flow schedules, accruals or termination proposals as verified settlement.

### B074-liab-reconcile-closed-installment-snapshot-09: economic-isolation

Verify no payout, waiver, interest double-counting, automatic termination, reopened fiscal period or posting inferred from a schedule.
