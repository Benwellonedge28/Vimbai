# Attribute recovery specifically

**Design contract, synthetic, NotRun.** [Handoff](../../BATCH-073-RECEIVABLES-LOSS-RECOVERY-HANDOFF.md) · [Source trace](../../BATCH-073-SOURCE-TRACE.md).

**Scope and design owners:** [ACCOUNTING-DESIGN.md](../../../rust/crates/domains/accounting/ACCOUNTING-DESIGN.md) · [doubtful_debts.rs.md](../../../rust/crates/domains/accounting/src/doubtful_debts.rs.md) · [bad_debts.rs.md](../../../rust/crates/domains/accounting/src/bad_debts.rs.md)

**Typed input / prestate:** WrittenOffSliceId, RecoveryProofUSD5, QualifiedScope

**Decision / exact output:** Linked recovery5 candidate, remaining slice25

**Qualification and no-effect condition:** No ordinary AR allocation onto open70

**Legacy compatibility:** Keep historical write-off intact

## Acceptance cases

### B073-acct-attribute-recovery-specifically-01: control

Run exact scoped contract and compare gross AR, posted allowance, authorized write-off and recovery separately.

### B073-acct-attribute-recovery-specifically-02: scope

Substitute a different Book, debtor, invoice, allowance pool, recovery account or period. No mixed scope or private existence leak.

### B073-acct-attribute-recovery-specifically-03: weak-proof

Substitute aging label, reserve proposal, Bank notice, posted-like DTO or collection status for required authoritative proof.

### B073-acct-attribute-recovery-specifically-04: boundary

Use exact cap and one minor unit beyond, absent due date or zero-movement allowance as applicable. No implicit clipping, default or double charge.

### B073-acct-attribute-recovery-specifically-05: replay

Replay unchanged scoped command, then altered digest. No duplicate use of allowance, balance or recovery credit.

### B073-acct-attribute-recovery-specifically-06: interleaving

Race write-off with active collection, competing allowance or later cash recovery and check durable order and old-cut invariants.

### B073-acct-attribute-recovery-specifically-07: interruption

Interrupt before/after possible commit; use exact original identity to resolve outcome rather than fresh command or inferred reversal.

### B073-acct-attribute-recovery-specifically-08: legacy

Preserve existing age fallback, recovery rules and direct write-off path only as compatibility; not automatic pilot authority.

### B073-acct-attribute-recovery-specifically-09: economic-isolation

No automatic forgiveness, outreach, cash movement, AR reopening, revenue or posting from risk label, write-off or recovery observation.
