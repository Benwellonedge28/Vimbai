# Propose accrued branch journal

**Design contract, synthetic, NotRun.** [Handoff](../../BATCH-074-LEASE-SCHEDULES-HANDOFF.md) · [Source trace](../../BATCH-074-SOURCE-TRACE.md).

**Scope and design owners:** [ACCOUNTING-DESIGN.md](../../../rust/crates/domains/accounting/ACCOUNTING-DESIGN.md) · [accruals.rs.md](../../../rust/crates/domains/accounting/src/accruals.rs.md) · [LEDGER-SERVICES-DESIGN.md](../../../rust/crates/kernel/ledger-services/LEDGER-SERVICES-DESIGN.md)

**Typed input / prestate:** Lease carrying300, QualifiedDebit110, AccruedInterest10

**Decision / exact output:** Dr liability100 and accrued interest payable10, Cr Bank110 candidate

**Qualification and no-effect condition:** Prior eligible accrual and remaining capacity required

**Legacy compatibility:** Keep original expense journal

## Acceptance cases

### B074-liab-propose-accrued-branch-journal-01: control

Verify immutable lease terms, exact scheduled installment components, actual bank observation and independently posted carrying state.

### B074-liab-propose-accrued-branch-journal-02: scope

Substitute different Book, legal party, lease, asset, due slot, bank account or currency while retaining similar values. No unsupported joins.

### B074-liab-propose-accrued-branch-journal-03: weak-proof

Replace required owner evidence with price estimate, schedule label, invoice, callback or journal-shaped DTO. Do not promote.

### B074-liab-propose-accrued-branch-journal-04: boundary

Use missing or zero component, one minor-unit conflict, date cutoff, closed period or absent prior interest proof as applicable. No guessing or clipping.

### B074-liab-propose-accrued-branch-journal-05: replay

Replay original scoped identity then edited digest. Do not create second installment, debit use, adjustment or journal.

### B074-liab-propose-accrued-branch-journal-06: interleaving

Reorder amendment, installment planning, actual debit and posting, or two competing admissions. Keep versions and earlier cuts immutable.

### B074-liab-propose-accrued-branch-journal-07: interruption

Interrupt before and after possible commit, resolve original key/digest under current access rather than fresh operation or speculative reversal.

### B074-liab-propose-accrued-branch-journal-08: legacy

Retain exact old responses and source aliases; do not reinterpret cash-flow schedules, accruals or termination proposals as verified settlement.

### B074-liab-propose-accrued-branch-journal-09: economic-isolation

Verify no payout, waiver, interest double-counting, automatic termination, reopened fiscal period or posting inferred from a schedule.
