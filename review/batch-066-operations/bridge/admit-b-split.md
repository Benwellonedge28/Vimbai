# Admit B split

**Design contract, synthetic, NotRun.** [Handoff](../../BATCH-066-INTERCOMPANY-RECONCILIATION-HANDOFF.md) · [Source trace](../../BATCH-066-SOURCE-TRACE.md).

**Scope and design owners:** [ACCOUNTING-DESIGN.md](../../../rust/crates/domains/accounting/ACCOUNTING-DESIGN.md) · [AUDIT-DESIGN.md](../../../rust/crates/domains/audit/AUDIT-DESIGN.md) · [PLATFORM-EVENTS-DESIGN.md](../../../rust/crates/platform/events/PLATFORM-EVENTS-DESIGN.md)

**Typed input / prestate:** B AP owner proof and qualified debit40

**Decision / exact output:** B payable60 if locally applied

**Qualification and no-effect condition:** A remains at its own authoritative state

**Legacy compatibility:** Keep B initial100

## Acceptance cases

### B066-bridge-admit-b-split-01: control

Run typed operation against separate A/B owner states and group cut. Compare exact amounts, direction and immutable evidence.

### B066-bridge-admit-b-split-02: scope

Substitute group, company, posting account, currency or Book while preserving amounts. Verify no foreign visibility, match or effect.

### B066-bridge-admit-b-split-03: proof

Replace independent owner receipt with mirrored DTO, bank notice, invoice, old report or access grant. Unqualified side remains incomplete.

### B066-bridge-admit-b-split-04: boundary

Probe one minor-unit mismatch, same direction, unmatched account, stale period or report cutoff as applicable; never guess residual.

### B066-bridge-admit-b-split-05: replay

Repeat original scoped key and then change canonical digest. No duplicate match allocation, group elimination, or member posting.

### B066-bridge-admit-b-split-06: interleaving

Reorder sides, debit/credit evidence, group projection or revoke access mid-read. Preserve coherence of frozen cuts and restricted pre/post scope.

### B066-bridge-admit-b-split-07: interruption

Interrupt before and after possible durable owner effect. Resolve original identity; never simulate one side by retrying the other.

### B066-bridge-admit-b-split-08: legacy

Reproduce pinned exact-equality behavior separately while refusing to promote historical matched labels to qualified bilateral evidence.

### B066-bridge-admit-b-split-09: negative-effects

Prove no money movement, unauthorized source disclosure, implicit partner posting, retroactive report edit or member-journal elimination.
