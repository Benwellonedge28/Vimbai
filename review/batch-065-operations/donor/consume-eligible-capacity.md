# Consume eligible capacity

**Design contract, synthetic, NotRun.** [Handoff](../../BATCH-065-RESTRICTED-CONTRIBUTIONS-HANDOFF.md) · [Source trace](../../BATCH-065-SOURCE-TRACE.md).

**Scope and design owners:** [NPO-DESIGN.md](../../../rust/crates/domains/npo/NPO-DESIGN.md) · [npo.rs.md](../../../rust/crates/domains/npo/src/npo.rs.md) · [NPO_INTEGRATION.md](../../../rust/apps/api-server/docs/integration/domains/NPO_INTEGRATION.md)

**Typed input / prestate:** FundAllocationId, QualifiedUseRef USD25, ExpectedRev

**Decision / exact output:** USD45 restricted remaining

**Qualification and no-effect condition:** No movement or posting; reject stale and duplicate

**Legacy compatibility:** Previous cut remains USD70

## Acceptance cases

### B065-donor-consume-eligible-capacity-01: control

Run exact typed fixture at the named owner cut; verify restricted arithmetic, evidence and independently retained statuses.

### B065-donor-consume-eligible-capacity-02: scope

Change Book, donor, receiving account, fund, allowed purpose, condition or currency, preserving visible labels or numbers. Reject unsupported joins and disclosure.

### B065-donor-consume-eligible-capacity-03: proof

Substitute a pledge, provider notice, draft acknowledgment, budget approval or journal-shaped DTO for the required independent evidence.

### B065-donor-consume-eligible-capacity-04: boundary

Test missing versus zero, exact headroom versus one minor unit more, changed restriction validity or same-amount foreign evidence as applicable. No clipping or automatic release.

### B065-donor-consume-eligible-capacity-05: replay

Replay original scoped operation with same digest and then a changed digest. Verify no duplicate receipt, use, release, journal or acknowledgment.

### B065-donor-consume-eligible-capacity-06: race

Interleave receipt match, proposed use and restriction change, or late reversal; verify coherent cuts and owner outcomes rather than arrival order.

### B065-donor-consume-eligible-capacity-07: interruption

Interrupt before and after possible commit; resolve by original scope/identity/digest; unknown does not permit new effect.

### B065-donor-consume-eligible-capacity-08: legacy

Test retained old route, labels, source date and exact outputs without granting stronger meaning to existing allocation or receipt-like rows.

### B065-donor-consume-eligible-capacity-09: no-external-or-cross-owner-effect

Verify no transfer, posted journal, policy release, tax claim or donor communication without authority distinct from this operation.
