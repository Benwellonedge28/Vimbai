# Allocate receipt once

**Design contract, synthetic, NotRun.** [Handoff](../../BATCH-065-RESTRICTED-CONTRIBUTIONS-HANDOFF.md) · [Source trace](../../BATCH-065-SOURCE-TRACE.md).

**Scope and design owners:** [AUDIT-DESIGN.md](../../../rust/crates/domains/audit/AUDIT-DESIGN.md) · [ACCESS-CONTROL-DESIGN.md](../../../rust/crates/platform/access-control/ACCESS-CONTROL-DESIGN.md) · [PLATFORM-EVENTS-DESIGN.md](../../../rust/crates/platform/events/PLATFORM-EVENTS-DESIGN.md)

**Typed input / prestate:** P1, F1, restriction proof and bank credit USD70

**Decision / exact output:** USD70 matched, USD30 unmet, USD70 supported restricted analytic amount

**Qualification and no-effect condition:** Cap and versions must agree

**Legacy compatibility:** No edit original bank or promise

## Acceptance cases

### B065-bridge-allocate-receipt-once-01: control

Run exact typed fixture at the named owner cut; verify restricted arithmetic, evidence and independently retained statuses.

### B065-bridge-allocate-receipt-once-02: scope

Change Book, donor, receiving account, fund, allowed purpose, condition or currency, preserving visible labels or numbers. Reject unsupported joins and disclosure.

### B065-bridge-allocate-receipt-once-03: proof

Substitute a pledge, provider notice, draft acknowledgment, budget approval or journal-shaped DTO for the required independent evidence.

### B065-bridge-allocate-receipt-once-04: boundary

Test missing versus zero, exact headroom versus one minor unit more, changed restriction validity or same-amount foreign evidence as applicable. No clipping or automatic release.

### B065-bridge-allocate-receipt-once-05: replay

Replay original scoped operation with same digest and then a changed digest. Verify no duplicate receipt, use, release, journal or acknowledgment.

### B065-bridge-allocate-receipt-once-06: race

Interleave receipt match, proposed use and restriction change, or late reversal; verify coherent cuts and owner outcomes rather than arrival order.

### B065-bridge-allocate-receipt-once-07: interruption

Interrupt before and after possible commit; resolve by original scope/identity/digest; unknown does not permit new effect.

### B065-bridge-allocate-receipt-once-08: legacy

Test retained old route, labels, source date and exact outputs without granting stronger meaning to existing allocation or receipt-like rows.

### B065-bridge-allocate-receipt-once-09: no-external-or-cross-owner-effect

Verify no transfer, posted journal, policy release, tax claim or donor communication without authority distinct from this operation.
