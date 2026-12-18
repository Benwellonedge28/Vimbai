# Create recovery journal proposal

**Design contract, synthetic, NotRun.** [Handoff](../../BATCH-073-RECEIVABLES-LOSS-RECOVERY-HANDOFF.md) · [Source trace](../../BATCH-073-SOURCE-TRACE.md).

**Scope and design owners:** [bad_debts.rs.md](../../../rust/crates/domains/receivables/src/bad_debts.rs.md) · [BANKING-DESIGN.md](../../../rust/crates/domains/banking/BANKING-DESIGN.md) · [PAYMENTS-DESIGN.md](../../../rust/crates/domains/payments/PAYMENTS-DESIGN.md)

**Typed input / prestate:** MatchedUSD5 AccountingPolicyRev FiscalFence

**Decision / exact output:** Independent policy candidate; operational AR stays70

**Qualification and no-effect condition:** Only Ledger receipt proves posting

**Legacy compatibility:** Keep linked writeoff journal

## Acceptance cases

### B073-bank-create-recovery-journal-proposal-01: control

Run exact scoped contract and compare gross AR, posted allowance, authorized write-off and recovery separately.

### B073-bank-create-recovery-journal-proposal-02: scope

Substitute a different Book, debtor, invoice, allowance pool, recovery account or period. No mixed scope or private existence leak.

### B073-bank-create-recovery-journal-proposal-03: weak-proof

Substitute aging label, reserve proposal, Bank notice, posted-like DTO or collection status for required authoritative proof.

### B073-bank-create-recovery-journal-proposal-04: boundary

Use exact cap and one minor unit beyond, absent due date or zero-movement allowance as applicable. No implicit clipping, default or double charge.

### B073-bank-create-recovery-journal-proposal-05: replay

Replay unchanged scoped command, then altered digest. No duplicate use of allowance, balance or recovery credit.

### B073-bank-create-recovery-journal-proposal-06: interleaving

Race write-off with active collection, competing allowance or later cash recovery and check durable order and old-cut invariants.

### B073-bank-create-recovery-journal-proposal-07: interruption

Interrupt before/after possible commit; use exact original identity to resolve outcome rather than fresh command or inferred reversal.

### B073-bank-create-recovery-journal-proposal-08: legacy

Preserve existing age fallback, recovery rules and direct write-off path only as compatibility; not automatic pilot authority.

### B073-bank-create-recovery-journal-proposal-09: economic-isolation

No automatic forgiveness, outreach, cash movement, AR reopening, revenue or posting from risk label, write-off or recovery observation.
