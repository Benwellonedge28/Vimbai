# Verify right-of-use asset identity

**Design contract, synthetic, NotRun.** [Handoff](../../BATCH-074-LEASE-SCHEDULES-HANDOFF.md) · [Source trace](../../BATCH-074-SOURCE-TRACE.md).

**Scope and design owners:** [lease_termination.rs.md](../../../rust/crates/domains/assets/src/lease_termination.rs.md) · [ASSETS-DESIGN.md](../../../rust/crates/domains/assets/ASSETS-DESIGN.md) · [periods.rs.md](../../../rust/crates/domains/accounting/src/periods.rs.md)

**Typed input / prestate:** LeaseId, LinkedROUAssetId, AssetOwnerCut

**Decision / exact output:** Scoped link or missing proof

**Qualification and no-effect condition:** No creating asset based on remaining liability

**Legacy compatibility:** Keep asset register IDs

## Acceptance cases

### B074-amend-verify-right-of-use-asset-identity-01: control

Verify immutable lease terms, exact scheduled installment components, actual bank observation and independently posted carrying state.

### B074-amend-verify-right-of-use-asset-identity-02: scope

Substitute different Book, legal party, lease, asset, due slot, bank account or currency while retaining similar values. No unsupported joins.

### B074-amend-verify-right-of-use-asset-identity-03: weak-proof

Replace required owner evidence with price estimate, schedule label, invoice, callback or journal-shaped DTO. Do not promote.

### B074-amend-verify-right-of-use-asset-identity-04: boundary

Use missing or zero component, one minor-unit conflict, date cutoff, closed period or absent prior interest proof as applicable. No guessing or clipping.

### B074-amend-verify-right-of-use-asset-identity-05: replay

Replay original scoped identity then edited digest. Do not create second installment, debit use, adjustment or journal.

### B074-amend-verify-right-of-use-asset-identity-06: interleaving

Reorder amendment, installment planning, actual debit and posting, or two competing admissions. Keep versions and earlier cuts immutable.

### B074-amend-verify-right-of-use-asset-identity-07: interruption

Interrupt before and after possible commit, resolve original key/digest under current access rather than fresh operation or speculative reversal.

### B074-amend-verify-right-of-use-asset-identity-08: legacy

Retain exact old responses and source aliases; do not reinterpret cash-flow schedules, accruals or termination proposals as verified settlement.

### B074-amend-verify-right-of-use-asset-identity-09: economic-isolation

Verify no payout, waiver, interest double-counting, automatic termination, reopened fiscal period or posting inferred from a schedule.
