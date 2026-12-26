# Recover draft after restart

**Design contract, synthetic, NotRun.** [Handoff](../../BATCH-066-INTERCOMPANY-RECONCILIATION-HANDOFF.md) · [Source trace](../../BATCH-066-SOURCE-TRACE.md).

**Scope and design owners:** [DATA-DESIGN.md](../../../rust/crates/domains/data/DATA-DESIGN.md) · [OFFLINE-SYNC-DESIGN.md](../../../rust/crates/platform/offline-sync/OFFLINE-SYNC-DESIGN.md) · [RUNTIME-DESIGN.md](../../../rust/crates/platform/runtime/RUNTIME-DESIGN.md)

**Typed input / prestate:** DeviceJournal, DraftDigest, Scope

**Decision / exact output:** Same draft bytes and intent

**Qualification and no-effect condition:** Partial persistence never yields approved state

**Legacy compatibility:** Old draft identifiers retained

## Acceptance cases

### B066-qual-recover-draft-after-restart-01: control

Run typed operation against separate A/B owner states and group cut. Compare exact amounts, direction and immutable evidence.

### B066-qual-recover-draft-after-restart-02: scope

Substitute group, company, posting account, currency or Book while preserving amounts. Verify no foreign visibility, match or effect.

### B066-qual-recover-draft-after-restart-03: proof

Replace independent owner receipt with mirrored DTO, bank notice, invoice, old report or access grant. Unqualified side remains incomplete.

### B066-qual-recover-draft-after-restart-04: boundary

Probe one minor-unit mismatch, same direction, unmatched account, stale period or report cutoff as applicable; never guess residual.

### B066-qual-recover-draft-after-restart-05: replay

Repeat original scoped key and then change canonical digest. No duplicate match allocation, group elimination, or member posting.

### B066-qual-recover-draft-after-restart-06: interleaving

Reorder sides, debit/credit evidence, group projection or revoke access mid-read. Preserve coherence of frozen cuts and restricted pre/post scope.

### B066-qual-recover-draft-after-restart-07: interruption

Interrupt before and after possible durable owner effect. Resolve original identity; never simulate one side by retrying the other.

### B066-qual-recover-draft-after-restart-08: legacy

Reproduce pinned exact-equality behavior separately while refusing to promote historical matched labels to qualified bilateral evidence.

### B066-qual-recover-draft-after-restart-09: negative-effects

Prove no money movement, unauthorized source disclosure, implicit partner posting, retroactive report edit or member-journal elimination.
