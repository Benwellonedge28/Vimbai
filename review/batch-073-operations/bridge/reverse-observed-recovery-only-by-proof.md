# Reverse observed recovery only by proof

**Design contract, synthetic, NotRun.** [Handoff](../../BATCH-073-RECEIVABLES-LOSS-RECOVERY-HANDOFF.md) · [Source trace](../../BATCH-073-SOURCE-TRACE.md).

**Scope and design owners:** [LEDGER-SERVICES-DESIGN.md](../../../rust/crates/kernel/ledger-services/LEDGER-SERVICES-DESIGN.md) · [PLATFORM-EVENTS-DESIGN.md](../../../rust/crates/platform/events/PLATFORM-EVENTS-DESIGN.md) · [COLLECTIONS.md](../../../rust/crates/platform/books/docs/COLLECTIONS.md)

**Typed input / prestate:** Independent later reversal, OriginalRecoveryRef, Scope

**Decision / exact output:** Corrective review and proposed successor

**Qualification and no-effect condition:** No deletion or silent reopening

**Legacy compatibility:** Earlier cuts retained

## Acceptance cases

### B073-bridge-reverse-observed-recovery-only-by-proof-01: control

Run exact scoped contract and compare gross AR, posted allowance, authorized write-off and recovery separately.

### B073-bridge-reverse-observed-recovery-only-by-proof-02: scope

Substitute a different Book, debtor, invoice, allowance pool, recovery account or period. No mixed scope or private existence leak.

### B073-bridge-reverse-observed-recovery-only-by-proof-03: weak-proof

Substitute aging label, reserve proposal, Bank notice, posted-like DTO or collection status for required authoritative proof.

### B073-bridge-reverse-observed-recovery-only-by-proof-04: boundary

Use exact cap and one minor unit beyond, absent due date or zero-movement allowance as applicable. No implicit clipping, default or double charge.

### B073-bridge-reverse-observed-recovery-only-by-proof-05: replay

Replay unchanged scoped command, then altered digest. No duplicate use of allowance, balance or recovery credit.

### B073-bridge-reverse-observed-recovery-only-by-proof-06: interleaving

Race write-off with active collection, competing allowance or later cash recovery and check durable order and old-cut invariants.

### B073-bridge-reverse-observed-recovery-only-by-proof-07: interruption

Interrupt before/after possible commit; use exact original identity to resolve outcome rather than fresh command or inferred reversal.

### B073-bridge-reverse-observed-recovery-only-by-proof-08: legacy

Preserve existing age fallback, recovery rules and direct write-off path only as compatibility; not automatic pilot authority.

### B073-bridge-reverse-observed-recovery-only-by-proof-09: economic-isolation

No automatic forgiveness, outreach, cash movement, AR reopening, revenue or posting from risk label, write-off or recovery observation.
