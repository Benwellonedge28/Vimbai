# Refuse changed request replay

**Design contract, synthetic, NotRun.** [Handoff](../../BATCH-050-STOCK-COUNT-HANDOFF.md) · [Source trace](../../BATCH-050-SOURCE-TRACE.md).

**Scope and design owners:** [FLUTTER-DESIGN.md](../../../apps/flutter/FLUTTER-DESIGN.md) · [API-SERVER-DESIGN.md](../../../rust/apps/api-server/API-SERVER-DESIGN.md) · [OFFLINE-SYNC-DESIGN.md](../../../rust/crates/platform/offline-sync/OFFLINE-SYNC-DESIGN.md)

**Typed input / prestate:** Same operation ID and altered quantity

**Decision / exact output:** Conflict, accepted original if readable

**Qualification and no-effect condition:** No silent overwrite of count evidence

**Legacy compatibility:** Use explicit authorized amendment

## Acceptance cases

### B050-client-refuse-changed-request-replay-01: operation-control

Apply exact inputs and independently verify the indicated outcome plus no prohibited stock or financial delta.

### B050-client-refuse-changed-request-replay-02: blind-or-recount-authority

Withhold the decisive reviewer or independent counter grant or substitute a duplicate observer. Prevent disclosure or unsupported promotion without losing properly retained observations.

### B050-client-refuse-changed-request-replay-03: scope-and-unit

Substitute same-looking value under different site, lot, serial, condition, scope or measurement basis. Require comparability or retain independently; do not net unrelated quantities.

### B050-client-refuse-changed-request-replay-04: ambiguity-not-zero

Remove decisive bin coverage, count observation, move proof, source valuation or receipt while preserving display totals. Keep incomplete, unknown, refused or unvalued, not silently complete.

### B050-client-refuse-changed-request-replay-05: cut-and-cause

Introduce a post-cut movement and separately a late-recorded plausible causal pre-cut movement. Preserve as-known cut; only qualified causal evidence can justify linked re-evaluation.

### B050-client-refuse-changed-request-replay-06: apply-to-current

Change live quantity or owner revision after approving frozen evidence. Refuse stale writes and, on separately revalidated acceptance, apply the exact relative delta once rather than older absolute count.

### B050-client-refuse-changed-request-replay-07: restart-original

Interrupt before commit and after possible commit but before reply in separate runs. Resolve original ID and semantic digest without repeat effect or automatic inferred abort.

### B050-client-refuse-changed-request-replay-08: distinct-owner-proof

Replace required authority output with an adjacent stage result: count, approval, valuation, request, inventory receipt or journal status. No promotion of the missing stage.

### B050-client-refuse-changed-request-replay-09: legacy-preservation

Exercise applicable pinned response and recorded amounts concurrently with exact design fixture. Compare independent owner evidence without reinterpreting legacy proof as new qualified output.
