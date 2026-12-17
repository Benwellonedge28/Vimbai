# Capture dispatch identity

**Design contract, synthetic, NotRun.** [Handoff](../../BATCH-051-STOCK-TRANSFER-HANDOFF.md) · [Source trace](../../BATCH-051-SOURCE-TRACE.md).

**Scope and design owners:** [FLUTTER-DESIGN.md](../../../apps/flutter/FLUTTER-DESIGN.md) · [API-SERVER-DESIGN.md](../../../rust/apps/api-server/API-SERVER-DESIGN.md) · [OFFLINE-SYNC-DESIGN.md](../../../rust/crates/platform/offline-sync/OFFLINE-SYNC-DESIGN.md)

**Typed input / prestate:** Draft reference, device generation and original operation digest

**Decision / exact output:** Encrypted provisional dispatch intent

**Qualification and no-effect condition:** Bind exact item, unit and approved endpoints before queueing

**Legacy compatibility:** Preserve resume link

## Acceptance cases

### B051-client-capture-dispatch-identity-01: operation-control

Execute the documented control fixture and independently compare exact output and forbidden effects.

### B051-client-capture-dispatch-identity-02: custody-leg-gap

Withhold the decisive source, transit or destination leg or receipt and supply a neighboring status. No half-movement completion or unexplained quantity introduction.

### B051-client-capture-dispatch-identity-03: partial-and-remainder

Admit only a strict eligible subset at one stage or remove decisive evidence for the remainder. Preserve exact residual custody and do not normalize held stock to saleable.

### B051-client-capture-dispatch-identity-04: issuer-and-scope

Substitute similar-looking input using a wrong Book, site, lot, serial, classification or actor. Require the specified bound evidence and exact scope.

### B051-client-capture-dispatch-identity-05: restart-original

Interrupt before any possible commit and separately after possible commit but before receipt. Resolve original identity with independent owner proof; no fresh IDs or double quantity.

### B051-client-capture-dispatch-identity-06: unknown-not-loss

Remove the decisive tracking, inspection or qualified cost proof while other counts display normally. Preserve uncertainty/hold; no automatic loss, compensation or posting.

### B051-client-capture-dispatch-identity-07: stale-version

Advance the source slice, active owner generation or approval after preparation. Prior approval does not authorize a new scope or duplicate transition.

### B051-client-capture-dispatch-identity-08: frozen-custody

Introduce a later movement or late-known eligible correction. Preserve original count/cut and reconcile a linked successor only where qualified.

### B051-client-capture-dispatch-identity-09: legacy-and-negative-readback

Verify relevant legacy interaction remains compatible, independently checking no unauthorized journal, fund movement, external instruction or stock change.
