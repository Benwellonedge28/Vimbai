# Distinguish approved write-off

**Design contract, synthetic, NotRun.** [Handoff](../../BATCH-073-RECEIVABLES-LOSS-RECOVERY-HANDOFF.md) · [Source trace](../../BATCH-073-SOURCE-TRACE.md).

**Scope and design owners:** [REPORTING-DESIGN.md](../../../rust/crates/domains/reporting/REPORTING-DESIGN.md) · [control-account-reconciliation.md](../../../rust/crates/domains/receivables/docs/architecture/control-account-reconciliation.md) · [AUDIT-DESIGN.md](../../../rust/crates/domains/audit/AUDIT-DESIGN.md)

**Typed input / prestate:** WriteoffApproval30, MissingLedgerResult, PriorCut

**Decision / exact output:** Approved pending and gross100 at prior qualified cut

**Qualification and no-effect condition:** No mutation by report generation

**Legacy compatibility:** Do not overwrite legacy status

## Acceptance cases

### B073-report-distinguish-approved-write-off-01: control

Run exact scoped contract and compare gross AR, posted allowance, authorized write-off and recovery separately.

### B073-report-distinguish-approved-write-off-02: scope

Substitute a different Book, debtor, invoice, allowance pool, recovery account or period. No mixed scope or private existence leak.

### B073-report-distinguish-approved-write-off-03: weak-proof

Substitute aging label, reserve proposal, Bank notice, posted-like DTO or collection status for required authoritative proof.

### B073-report-distinguish-approved-write-off-04: boundary

Use exact cap and one minor unit beyond, absent due date or zero-movement allowance as applicable. No implicit clipping, default or double charge.

### B073-report-distinguish-approved-write-off-05: replay

Replay unchanged scoped command, then altered digest. No duplicate use of allowance, balance or recovery credit.

### B073-report-distinguish-approved-write-off-06: interleaving

Race write-off with active collection, competing allowance or later cash recovery and check durable order and old-cut invariants.

### B073-report-distinguish-approved-write-off-07: interruption

Interrupt before/after possible commit; use exact original identity to resolve outcome rather than fresh command or inferred reversal.

### B073-report-distinguish-approved-write-off-08: legacy

Preserve existing age fallback, recovery rules and direct write-off path only as compatibility; not automatic pilot authority.

### B073-report-distinguish-approved-write-off-09: economic-isolation

No automatic forgiveness, outreach, cash movement, AR reopening, revenue or posting from risk label, write-off or recovery observation.
