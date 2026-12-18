# Resolve unknown use commit

**Design contract, synthetic, NotRun.** [Handoff](../../BATCH-065-RESTRICTED-CONTRIBUTIONS-HANDOFF.md) · [Source trace](../../BATCH-065-SOURCE-TRACE.md).

**Scope and design owners:** [AUDIT-DESIGN.md](../../../rust/crates/domains/audit/AUDIT-DESIGN.md) · [ACCESS-CONTROL-DESIGN.md](../../../rust/crates/platform/access-control/ACCESS-CONTROL-DESIGN.md) · [PLATFORM-EVENTS-DESIGN.md](../../../rust/crates/platform/events/PLATFORM-EVENTS-DESIGN.md)

**Typed input / prestate:** Scoped OperationId plus digest, original FundRevision

**Decision / exact output:** Original committed, known no effect, or Unknown

**Qualification and no-effect condition:** No second use or implicit payment

**Legacy compatibility:** Initial identity survives restart

## Acceptance cases

### B065-bridge-resolve-unknown-use-commit-01: control

Run exact typed fixture at the named owner cut; verify restricted arithmetic, evidence and independently retained statuses.

### B065-bridge-resolve-unknown-use-commit-02: scope

Change Book, donor, receiving account, fund, allowed purpose, condition or currency, preserving visible labels or numbers. Reject unsupported joins and disclosure.

### B065-bridge-resolve-unknown-use-commit-03: proof

Substitute a pledge, provider notice, draft acknowledgment, budget approval or journal-shaped DTO for the required independent evidence.

### B065-bridge-resolve-unknown-use-commit-04: boundary

Test missing versus zero, exact headroom versus one minor unit more, changed restriction validity or same-amount foreign evidence as applicable. No clipping or automatic release.

### B065-bridge-resolve-unknown-use-commit-05: replay

Replay original scoped operation with same digest and then a changed digest. Verify no duplicate receipt, use, release, journal or acknowledgment.

### B065-bridge-resolve-unknown-use-commit-06: race

Interleave receipt match, proposed use and restriction change, or late reversal; verify coherent cuts and owner outcomes rather than arrival order.

### B065-bridge-resolve-unknown-use-commit-07: interruption

Interrupt before and after possible commit; resolve by original scope/identity/digest; unknown does not permit new effect.

### B065-bridge-resolve-unknown-use-commit-08: legacy

Test retained old route, labels, source date and exact outputs without granting stronger meaning to existing allocation or receipt-like rows.

### B065-bridge-resolve-unknown-use-commit-09: no-external-or-cross-owner-effect

Verify no transfer, posted journal, policy release, tax claim or donor communication without authority distinct from this operation.
