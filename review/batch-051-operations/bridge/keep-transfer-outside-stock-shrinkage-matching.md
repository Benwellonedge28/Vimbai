# Keep transfer outside stock-shrinkage matching

**Design contract, synthetic, NotRun.** [Handoff](../../BATCH-051-STOCK-TRANSFER-HANDOFF.md) · [Source trace](../../BATCH-051-SOURCE-TRACE.md).

**Scope and design owners:** [INTEGRATIONS-DESIGN.md](../../../rust/crates/platform/integrations/INTEGRATIONS-DESIGN.md) · [PAYMENTS-DESIGN.md](../../../rust/crates/domains/payments/PAYMENTS-DESIGN.md)

**Typed input / prestate:** Prior count discrepancy, transfer effect after frozen cut

**Decision / exact output:** Discrepancy remains unless separately qualified causal pre-cut linkage

**Qualification and no-effect condition:** Don't treat later movement as explanation by coincidence

**Legacy compatibility:** Preserve frozen variance design

## Acceptance cases

### B051-bridge-keep-transfer-outside-stock-shrinkage-matching-01: operation-control

Execute the documented control fixture and independently compare exact output and forbidden effects.

### B051-bridge-keep-transfer-outside-stock-shrinkage-matching-02: custody-leg-gap

Withhold the decisive source, transit or destination leg or receipt and supply a neighboring status. No half-movement completion or unexplained quantity introduction.

### B051-bridge-keep-transfer-outside-stock-shrinkage-matching-03: partial-and-remainder

Admit only a strict eligible subset at one stage or remove decisive evidence for the remainder. Preserve exact residual custody and do not normalize held stock to saleable.

### B051-bridge-keep-transfer-outside-stock-shrinkage-matching-04: issuer-and-scope

Substitute similar-looking input using a wrong Book, site, lot, serial, classification or actor. Require the specified bound evidence and exact scope.

### B051-bridge-keep-transfer-outside-stock-shrinkage-matching-05: restart-original

Interrupt before any possible commit and separately after possible commit but before receipt. Resolve original identity with independent owner proof; no fresh IDs or double quantity.

### B051-bridge-keep-transfer-outside-stock-shrinkage-matching-06: unknown-not-loss

Remove the decisive tracking, inspection or qualified cost proof while other counts display normally. Preserve uncertainty/hold; no automatic loss, compensation or posting.

### B051-bridge-keep-transfer-outside-stock-shrinkage-matching-07: stale-version

Advance the source slice, active owner generation or approval after preparation. Prior approval does not authorize a new scope or duplicate transition.

### B051-bridge-keep-transfer-outside-stock-shrinkage-matching-08: frozen-custody

Introduce a later movement or late-known eligible correction. Preserve original count/cut and reconcile a linked successor only where qualified.

### B051-bridge-keep-transfer-outside-stock-shrinkage-matching-09: legacy-and-negative-readback

Verify relevant legacy interaction remains compatible, independently checking no unauthorized journal, fund movement, external instruction or stock change.
