# Suspend for asymmetric settlement

**Design contract, synthetic, NotRun.** [Handoff](../../BATCH-066-INTERCOMPANY-RECONCILIATION-HANDOFF.md) · [Source trace](../../BATCH-066-SOURCE-TRACE.md).

**Scope and design owners:** [CONSOLIDATION_INTEGRATION.md](../../../rust/apps/api-server/docs/integration/domains/CONSOLIDATION_INTEGRATION.md) · [groups.rs.md](../../../rust/crates/domains/partnerships/src/groups.rs.md) · [REPORTING-DESIGN.md](../../../rust/crates/domains/reporting/REPORTING-DESIGN.md)

**Typed input / prestate:** A AR60, B AP100 or reverse, CutProofs

**Decision / exact output:** Blocked pilot elimination and open timing exception

**Qualification and no-effect condition:** No unilateral partial elimination or cash invention

**Legacy compatibility:** Historic fully qualified C0 still reproducible

## Acceptance cases

### B066-group-suspend-for-asymmetric-settlement-01: control

Run typed operation against separate A/B owner states and group cut. Compare exact amounts, direction and immutable evidence.

### B066-group-suspend-for-asymmetric-settlement-02: scope

Substitute group, company, posting account, currency or Book while preserving amounts. Verify no foreign visibility, match or effect.

### B066-group-suspend-for-asymmetric-settlement-03: proof

Replace independent owner receipt with mirrored DTO, bank notice, invoice, old report or access grant. Unqualified side remains incomplete.

### B066-group-suspend-for-asymmetric-settlement-04: boundary

Probe one minor-unit mismatch, same direction, unmatched account, stale period or report cutoff as applicable; never guess residual.

### B066-group-suspend-for-asymmetric-settlement-05: replay

Repeat original scoped key and then change canonical digest. No duplicate match allocation, group elimination, or member posting.

### B066-group-suspend-for-asymmetric-settlement-06: interleaving

Reorder sides, debit/credit evidence, group projection or revoke access mid-read. Preserve coherence of frozen cuts and restricted pre/post scope.

### B066-group-suspend-for-asymmetric-settlement-07: interruption

Interrupt before and after possible durable owner effect. Resolve original identity; never simulate one side by retrying the other.

### B066-group-suspend-for-asymmetric-settlement-08: legacy

Reproduce pinned exact-equality behavior separately while refusing to promote historical matched labels to qualified bilateral evidence.

### B066-group-suspend-for-asymmetric-settlement-09: negative-effects

Prove no money movement, unauthorized source disclosure, implicit partner posting, retroactive report edit or member-journal elimination.
