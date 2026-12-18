# Resolve uncertain projection write

**Design contract, synthetic, NotRun.** [Handoff](../../BATCH-066-INTERCOMPANY-RECONCILIATION-HANDOFF.md) · [Source trace](../../BATCH-066-SOURCE-TRACE.md).

**Scope and design owners:** [BOOKS-DESIGN.md](../../../rust/crates/platform/books/BOOKS-DESIGN.md) · [ACCESS-CONTROL-DESIGN.md](../../../rust/crates/platform/access-control/ACCESS-CONTROL-DESIGN.md) · [SECURITY-DESIGN.md](../../../rust/crates/domains/security/SECURITY-DESIGN.md)

**Typed input / prestate:** ScopedOpId, Digest, CurrentReadGrant

**Decision / exact output:** Original result or unresolved

**Qualification and no-effect condition:** Do not duplicate or disclose to revoked actor

**Legacy compatibility:** Keep original correlation ID

## Acceptance cases

### B066-access-resolve-uncertain-projection-write-01: control

Run typed operation against separate A/B owner states and group cut. Compare exact amounts, direction and immutable evidence.

### B066-access-resolve-uncertain-projection-write-02: scope

Substitute group, company, posting account, currency or Book while preserving amounts. Verify no foreign visibility, match or effect.

### B066-access-resolve-uncertain-projection-write-03: proof

Replace independent owner receipt with mirrored DTO, bank notice, invoice, old report or access grant. Unqualified side remains incomplete.

### B066-access-resolve-uncertain-projection-write-04: boundary

Probe one minor-unit mismatch, same direction, unmatched account, stale period or report cutoff as applicable; never guess residual.

### B066-access-resolve-uncertain-projection-write-05: replay

Repeat original scoped key and then change canonical digest. No duplicate match allocation, group elimination, or member posting.

### B066-access-resolve-uncertain-projection-write-06: interleaving

Reorder sides, debit/credit evidence, group projection or revoke access mid-read. Preserve coherence of frozen cuts and restricted pre/post scope.

### B066-access-resolve-uncertain-projection-write-07: interruption

Interrupt before and after possible durable owner effect. Resolve original identity; never simulate one side by retrying the other.

### B066-access-resolve-uncertain-projection-write-08: legacy

Reproduce pinned exact-equality behavior separately while refusing to promote historical matched labels to qualified bilateral evidence.

### B066-access-resolve-uncertain-projection-write-09: negative-effects

Prove no money movement, unauthorized source disclosure, implicit partner posting, retroactive report edit or member-journal elimination.
