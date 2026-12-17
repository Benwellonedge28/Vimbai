# Assert client does not trigger external effects

**Design contract, synthetic, NotRun.** [Handoff](../../BATCH-052-PARTIAL-FULFILLMENT-HANDOFF.md) · [Source trace](../../BATCH-052-SOURCE-TRACE.md).

**Scope and design owners:** [FLUTTER-DESIGN.md](../../../apps/flutter/FLUTTER-DESIGN.md) · [API-SERVER-DESIGN.md](../../../rust/apps/api-server/API-SERVER-DESIGN.md) · [OFFLINE-SYNC-DESIGN.md](../../../rust/crates/platform/offline-sync/OFFLINE-SYNC-DESIGN.md)

**Typed input / prestate:** Run order reserve issue cancel workflow with providers instrumented

**Decision / exact output:** Zero unsolicited customer notifications, fund transfers or payouts

**Qualification and no-effect condition:** Verify independent provider observations

**Legacy compatibility:** Legacy authorized manual actions unchanged

## Acceptance cases

### B052-client-assert-client-does-not-trigger-external-effects-01: operation-control

Independently verify stated outcome with the documented clean fixture and establish absence of forbidden effects.

### B052-client-assert-client-does-not-trigger-external-effects-02: concurrent-capacity

Consume part of the precise eligible slice on a competing qualified operation. Refuse stale use or prove exact remaining quantity without overwriting the committed effect.

### B052-client-assert-client-does-not-trigger-external-effects-03: stage-proof-substitution

Provide a neighboring stage receipt instead of the required owner evidence. A draft, pick, label, dispatch, delivery, invoice or posting cannot substitute for another exact qualified stage.

### B052-client-assert-client-does-not-trigger-external-effects-04: partial-versus-strict

Separate full-only and approved partial cases by changing effective policy or eligibility. Keep original demand and exact outstanding/held/cancelled assignment independently visible.

### B052-client-assert-client-does-not-trigger-external-effects-05: stale-auth-or-scope

Revoke or vary the decisive site, device assignment, expected version or actor role before the effect; no borrowing eligibility from old proof or other Book.

### B052-client-assert-client-does-not-trigger-external-effects-06: unknown-after-interruption

Interrupt before publication and separately after possible durable effect but before response. Resolve original identity; never fresh ID or duplicate quantity.

### B052-client-assert-client-does-not-trigger-external-effects-07: price-and-unit-source

Change current price or pack while retaining admitted original revision; refuse incompatible values and do not silently reprice/dimensionally convert accepted slices.

### B052-client-assert-client-does-not-trigger-external-effects-08: historical-cut-and-restore

Evaluate before and after the decisive fact and in isolated readback of old covered cut. Historical measures stay frozen and no new dispatch, charge or external notification occurs.

### B052-client-assert-client-does-not-trigger-external-effects-09: legacy-and-forbidden-effects

Exercise the compatible legacy baseline and independently check required owner state; legacy labels are not proof of new execution, cash or ledger effects.
