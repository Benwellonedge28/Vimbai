# Match debit to installment

**Design contract, synthetic, NotRun.** [Handoff](../../BATCH-074-LEASE-SCHEDULES-HANDOFF.md) · [Source trace](../../BATCH-074-SOURCE-TRACE.md).

**Scope and design owners:** [REPORTING-DESIGN.md](../../../rust/crates/domains/reporting/REPORTING-DESIGN.md) · [AUDIT-DESIGN.md](../../../rust/crates/domains/audit/AUDIT-DESIGN.md) · [PLATFORM-EVENTS-DESIGN.md](../../../rust/crates/platform/events/PLATFORM-EVENTS-DESIGN.md)

**Typed input / prestate:** Qualified debit110, exact SlotKey, terms and caps

**Decision / exact output:** Attributed USD110 once

**Qualification and no-effect condition:** No inferred prior interest accrual or closed period

**Legacy compatibility:** Keep both identities

## Acceptance cases

### B074-bridge-match-debit-to-installment-01: control

Verify immutable lease terms, exact scheduled installment components, actual bank observation and independently posted carrying state.

### B074-bridge-match-debit-to-installment-02: scope

Substitute different Book, legal party, lease, asset, due slot, bank account or currency while retaining similar values. No unsupported joins.

### B074-bridge-match-debit-to-installment-03: weak-proof

Replace required owner evidence with price estimate, schedule label, invoice, callback or journal-shaped DTO. Do not promote.

### B074-bridge-match-debit-to-installment-04: boundary

Use missing or zero component, one minor-unit conflict, date cutoff, closed period or absent prior interest proof as applicable. No guessing or clipping.

### B074-bridge-match-debit-to-installment-05: replay

Replay original scoped identity then edited digest. Do not create second installment, debit use, adjustment or journal.

### B074-bridge-match-debit-to-installment-06: interleaving

Reorder amendment, installment planning, actual debit and posting, or two competing admissions. Keep versions and earlier cuts immutable.

### B074-bridge-match-debit-to-installment-07: interruption

Interrupt before and after possible commit, resolve original key/digest under current access rather than fresh operation or speculative reversal.

### B074-bridge-match-debit-to-installment-08: legacy

Retain exact old responses and source aliases; do not reinterpret cash-flow schedules, accruals or termination proposals as verified settlement.

### B074-bridge-match-debit-to-installment-09: economic-isolation

Verify no payout, waiver, interest double-counting, automatic termination, reopened fiscal period or posting inferred from a schedule.
