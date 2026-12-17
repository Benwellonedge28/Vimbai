# Witness source dispatch atomically

**Design contract, synthetic, NotRun.** [Handoff](../../BATCH-051-STOCK-TRANSFER-HANDOFF.md) · [Source trace](../../BATCH-051-SOURCE-TRACE.md).

**Scope and design owners:** [WORKFLOWS-DESIGN.md](../../../docs/trust-ci/workflows/WORKFLOWS-DESIGN.md) · [ANDROID-DESIGN.md](../../../apps/flutter/android/ANDROID-DESIGN.md) · [DATA-DESIGN.md](../../../rust/crates/domains/data/DATA-DESIGN.md)

**Typed input / prestate:** W1 12, transit 0, approved dispatch five

**Decision / exact output:** W1 7 and transit 5, W2 still 4

**Qualification and no-effect condition:** Independent readback under same cut must not expose half effect

**Legacy compatibility:** Retain both movement IDs

## Acceptance cases

### B051-restore-witness-source-dispatch-atomically-01: operation-control

Execute the documented control fixture and independently compare exact output and forbidden effects.

### B051-restore-witness-source-dispatch-atomically-02: custody-leg-gap

Withhold the decisive source, transit or destination leg or receipt and supply a neighboring status. No half-movement completion or unexplained quantity introduction.

### B051-restore-witness-source-dispatch-atomically-03: partial-and-remainder

Admit only a strict eligible subset at one stage or remove decisive evidence for the remainder. Preserve exact residual custody and do not normalize held stock to saleable.

### B051-restore-witness-source-dispatch-atomically-04: issuer-and-scope

Substitute similar-looking input using a wrong Book, site, lot, serial, classification or actor. Require the specified bound evidence and exact scope.

### B051-restore-witness-source-dispatch-atomically-05: restart-original

Interrupt before any possible commit and separately after possible commit but before receipt. Resolve original identity with independent owner proof; no fresh IDs or double quantity.

### B051-restore-witness-source-dispatch-atomically-06: unknown-not-loss

Remove the decisive tracking, inspection or qualified cost proof while other counts display normally. Preserve uncertainty/hold; no automatic loss, compensation or posting.

### B051-restore-witness-source-dispatch-atomically-07: stale-version

Advance the source slice, active owner generation or approval after preparation. Prior approval does not authorize a new scope or duplicate transition.

### B051-restore-witness-source-dispatch-atomically-08: frozen-custody

Introduce a later movement or late-known eligible correction. Preserve original count/cut and reconcile a linked successor only where qualified.

### B051-restore-witness-source-dispatch-atomically-09: legacy-and-negative-readback

Verify relevant legacy interaction remains compatible, independently checking no unauthorized journal, fund movement, external instruction or stock change.
