# Publish post-write-off snapshot

**Design contract, synthetic, NotRun.** [Handoff](../../BATCH-073-RECEIVABLES-LOSS-RECOVERY-HANDOFF.md) · [Source trace](../../BATCH-073-SOURCE-TRACE.md).

**Scope and design owners:** [ACCOUNTING-DESIGN.md](../../../rust/crates/domains/accounting/ACCOUNTING-DESIGN.md) · [doubtful_debts.rs.md](../../../rust/crates/domains/accounting/src/doubtful_debts.rs.md) · [bad_debts.rs.md](../../../rust/crates/domains/accounting/src/bad_debts.rs.md)

**Typed input / prestate:** QualifiedPostedReceipt, AR100, Slice30, Allowance20

**Decision / exact output:** AR70, allowance0, net70 at named cut

**Qualification and no-effect condition:** Retain other owners' unresolved states

**Legacy compatibility:** Old net80 snapshot immutable

## Acceptance cases

### B073-acct-publish-post-write-off-snapshot-01: control

Run exact scoped contract and compare gross AR, posted allowance, authorized write-off and recovery separately.

### B073-acct-publish-post-write-off-snapshot-02: scope

Substitute a different Book, debtor, invoice, allowance pool, recovery account or period. No mixed scope or private existence leak.

### B073-acct-publish-post-write-off-snapshot-03: weak-proof

Substitute aging label, reserve proposal, Bank notice, posted-like DTO or collection status for required authoritative proof.

### B073-acct-publish-post-write-off-snapshot-04: boundary

Use exact cap and one minor unit beyond, absent due date or zero-movement allowance as applicable. No implicit clipping, default or double charge.

### B073-acct-publish-post-write-off-snapshot-05: replay

Replay unchanged scoped command, then altered digest. No duplicate use of allowance, balance or recovery credit.

### B073-acct-publish-post-write-off-snapshot-06: interleaving

Race write-off with active collection, competing allowance or later cash recovery and check durable order and old-cut invariants.

### B073-acct-publish-post-write-off-snapshot-07: interruption

Interrupt before/after possible commit; use exact original identity to resolve outcome rather than fresh command or inferred reversal.

### B073-acct-publish-post-write-off-snapshot-08: legacy

Preserve existing age fallback, recovery rules and direct write-off path only as compatibility; not automatic pilot authority.

### B073-acct-publish-post-write-off-snapshot-09: economic-isolation

No automatic forgiveness, outreach, cash movement, AR reopening, revenue or posting from risk label, write-off or recovery observation.
