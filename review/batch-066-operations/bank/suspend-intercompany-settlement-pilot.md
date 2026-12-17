# Suspend intercompany settlement pilot

**Design contract, synthetic, NotRun.** [Handoff](../../BATCH-066-INTERCOMPANY-RECONCILIATION-HANDOFF.md) · [Source trace](../../BATCH-066-SOURCE-TRACE.md).

**Scope and design owners:** [BANKING-DESIGN.md](../../../rust/crates/domains/banking/BANKING-DESIGN.md) · [PAYMENTS-DESIGN.md](../../../rust/crates/domains/payments/PAYMENTS-DESIGN.md) · [LEDGER-SERVICES-DESIGN.md](../../../rust/crates/kernel/ledger-services/LEDGER-SERVICES-DESIGN.md)

**Typed input / prestate:** Capability fence, current owner read rights, prior operation IDs

**Decision / exact output:** Stop new effects; authorized replay and history remain

**Qualification and no-effect condition:** No fallback to cash transfer, legacy mutation or implicit group netting

**Legacy compatibility:** Earlier reports intact

## Acceptance cases

### B066-bank-suspend-intercompany-settlement-pilot-01: control

Run typed operation against separate A/B owner states and group cut. Compare exact amounts, direction and immutable evidence.

### B066-bank-suspend-intercompany-settlement-pilot-02: scope

Substitute group, company, posting account, currency or Book while preserving amounts. Verify no foreign visibility, match or effect.

### B066-bank-suspend-intercompany-settlement-pilot-03: proof

Replace independent owner receipt with mirrored DTO, bank notice, invoice, old report or access grant. Unqualified side remains incomplete.

### B066-bank-suspend-intercompany-settlement-pilot-04: boundary

Probe one minor-unit mismatch, same direction, unmatched account, stale period or report cutoff as applicable; never guess residual.

### B066-bank-suspend-intercompany-settlement-pilot-05: replay

Repeat original scoped key and then change canonical digest. No duplicate match allocation, group elimination, or member posting.

### B066-bank-suspend-intercompany-settlement-pilot-06: interleaving

Reorder sides, debit/credit evidence, group projection or revoke access mid-read. Preserve coherence of frozen cuts and restricted pre/post scope.

### B066-bank-suspend-intercompany-settlement-pilot-07: interruption

Interrupt before and after possible durable owner effect. Resolve original identity; never simulate one side by retrying the other.

### B066-bank-suspend-intercompany-settlement-pilot-08: legacy

Reproduce pinned exact-equality behavior separately while refusing to promote historical matched labels to qualified bilateral evidence.

### B066-bank-suspend-intercompany-settlement-pilot-09: negative-effects

Prove no money movement, unauthorized source disclosure, implicit partner posting, retroactive report edit or member-journal elimination.
